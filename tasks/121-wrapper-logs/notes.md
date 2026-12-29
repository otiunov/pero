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

Closes the findings of `design-review-1.md`: two P2 (F1, F2) and ten P3 (F3 to F12). Main 3423232 is merged into the task branch as its own commit, bc89852, without a conflict. The work was paused once on request of the person (commit 45d9f8c, notes only) and then finished.

### For the main session

- **All twelve findings are closed in the two files.** None is left for the backlog.
- **F1: the first answer.** The command changed, and there is no exception to the safety rule. Why is in the table below.
- **Nothing is asked of you.** No frozen test and no frozen harness file of 120 changes. 019-contracts-step-log-state and 123-wrapper-log-cap are named as the board has them (section 11 of the specification). The split is as it was.
- **For the person**, all in the section `## 121-wrapper-logs` of `docs/open-questions.md`:
  - A15 is now a decision that you took in place of the person (F4): at a forced end the bytes that the mask held back are dropped. I applied the same rule to a second forced end that the review did not name, a read that failed (O6): there too the wrapper stops reading a stream whose writer may still write.
  - A4, A5, A11, A13 and A14 keep their question. A5 now says which cases change if the group is to be killed after every step: 67 and 68 here, 16 of 120.
- **Two new limits**, both stated and neither a change of behaviour: LIM16 (a machine that gives pipes smaller than 65 536 bytes) and LIM17 (a descriptor that the daemon itself was started with passes through to a step, as in 020 and 120).

### Finding by finding

| Finding | What changed | Where |
| --- | --- | --- |
| **F1** (P2) | **Chosen: the command changes; no exception.** BIG keeps its name and case 58 its number. It now writes 16 rounds of 200 lines, 8 to standard error and then 8 to standard output, and waits after every round for a file that the test writes only when it has seen the round in the log. A round has at most 11 490 bytes, an empty pipe takes 65 536, and before the next round the pipe is empty again, so no write can block whatever the wrapper does. All gates share a budget of 200 rounds of a tenth of a second; then the command leaves with the code 9. The rule is general now: no command writes more to a stream than an empty pipe takes unless the test saw the earlier output in the log, and the table of the commands has a column with what each one writes. **Why this answer:** the case keeps what it is for (each stream takes more than a pipe holds, 90 320 and 91 520 bytes, and every round must be in the file before the command goes on, which fails a wrapper that does not read, reads one pipe to its end first, or keeps entries back), and an exception to a safety rule would have left a shell that only a person can end. What the gates take away, a writer that is really held up by a full pipe while the capture has to read the other one, is now unit case 136, where the writer is a task and a failure is a panic. What is left is a limit and not an exception: on a machine that gives smaller pipes, LONG and a round of BIG could block under a wrapper that does not read (LIM16); XL7 finds such a shell with `pgrep -P`. | `spec.md`: XL3, XL7, 8.3, 8.4, 8.5, LIM16, U1 (the order for the developer), U4, U6, U7. `test-cases.md`: the third safety rule, the table of the commands with BIG in a block of its own, case 58 and the paragraph below its table, unit case 136, cases 121, 125, 127 |
| **F2** (P2) | H3 now names two ways in which the wrapper finds the bound, and the first one found ends the capture: the sleep on the clock while there is nothing to read, and a comparison after every read that returned bytes, with the time that O4 reads anyway. A read that returns at the bound or later is not written, and no read follows. The same reasoning is applied to the stop sequence: O7 says that between two reads of one pipe the sequence gets its turn, so the design does not rest on the budget of Tokio. New unit case 135: a scripted source that is readable at every read moves the test clock by `LOG_DRAIN` inside its read 100; the capture must end with exactly 100 reads and 99 entries. Unit case 89 is the same for the deadline of the step. | `spec.md`: D6, O4, O7, H1, H3, H7, Y2, 8.2. `test-cases.md`: unit cases 89 and 135, checks 111 and 113 |
| **F3** (P3) | Nothing changes in the behaviour: J1 stays. D15 says what a client cannot see. Section 11.2 describes 019-contracts-step-log-state, and 11.1 says that 123 depends on it and sets the member, because it changes the path of a failed append anyway. A11 and A13 stay assumptions for the person. | `spec.md`: scope, D13, D15, 11.1, 11.2, LIM13, A11, A13. `docs/open-questions.md`: A11, A13 |
| **F4** (P3) | The safer rule, as D19. A stream has two ends. `MaskStream::finish` and `LogEncoder::end` are the real end and behave as in iteration 1 (015 F6.8). New: `MaskStream::cut_off(&mut self)` and `LogEncoder::cut_off(&mut self, at, stream, out)`, the forced end: the line without its end is written up to the first byte that the mask holds back; the held bytes and a character that is not complete are dropped, with no U+FFFD and no `***` in their place. The wrapper calls `end` only after a read that returned no bytes, and `cut_off` at the bound of H3 and after a read that failed. **No kind A case of iteration 1 changes**: none of them reaches a forced end, and `finish` and `end` are untouched (cases 5, 7 and 30 stand as they were). | `spec.md`: D19, 4.3, 4.4, O6, V6, V8 to V12, M6, M7, M10, H1, H3, I5, the example “A stream that is cut off” in section 6, LIM3, LIM11, A15. `test-cases.md`: new cases 130, 131 (mask) and 132 (encoder), unit cases 85 and 88 rewritten, 93 and 94 extended, check 138. `docs/open-questions.md`: A15 |
| **F5** (P3) | No change of behaviour. D4 and LIM2 say that an unfinished line is bounded in size and not in time, and that a flush after a pause on the clock can be added later without touching a frozen case, and why. The note for the documentation has the sentence on programs that buffer in blocks. | `spec.md`: D4, LIM2, A4, section 10 (152 and 161; the documentation of workflows) |
| **F6** (P3) | Case 33 is rewritten: a seed in the case, 2 000 short rounds pushed in pieces of 1 to 3 and of 1 to 7 bytes, 200 long rounds whose small pieces lie around byte 16 384 of a line; about 5 MB in all instead of about 100 MB. Case 34 follows it with its own seed. Cases 10 and 21 got their seeds, and the conventions fix the generator (xorshift on 64 bits, the three shifts written out). New fixed case 133: a value with characters of 2 and 3 bytes through `LogEncoder`, at all 276 pairs of cuts. | `spec.md`: 8.1. `test-cases.md`: “Generated” in the conventions, cases 10, 21, 33, 34, 133 |
| **F7** (P3) | New acceptance case 134 with the command FDS, the loop of the review over the descriptors 3 to 9. Three things differ from the proposal, each for a reason. It writes into a file and not to its output, so the final log is still the header alone. It ends with a look at a descriptor that it opened itself (`probe-ok`), so an empty answer cannot come from a look that does not work. And it compares with what a child of the test itself gets, not with an empty list, because a test process can hold a descriptor that every child inherits, and the wrapper passes such a one on (LIM17). The comparison is taken a second time when it fails: from reading `std`, on macOS a pipe is marked as not inherited in a second call, which another thread of a test binary can interleave with (U8). The command ends at once and needs no signal. | `spec.md`: O2 (the list of what a step holds), XL11, 8.4, 8.5, LIM17, U1, U8. `test-cases.md`: the command FDS, case 134 and its paragraph, check 116 |
| **F8** (P3) | “No test of the capture can hang” in front of the unit tests, with three means: pipes in memory, scripted sources that never wait and panic at a limit of reads with a text that names what was waited for, and bounded waits of at most 100 000 turns. Cases 87, 88 and 89 are rewritten over scripted sources; 135 and 136 are built the same way. | `spec.md`: XL4, 8.2. `test-cases.md`: the head of “Unit tests”, cases 85, 87, 88, 89, 135, 136, the fifth safety rule |
| **F9** (P3) | The five points. (1) Section 7 and XL2 say that XL2 widens 120 X7 by one command, and why that is safe: the pure target never names `pero_exe`. (2) Case 68: the sentence on the process that still runs is an explanation below the table, marked as one. (3) Case 64 asserts the `out` lines alone. Cases 63 and 65 keep the whole log: in 63 the shell has replaced itself with `sleep`, and in 65 it is killed, so no shell is left that could report a job. (4) O7 no longer says “never delays”; LIM8 says that a write in place holds the stop sequence up for as long as the disk blocks. (5) Check 115 says that it is the only cover of `LogFileError::Append`. | `spec.md`: section 7 (head, XL2), O7, LIM8. `test-cases.md`: cases 64, 68 and their paragraphs, check 115 |
| **F10** (P3) | Section 10 has the missing notes. 112: a log is also missing while an attempt starts, and after a wrapper that SIGTERM ended before it listened; a reader treats it as a log without entries. 200: the mask holds exactly the values of the one `fetch` for that step, because it is an oracle and lives in the parent of the step; the daemon calls none of the four types; what a standing test clock does to the bound. 132: rewritten to agree with section 10 of the approved 132 specification: plain strings handed over with `expose()`, a value of one line, not empty, at most 32 768 bytes, so a value that ends with a line feed and one that is not UTF-8 do not arise with the first provider; both are kept as a note for a later provider. For the person: which cases change if the group is killed after every step. | `spec.md`: section 10 (112, 200, 132, “For the person”), A5. `docs/open-questions.md`: A5 |
| **F11** (P3) | M9 is tighter: a prepared mask holds at most 64 bytes for each byte of a value, and a constant of at most 4 096 bytes, in flat tables (it was 128). Why 64 is enough is in M9: 48 bytes with numbers of 64 bits and 24 with numbers of 32 bits, counted from the states and the edges of the prototype’s automaton and not measured in a program that has such tables (U5). The longest value of 132 then takes about 2 MiB in the one wrapper whose step has it. | `spec.md`: D11, section 3, M9, U5, the note for 132. `test-cases.md`: check 114 |
| **F12** (P3) | The specification says who uses the four public types: the wrapper process alone in the first version; the daemon calls none of them and writes no log file. Y9 asks the documentation of the crate to say so, and check 137 reads it. | `spec.md`: D17, “Who uses what” in section 4, Y9, the note for 200. `test-cases.md`: check 137 |
| The estimate | 1 500 to 2 000 lines of acceptance tests, as the review expects. | `spec.md`: section 11 |

### What else changed

Each of these follows from a finding, but goes a step beyond its text, so the reviewer should see it named:

- **A read that failed is a forced end too** (O6). Iteration 1 ended the stream there and wrote the held bytes. The reason of F4 holds for it unchanged: the wrapper stops reading while a writer may still write.
- **The bytes of a read that returns at the bound or later are not written** (H3, O4). Without this the last thing in a log would depend on which of two ready events the runtime took first.
- **O2 lists what a step holds**: the descriptors 0, 1 and 2, and what the wrapper closes. Case 134 needed something exact to check.
- **XL7 and case 125** gain `pgrep -P <id of the wrapper>`, which finds the shell of a wrapper that hangs.
- **Case numbers.** No case of iteration 1 changed its number. The new ones are 130 to 138, each the last row of its table: 130 and 131 with the mask, 132 and 133 with the encoder, 134 with the capture, 135 and 136 with the unit tests, 137 and 138 with the checks.

### Test cases by kind

| Kind | Iteration 1 | Iteration 2 | Numbers |
| --- | --- | --- | --- |
| A, without a process | 45 | 49 | 1 to 45, 130 to 133 |
| A, with a real wrapper | 24 | 25 | 51 to 74, 134 |
| U | 20 | 22 | 80 to 99, 135, 136 |
| C | 12 | 14 | 110 to 121, 137, 138 |
| I | 8 | 8 | 122 to 129 |
| All | 109 | 118 | |

### What was run

No `pero` process was started, no signal was sent, no `cargo` command was run, and nothing was removed. Everything is under `target/design2-121/` of this worktree.

- **How much a pipe takes on macOS** (`pipe_size.py`, output in `pipe_size.out`; Darwin 27.3.0). One process, no child, writes that do not block. An empty pipe took 65 536 bytes in all with writes of 1, 512, 4 096, 8 440, 11 290, 16 384, 16 385, 20 001 and 65 536 bytes, and 65 493 with writes of 57 bytes. One write of 20 001 bytes was taken whole. One round of BIG, written line by line, was taken whole. **Linux was not measured**: 65 536 bytes is the capacity that `pipe(7)` documents.
- **BIG**, the text of `test-cases.md` (`big.cmd`): `sh -n` and `dash -n` accept it. Run under `/bin/sh` and `/bin/dash` with all 16 files of its gates already there and its output sent to files: code 0, 1 600 lines and 91 520 bytes on standard output, 1 600 lines and 90 320 bytes on standard error, the same bytes under both shells. The rounds 0 to 9 have 11 290 bytes each and the rounds 10 to 15 have 11 490; the longest line has 58 bytes with its line feed. With a budget of no rounds and no file (`big0.cmd`): code 9 under both, 11 290 bytes on standard error and none on standard output. **Not run:** BIG with a gate that waits, and BIG against a pipe.
- **FDS**, the text of `test-cases.md` (`fds.cmd`): accepted by both shells. With no descriptor from 3 to 9 open: code 0, `fds.txt` is `probe-ok`, nothing on either output. With 3 and 5 opened on purpose: `open-3`, `open-5`, `probe-ok`; with 3, 5 and 7: `open-3`, `open-5`, `open-7`, `probe-ok`. Each child ended at once. In the shell of this session a child inherits no descriptor from 3 to 9; what a test binary under `cargo test` hands on was not looked at.
- **The second prototype** (`proto2.rs`, pure functions over bytes, built with `rustc -O`; output in `proto2.out`):
  - The mask that is cut off equals the reference of M6 at every position of 20 000 streams, 295 675 looks, and also the stronger sentence: of the whole stream, no byte of an occurrence was appended as it is.
  - The encoder that is cut off equals the list of V12 in 468 654 cases, with a small entry limit so that the border of an entry is met often.
  - The fixed examples of cases 130 and 132 and of unit cases 85 and 88 give what the cases expect.
  - Case 133: `a *** b` at all 276 pairs of cuts.
  - Case 33 as it is described now equals the reference: 2 000 short rounds pushed twice and 200 long rounds, 4 889 KiB pushed in all, the longest stream 32 804 bytes, 243 continued entries, 48 ms in an optimised build.
  - Memory, counted: one value of 4 096 bytes takes 72.0 bytes per byte in the prototype, which keeps a list per state, and would take 48.0 in flat tables with numbers of 64 bits and 24.0 with numbers of 32 bits. One value of 32 768 bytes: the same ratios, 1 572 896 bytes with numbers of 64 bits. A thousand values `value-NNNN-not-real`: 37.2, 25.6 and 12.8.
- Looks for processes: `pgrep -fl pero` at the pause and before the last edits found nothing. The look after the commit found two processes of another session, both in the worktree `140-access` (ids 64046, a shell that runs its tests, and 65589, its test binary `pero_access-…`); they are not of this task and were left alone. `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"` found nothing.

### For the design reviewer

- The bound and the turn of the sequence: H3, O7, Y2, with unit cases 89 and 135 and checks 111 and 113.
- The two ends of a stream: D19, M6, V12, the calls in 4.3 and 4.4, cases 130 to 132. `ref_cut_off` in the conventions is the reference that a test computes.
- Case 58 and XL3: the text of BIG is in a block of its own in `test-cases.md`, because a table cell cannot hold it readably.
- Case 134 asserts a comparison and not an empty list; the paragraph below its table says why, and why it is taken twice.
- What iteration 1 said under “For the design reviewer” still holds, with these corrections: the bound of the mask is 64 bytes per byte of a value, not 128; the largest log of a test is 274 651 bytes, in case 58; and the generated cases push megabytes, not hundreds of megabytes.

### For the acceptance test author

- The two targets are as iteration 1 describes them. New in `wrapper_logs_pure`: cases 130 to 133. New in `wrapper_logs`: case 134. Rewritten: 33, 34 and 58. Changed in what they assert: 64 (the `out` lines alone). Cases 10 and 21 name their seeds now.
- Two new public items: `MaskStream::cut_off(&mut self)` and `LogEncoder::cut_off(&mut self, at, stream, out)`. Two new functions of the test: `ref_held` and `ref_cut_off` (conventions).
- BIG and FDS are to be copied byte for byte from their blocks in `test-cases.md`; a line of BIG has 48 dots.
- The gates of case 58 (“wait until the log has n lines”, “write `go-<r>.txt`”) and the child of case 134 are code of the target’s own `support.rs`. Nothing of the frozen harness changes, and nothing new is needed from it: `launcher`, `wait_wrapper` and `wait_for` are enough. `tests/acceptance/tests/platform/support.rs` already starts a child with `std::process::Command`, so case 134 does nothing new for the crate.
- Case 134 is the only test that starts a process outside the launcher (XL11). Its child ends at once; collect it with `status()`.
- A generated case reads neither the time nor the randomness of the system: the generator is the xorshift of the conventions with the seed of the case.
- Expect 1 500 to 2 000 lines.

### For the developer

- **The order** (U1, XL2): the unit tests without `real::` and the pure target first. Unit cases 83 to 89, 135 and 136 are to be green before case 58 meets a real command.
- **The loop of the capture.** After every read that returned bytes, compare the time of that read with the bound (H3). Between two reads of one pipe, give the stop sequence its turn (O7). No inner loop that reads one pipe until it has nothing more, and no choice among ready events that takes a ready read first every time (Y2). Unit cases 89 and 135 fail a loop that does otherwise.
- **The two ends.** `end` only after a read that returned no bytes; `cut_off` at the bound and after a read that failed (check 138).
- **The mask.** Flat tables, within 64 bytes per byte of a value (M9, check 114). The prototypes keep a list per state and take 72: their layout is not the one to copy. They are scratch under `target/` and may be gone after a `cargo clean`.
- **The unit tests of the capture** use scripted sources with a limit and bounded waits, as the head of “Unit tests” says. None may await the capture without a bound.

### Left behind

Nothing was removed, because no session of the loop runs `rm`. No process of this session is left: it started only children that ended at once.

- `/private/tmp/claude-502/s/192299795534/scratchpad/132-spec.md`: a copy of the 132 specification, written by `git show` for reading. It is outside the repository.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/design2-121/`, 120 files in 14 folders, all ignored by git:
  - `pipe_size.py`, `pipe_size.out`: the measurement of the pipe.
  - `proto2.rs`, `proto2` (the built program), `proto2.out`, `build2.out`: the second prototype.
  - `big.cmd`, `big0.cmd`, `fds.cmd`, `dots.len`: the texts of the commands.
  - `edit_tc1.py`, `edit_tc2.py`, `edit_tc3.py`, `notes_tail.md`, `edit_notes.py`, `edit_oq.py`: the scripts and the text that applied the edits of this iteration.
  - `big-sh/`, `big-dash/`, `giveup-sh/`, `giveup-dash/`: a first run of BIG, each with `out.txt` and `err.txt`, the first two also with `go-0.txt` to `go-15.txt`.
  - `fds-sh.out`, `fds-sh.err`, `fds-dash.out`, `fds-dash.err`, `fds-sh-35.out`, `fds-sh-35.err`, `fds-dash-35.out`, `fds-dash-35.err`, `fds-inherited-sh.out`, `fds-inherited-sh.err`, `fds-inherited-dash.out`, `fds-inherited-dash.err`: a first run of the loop of the review.
  - `v2/big-sh/`, `v2/big-dash/`, `v2/giveup-sh/`, `v2/giveup-dash/`, `v2/fds-sh/`, `v2/fds-dash/`, `v2/fds35-sh/`, `v2/fds35-dash/`: the runs of the final texts, each with `out.txt` and `err.txt`, the `big` folders with their sixteen `go` files and the `fds` folders with `fds.txt`.
- The scratch of iteration 1 (`target/design-121/`) and of design review 1 (`target/dr1-121/`) is still there, as their notes list it.
