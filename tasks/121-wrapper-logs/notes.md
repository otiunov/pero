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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 2 approved them, without reading `crates/pero-wrapper/src`. New files only: no existing file under `tests/acceptance/` changed, no manifest and no line of `Cargo.lock`. Nothing under `crates/` was touched, not in a copy either.

### For the main session

- **74 tests, one per kind A case**: 49 in `wrapper_logs_pure` (cases 1 to 45 and 130 to 133) and 25 in `wrapper_logs` (cases 51 to 74 and 134). A test is named `case_NNN_…`, so `cargo test … case_058` finds it.
- **The acceptance crate does not build on this branch until the developer adds the public items of section 4** (`StepStart::log_file`, `StepStart::mask`, `MASK_TEXT`, `LOG_DRAIN`, `Mask`, `MaskStream`, `LogEncoder`, `LogFile`, `LogFileError`). That is the normal state after step 2a. Since one crate holds all acceptance targets, `scripts/check.sh` is red on the branch until then.
- **`wrapper_logs_pure` was run, `wrapper_logs` was compiled and not run.** Details under “What was run”.
- **One gap in `test-cases.md`**, found by a seeded fault and not closed by me, because a new case goes through specification review: no kind A case pushes into a `MaskStream` after `finish` when the stream before ended inside a covered run. Details under “Seeded faults”.
- **Nothing blocks the task.** No case needed a change of the harness or of a manifest.
- **No process is left.** Leftover files are scratch under `target/at-121/`, listed at the end.

### The files

All new, 3 141 lines.

`tests/acceptance/tests/wrapper_logs_pure/` (no process; names neither `Launcher`, `launcher`, `start_daemon` nor `pero_exe`, and uses nothing of `pero_acceptance`):

| File | Lines | Tests |
| --- | --- | --- |
| `main.rs` | 38 | none: the documentation of the target and its modules |
| `support.rs` | 303 | none: `masked`, `masked_byte_by_byte`, `ref_mask`, `ref_held`, `ref_cut_off`, `ref_entries`, the lines of `out`, `read_after` (015, 5.9), the generator `Xorshift` |
| `mask.rs` | 452 | 15: cases 1 to 13, 130, 131 |
| `encoder.rs` | 551 | 21: cases 14 to 20, 22 to 32, 35, 132, 133 |
| `encoder_generated.rs` | 333 | 3: cases 21, 33, 34 |
| `file.rs` | 235 | 9: cases 36 to 44 |
| `step.rs` | 47 | 1: case 45 |

`tests/acceptance/tests/wrapper_logs/` (a real wrapper, only through `pero_acceptance::launcher`):

| File | Lines | Tests |
| --- | --- | --- |
| `main.rs` | 61 | none: the documentation of the target and its modules |
| `support.rs` | 423 | none: the 19 commands, `Case` (the folders, “the step of”, start, the result, the gates, the clock), `read_log` (8.3), `wait_for_log_lines`, `final_log` |
| `capture.rs` | 353 | 13: cases 51 to 62, 134 |
| `stop.rs` | 208 | 7: cases 63 to 69 |
| `failures.rs` | 137 | 5: cases 70 to 74 |

### The tests and their cases

`wrapper_logs_pure`, `mask.rs`:

- 1 `case_001_a_value_in_one_piece_is_replaced`
- 2 `case_002_the_table_of_m3`
- 3 `case_003_a_stream_divided_at_any_position_gives_the_same`
- 4 `case_004_a_stream_pushed_byte_by_byte_gives_the_same`
- 5 `case_005_what_is_held_back_and_when_it_is_settled`
- 6 `case_006_the_replacement_comes_when_the_first_byte_of_its_run_is_settled`
- 7 `case_007_finish_lets_the_held_bytes_go_and_begins_a_new_stream`
- 8 `case_008_empty_values_repeated_values_and_the_order_of_the_values`
- 9 `case_009_longest_is_the_length_in_bytes`
- 10 `case_010_generated_streams_equal_the_definition_however_they_are_divided`
- 11 `case_011_values_of_wide_characters_that_overlap_are_one_run_of_valid_text`
- 12 `case_012_a_thousand_values_and_one_long_value`
- 13 `case_013_debug_of_the_mask_and_of_a_stream_shows_no_value_and_no_byte`
- 130 `case_130_a_stream_that_is_cut_off_drops_what_was_held`
- 131 `case_131_generated_streams_cut_off_at_every_position`

`wrapper_logs_pure`, `encoder.rs`:

- 14 `case_014_one_line_is_one_entry_of_35_bytes`
- 15 `case_015_the_example_of_the_encoder_alone`
- 16 `case_016_an_entry_carries_the_time_of_the_call_that_completed_it`
- 17 `case_017_the_two_streams_are_apart`
- 18 `case_018_empty_lines_and_calls_that_append_nothing`
- 19 `case_019_nothing_but_the_line_feed_is_taken_from_a_text`
- 20 `case_020_bytes_that_are_not_text_become_the_replacement_character`
- 22 `case_022_a_line_of_exactly_one_entry_is_not_followed_by_an_empty_one`
- 23 `case_023_an_entry_is_written_when_the_first_character_that_does_not_fit_arrives`
- 24 `case_024_no_character_is_cut_at_the_border_of_an_entry`
- 25 `case_025_a_long_line_in_two_calls_and_its_end`
- 26 `case_026_after_end_the_stream_begins_again`
- 27 `case_027_a_value_across_the_cut_of_two_entries_is_masked`
- 28 `case_028_a_value_in_two_reads_is_masked`
- 29 `case_029_a_value_with_a_line_feed_is_masked`
- 30 `case_030_the_end_of_a_stream_that_looks_like_the_beginning_of_a_value`
- 31 `case_031_a_line_feed_that_may_begin_a_value_is_held_back`
- 32 `case_032_what_out_held_before_stays_in_front`
- 35 `case_035_debug_of_the_encoder_shows_no_value_and_no_byte`
- 132 `case_132_a_stream_that_is_cut_off`
- 133 `case_133_a_value_of_wide_characters_is_masked_at_every_pair_of_cuts`

`wrapper_logs_pure`, `encoder_generated.rs`:

- 21 `case_021_generated_bytes_become_text_however_they_are_divided`
- 33 `case_033_generated_streams_give_the_entries_of_the_reference`
- 34 `case_034_two_generated_streams_that_alternate_stay_apart`

`wrapper_logs_pure`, `file.rs` and `step.rs`:

- 36 `case_036_create_leaves_a_file_of_exactly_the_header`
- 37 `case_037_append_writes_behind_what_the_file_holds`
- 38 `case_038_a_reader_with_an_open_handle_sees_the_file_grow`
- 39 `case_039_create_replaces_a_file_and_never_changes_it`
- 40 `case_040_a_temporary_file_that_was_left_behind_is_taken_over`
- 41 `case_041_a_folder_that_does_not_exist_gives_the_create_error`
- 42 `case_042_a_path_without_a_file_name_is_an_invalid_input`
- 43 `case_043_a_folder_at_the_path_of_the_log_is_left_as_it_was`
- 44 `case_044_what_the_encoder_and_the_file_write_is_read_back_as_a_log`
- 45 `case_045_debug_of_a_step_shows_no_value`

`wrapper_logs`, `capture.rs`:

- 51 `case_051_the_two_streams_of_a_command_are_in_its_log`
- 52 `case_052_a_command_that_writes_nothing_leaves_a_log_of_the_header`
- 53 `case_053_the_lines_of_each_stream_keep_their_order`
- 54 `case_054_an_entry_carries_the_time_of_the_clock_at_its_read`
- 55 `case_055_a_last_line_without_a_line_feed_is_an_entry`
- 56 `case_056_a_long_line_is_cut_into_two_entries`
- 57 `case_057_a_byte_that_is_not_text_becomes_the_replacement_character`
- 58 `case_058_every_round_of_a_large_output_is_in_the_file_before_the_command_goes_on`
- 59 `case_059_the_standard_input_of_the_command_is_at_its_end`
- 60 `case_060_the_last_words_of_a_command_that_fails_are_in_its_log`
- 61 `case_061_a_value_to_mask_reaches_no_file_of_the_attempt`
- 62 `case_062_a_value_that_is_written_in_two_parts_is_masked`
- 134 `case_134_a_step_holds_no_descriptor_of_the_wrapper`

`wrapper_logs`, `stop.rs`:

- 63 `case_063_the_timeout_stops_a_command_whose_output_is_captured`
- 64 `case_064_output_that_is_written_during_the_stop_is_captured`
- 65 `case_065_after_the_kill_the_pipes_end_and_the_capture_with_them`
- 66 `case_066_a_request_right_after_the_start_leaves_a_whole_log_or_none`
- 67 `case_067_the_capture_goes_on_until_the_pipes_end_and_the_end_time_does_not_wait`
- 68 `case_068_a_pipe_that_stays_open_is_read_for_the_drain_time_and_no_longer`
- 69 `case_069_a_stop_request_stops_a_command_whose_output_is_captured`

`wrapper_logs`, `failures.rs`:

- 70 `case_070_a_command_that_cannot_be_started_leaves_a_log_of_the_header`
- 71 `case_071_a_log_that_cannot_be_created_stops_the_step_before_it_starts`
- 72 `case_072_a_file_at_the_path_of_the_log_is_replaced_and_never_changed`
- 73 `case_073_a_step_without_a_log_file_has_no_log_and_its_mask_has_no_effect`
- 74 `case_074_once_the_result_exists_the_log_never_changes_again`

### Applied on the word of design review 2

These three differ from the text of `test-cases.md` and were applied because `design-review-2.md` and the main session say so, not on a judgement of mine.

- **F15, case 134.** The test asserts that every line of the step’s `fds.txt` is a line of the `fds.txt` of the test’s own child, not that the two files are equal byte for byte. Equality would freeze limit LIM17, which a later platform task may close. That the last line of the step’s file is `probe-ok` is asserted as the case says. The second round is taken when this comparison fails, where the case says “when the two files differ”.
- **F16, case 134.** When the test takes its second round it writes one line to its standard error: `case 134 takes its second round: …`, with the lines of both files of the first round.
- **F18, first point.** A look at a log file that does not exist yet counts as no lines, so “wait until the log has n lines” keeps waiting and does not fail on the missing file. Every other read of the log fails when the file is missing.

### Where a case left a choice, and what I took

None of these contradicts the case; each is a point that the case leaves open and the code had to fix.

- **The generator (cases 10, 21, 33, 34, 131).** The conventions fix the three shifts and the seed, and say that the draws come in a fixed order. They do not say how a draw becomes a number below `n`: the tests take `(draw >> 32) % n`, the upper half of the draw, because the lowest bits of a xorshift are its weakest. The order of the draws is the order of the words of each case: the alphabet, the number of values, for each value its length and then its letters, the length of the stream and then its letters; the pieces of a division are drawn while the stream is pushed. A different reduction or order gives other inputs of the same kind, so no implementation depends on it.
- **“Letters” in cases 10 and 131** are members of the alphabet, so `é` and `€` count as one letter and a stream of 23 letters can have up to 69 bytes.
- **“Every second long round” in case 33** is every long round with an odd number, counted from 0.
- **Case 33, its own size.** The sentence “a long stream has at most about 33 000 bytes, and the case pushes about 5 MB in all” is checked as bounds on what the test generates (it guards the test, not the product).
- **The order in cases 54, 62, 63, 64, 67 and 69**, which write “the result; the final log”: the test takes the result, then waits for the wrapper to end with 0, then reads the final log. The conventions say both that every case ends with “the wrapper ends with 0” and that the final log is the log read after the wrapper has ended.
- **“As 51”** (cases 52, 53, 55 to 57, 59 to 61) is read as the action of case 51. `exited 0` and “no `stop`” are asserted where the case names them, and also in 53, 55, 56, 57 and 61, where the case is silent and the command plainly ends with 0.
- **Case 66** matches on `code()` and `signal()` of the status that `wait_wrapper` returns; anything but (code 0) or (no code, signal 15) is a panic. In outcome (i) the result file must exist.
- **Case 68** moves the clock inside the probe of `wait_for`, at every look that does not find the result file, through `Sandbox::clock().advance(LOG_DRAIN)`. The lines are asserted by stream and text and by their number; their times are not, as the case names none.
- **Case 74** reads the bytes of the log inside the same probe that finds the result file. It then also runs the checks that every result gets.
- **Case 72** takes the result only for the checks that every result gets; it asserts nothing about the exit, as the case names none.
- **Case 38** asserts, beyond the two sentences of the case, that each read is the read before it plus exactly the line appended. It follows from G4 and from case 37.
- **Case 9** cannot tell a length in bytes from a count of characters with the values it names; a stand-in whose `longest()` counted characters failed case 10 alone. Recorded as an observation, the case is written as given.

### Process safety

- The tests of `wrapper_logs` start a wrapper only through `pero_acceptance::launcher` and wait only with `wait_for` and `wait_wrapper`. No test calls `send_signal`, `kill`, `killpg` or `libc`, none starts a process group, and none builds a process id. The only request to stop goes through `started.stopper().request_stop()`, in cases 66 and 69, for a step that the test started and holds.
- The one child that a test starts itself is that of case 134 (XL11): `/bin/sh -c FDS` with `std::process::Command`, the working directory `base`, the environment `PATH` = `STEP_PATH` alone, `/dev/null` three times, collected with `status()`.
- The 19 commands were compared byte for byte with the table and the two blocks of `test-cases.md` by a script: all equal. BIG has 379 bytes and 48 dots in each of its two `echo`; FDS has 154 bytes.
- No test reads the system time or sleeps. Time moves only through the clock file of the sandbox.

### What was run

Nothing was built or run in the workspace of the worktree: its `target/debug` does not exist. Everything ran in a scratch workspace under `target/at-121/ws/`, with `CARGO_TARGET_DIR=target/at-121/build` and `--offline`. That workspace has three packages, and its test targets point at the test files of the worktree by path, so the files that were checked are the files that are committed:

- `standin`: a package named `pero-wrapper-standin`, written from the specification alone. It has working `Mask`, `MaskStream`, `LogEncoder`, `LogFile`, `LogFileError`, `MASK_TEXT`, `LOG_DRAIN` and the builder `StepStart`. It also has `Launcher`, `StartedStep`, `Stopper`, `StopRequest` and the three error types as **signatures only**: their one constructor and every method panic. It starts no process and sends no signal, and it holds no code that could. It is not a stand-in for the wrapper process.
- `pure`: the target `wrapper_logs_pure` against the stand-in.
- `acc`: a package named `pero-acceptance` whose library is `tests/acceptance/src/lib.rs` of the worktree and whose dependencies are a subset of those of the real manifest, with the stand-in in the place of `pero-wrapper`. It holds both new targets.

Results, on the committed files:

- **`wrapper_logs_pure`, run**: 49 passed, 0 failed, in 1.6 s (`target/at-121/logs/pure-run-2.log`). The test binary was started under `perl -e 'alarm shift; exec @ARGV' 300`, with its output in a file.
- **`wrapper_logs`, compiled and not run**: `cargo test --offline -p pero-acceptance --test wrapper_logs --test wrapper_logs_pure --no-run` ends with 0, so the 25 tests type-check against the interface of the specification and against the frozen harness. The binary was never started. Reason: XL2 and 120 X7 let the acceptance tests with a wrapper run only on a tree whose unit tests are green, and they are written for a wrapper that captures; the wrapper of main has no capture, and the stand-in has no wrapper at all. The rules do not clearly allow a run, so there was none. The first run of these 25 tests is the developer’s, in the order of U1.
- **Clippy**: `cargo clippy --offline -p pero-acceptance -p at121-pure --all-targets -- -D warnings` with `CLIPPY_CONF_DIR` set to the root of the worktree, so that `clippy.toml` applies: nothing found in the test files.
- **Format**: `cargo fmt --all -- --check` in the worktree ends with 0.
- **Not done**: a build of the real `pero-acceptance` on this branch. It would fail on the items of 121 that do not exist yet, as said above.
- **Looks for processes (XL7)**, after the last run: `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-` and `pgrep -fl wrapper_logs-` each found nothing. No `kill`, `pkill` or `killall` was run, and no `rm`.

### Seeded faults

The stand-in has 79 faults, each switched on by the environment variable `AT121_FAULT=<number>`; `target/at-121/run-faults.sh` runs the pure test binary once for each and writes `target/at-121/faults/summary.tsv` (the number, the exit code, how many tests failed, their case numbers). They cover the mask (what is held back, runs, overlaps, empty and repeated values, `longest`, `finish`, `cut_off`, `Debug`), the encoder (the time of an entry, the two streams, the cut at 16 384 bytes and at a character, `continued`, `end`, `cut_off`, what `out` held before, `Debug`), the file (the temporary file, the rename, replacing and not changing, the errors and their texts, `append`) and `StepStart` (`Debug`).

- **78 of 79 are caught.** 30 of them by exactly one test, which shows that the cases are not redundant there: for example the faults of the forced end by cases 131 and 132 alone, and those of the temporary file by case 40 alone.
- **Not caught, fault 20**: `MaskStream::finish` does not forget that a run was open. A stream that ended inside a covered run and a next stream on the same `MaskStream` that begins with an occurrence then share one `***`, so the second stream shows no replacement at its start. M6 says that `finish` begins a new stream. No kind A case reaches it: case 7 pushes again after `finish`, but not after a stream that ended in a run, and case 131 covers the same for `cut_off` (fault 80, caught). I added no test for it, because the tests follow `test-cases.md` and a new case goes through specification review. **Proposed case** for the designer or as a unit test of the developer: the mask of `ab`; `push(b"ab")`, `finish`, `push(b"ab")`, `finish` gives `******`, not `***`.
- One fault is caught less cleanly than `summary.tsv` shows: 82, an entry limit that is one byte too high. Six tests fail under it. Cases 23 and 132 fail on their own assertions; in cases 25, 27, 33 and 34 the stand-in itself panics, because `encode_line` of the contracts refuses a text of 16 385 bytes. A product with this fault would fail in its own way there, so only 23 and 132 are counted on.

### Left behind

Nothing was removed, because no session of the loop runs `rm`. All of it is ignored by git and goes with `cargo clean` in the worktree, which removes `target/`.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/at-121/ws/`: the scratch workspace (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and the packages `standin`, `pure` and `acc`).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/at-121/build/`: its build output, 617 MB.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/at-121/run-faults.sh`, `faults/` (one log per fault, `summary.tsv`, and `summary-1.tsv` of the first run), `logs/` (the outputs of the builds, runs, clippy and format checks) and the empty folder `cwd/`.

The tests of `file.rs` and the stand-in work in folders of `tempfile::tempdir()`, which remove themselves; the stand-in removes its own temporary file there when a `create` fails, as G3 asks. No process of this session is left.

## Development, iteration 1

Main ffcec34 was merged into the task branch first, as its own commit 9e9a0bf, without a conflict. No push, no pull request.

### For the main session

- **The specification is implemented whole**: the four public types, the two builder calls, the two constants, the two members of the private document, and the capture in the wrapper process.
- **All 74 frozen cases pass**, 49 in `wrapper_logs_pure` and 25 in `wrapper_logs`, each target four times in a row. The first run of `wrapper_logs` was green: no frozen test had to be questioned, and none contradicts the specification as far as I can see.
- **Nothing outside the task’s files changed**: no manifest, no `Cargo.lock`, no other crate, no line under `tests/acceptance/`, and `crates/pero/src/engine.rs` is as it was.
- **The code that decides which id is signalled is untouched.** `shell.rs` changed in two places only: the two outputs of the shell are pipes when the document names a log file, and a new method hands out their reading ends. `sequence.rs`, `signals.rs`, `launcher.rs` and `adopted.rs` have no changed line. No new call of `send_signal` and no new path to a signal exists.
- **Nothing blocks the task.** No process is left.

### What was built, and where

All under `crates/pero-wrapper/src/`.

| File | Lines | What |
| --- | --- | --- |
| `mask.rs` (new) | 379 | `MASK_TEXT`, `Mask`, `MaskStream`: the automaton of D11 in flat tables, and the masking of one stream with `push`, `finish`, `cut_off`, `held` |
| `encoder.rs` (new) | 294 | `LogEncoder`: text (V1), mask (V2), cut into lines and entries (V3 to V5), with `push`, `end`, `cut_off` |
| `logfile.rs` (new) | 103 | `LogFile` and `LogFileError`: creation through `.name.tmp` and one rename, then appends through the same handle |
| `capture.rs` (new) | 332 | `LOG_DRAIN`, and the capture of Y4: two sources, a sink, the clock, and the future that waits for the shell |
| `document.rs` | +57 | The members `log_file` and `mask`, `StepStart::log_file`, `StepStart::mask`, and a `Debug` of the document written by hand (Y8) |
| `shell.rs` | +24 −4 | Pipes for a step with a log file, `/dev/null` as before for one without; `HeldShell::take_outputs` |
| `command.rs` | +70 | The order of G6, J1, J2, and the capture run in the one future of `run_with`, next to `supervise` |
| `lib.rs` | +41 | The exports, and the documentation of the crate (Y9, the limit of F15, the wording of F18) |

Unit tests, under `crates/pero-wrapper/src/tests/`: `mask.rs` (new, 8 tests), `encoder.rs` (new, 6), `logfile.rs` (new, 2), `capture.rs` (new, 14), and additions to `document.rs` (4), `types.rs` (1) and `real.rs` (2). `sequence.rs` of 120 changed in visibility only: its script, its scripted shell and two helpers are `pub(super)`, and `Script::start` is divided into `Script::parts`, which builds the scripted shell, its listeners and its step, and the start of the task. No test of 120 was removed or changed in what it asserts.

### How the capture works

- **One future, no thread, no task** (D5, Y1). `capture::run` takes the future that waits for the shell (`supervise`, unchanged) and polls it itself. The work is done in passes. One pass: first the turn of the wait for the shell and of the stop sequence; then at most one read of standard output and at most one read of standard error, each of at most 65 536 bytes; then, only when nothing was read, the sleep for the bound. After a pass that read something the capture gives the runtime one turn with `tokio::task::yield_now` and begins the next pass.
- So between two reads of one pipe the stop sequence is polled, after a turn of the runtime, which is what shows a listener of the system its signal (O7, F14). There is no inner loop over one pipe and no choice among ready events (Y2).
- **The bound** (H3): when the wait for the shell returns, its `ended_at` gives the bound, and the capture creates one `clock.sleep_until(bound)`. A read that returns bytes at the bound or later is not written, both streams are cut off, and no read follows. The sleep is polled in a pass that read nothing.
- **The ends** (check 138): `LogEncoder::end` is called in one place, after a read that returned no bytes. `LogEncoder::cut_off` is called at the bound and after a read that failed. Neither is called when the wait for the shell failed (H8) or after an append failed (J3): nothing is written to the log any more in those two places.
- **The order in `run_with`** (check 118): input and document; listeners; `LogFile::create`; the mask is prepared; `started_at`; the shell. The result is written after `capture::run` has returned, which drops the pipes and the log file.

### Where I read the specification one way among several

Each is the simplest reading that I found to contradict nothing. The first four are also in `docs/open-questions.md`, section `## 121-wrapper-logs`, as the assumptions D1 to D4 of development.

1. **O7 and F14, what gives the listeners their turn**: `yield_now` after every pass that read something (above). Nothing rests on the budget of Tokio.
2. **`Debug` of a `StepStart` leaves the command out.** I2 names the environment and the values to mask; I4 says that no log line holds the command. A command line can hold a value, so the text shows neither. It shows the run, the step, the attempt, the working directory, the two paths, the names of the variables, the timeout, the grace and the number of values to mask.
3. **After a failed append the bytes are dropped before they are encoded** (J3, J4). The clock is still read after every read, because the bound of H3 needs it.
4. **F15**, below.
5. **J2**: when a listener cannot be installed, the log is created and a failure of that creation is ignored; the result is the one of 120 R4 in both cases.
6. **J1, “the path as the document has it”**: the text is built from the string of the document, `: ` and the `Display` text of the error of the system, and goes through the same function that puts the error of a failed start into one line. Both times are the clock read when `LogFile::create` has failed.
7. **H3, the clock at the bound**: each stream that is cut off reads the clock once more (Y2: “once for every stream that it ends or cuts off”). When the bound is found by a read of standard output, standard error is not read in that pass.
8. **H1, both streams end while the shell runs**: the log file is closed then, and the result waits for the shell alone.
9. **A pipe that the shell did not give**: `take_outputs` returns options, and a missing reading end is a stream that is not read. Tokio gives both for a child that was started with two pipes, so this path is not reached.
10. **The numbers of the mask are `usize`**, not 32 bits: a state has four numbers and every state but the first one edge of a byte and a number, which is 41 bytes for each byte of a value on a 64-bit system. The one table with an entry per byte value belongs to the first state alone, 2 048 bytes, inside the constant of M9. `the_prepared_values_stay_within_their_bound` counts this from the tables for a value of 4 096 bytes, one of 32 768 and a thousand values.
11. **The log file is opened for writing, not with the append flag of the system.** `std` refuses “append” together with “empty the file”, which G1 needs for a temporary file that was left behind. The one handle stands at the end of its file and is the one writer (G4, G5); there is no seek.
12. **`Debug` of a `Mask`** shows the number of values and nothing else, not their lengths.
13. **An entry that could not be encoded would be dropped.** `encode_line` of 015 fails for a text that is too long or holds a line feed; the encoder gives it neither, so the error is not reached. V11 forbids a panic, so the result is not unwrapped.

### The notes of design review 2 and of the acceptance test author

- **F13.** Unit case 89 is written with list 1 of 120 S10: the recorder holds `Terminate→Group`, `Kill→Group`. `test-cases.md` says `Terminate→Group` alone, which is wrong for a scripted shell that ends at the termination signal (the sweep of 120 S6). The 101 reads, `signaled 15` and `timeout` are as the case says. The file `test-cases.md` is not mine to change and still has the old list.
- **F14.** New unit test beside case 89, `a_pipe_that_is_always_readable_does_not_keep_a_stop_request_waiting`: a scripted source that is ready at every read fires the scripted listener for a stop request inside its read 100. Expected and found: 101 reads, `requested`, `signaled 15`, the same two records. It has no number in `test-cases.md`.
- **F15.** The question is in `docs/open-questions.md` as D1 of development, for the person, with the note for 232 and 301. The documentation at the head of `lib.rs` states the pass-through as a limit, in the words “One limit is stated and not promised as behaviour”.
- **F18.** Second point: the head of `capture.rs` names the two places where the reading stops and `cut_off` is not called (the wait for the shell failed; an append failed). Third point: the same text and the head of `lib.rs` say that a pipe which is closed at the bound or after a read that failed is found closed by a process at its next write. The first point was for the acceptance test author.
- **F17.** Case 58 never left with the code 9. Its times are below.
- **F16.** No run of `wrapper_logs` took the second round of case 134: three runs with `--show-output` hold no line `case 134 takes its second round`.
- **M6, from the acceptance test author** (seeded fault 20). I checked the expected text against M6 before using it: after `finish`, “the next `push` begins a new stream: an occurrence never spans either of them”, and M2 gives `***` for each of the two streams. The unit test `finish_ends_the_run_and_the_next_stream_gets_its_own_replacement` has the proposed case (the mask of `ab`; `ab`, `finish`, `ab`, `finish` gives `******`), the same after a run whose replacement was already written (`aa` over `aaa`), and the same after `cut_off`.

### Unit cases of `test-cases.md` and their tests

80, 81, 82: `tests/document.rs`. 83 to 88, 89, 90, 91, 92, 95, 135, 136: `tests/capture.rs`. 93: `tests/mask.rs`. 94: `tests/encoder.rs`. 96, 97: `tests/real.rs`. 98: the test of 120 in `tests/real.rs`, unchanged but for its comment. 99: `tests/types.rs`.

Two expected values differ from the text of a case, both on purpose: the list of case 89 (F13), and in case 84 the clock is set to T0 + 1 s before the shell is reported as collected at that time, so that “move the clock by 1 s” reaches the bound of T0 + 2 s.

No test of the capture can hang: the scripted sources have a limit of reads and panic past it with the text of their case, and every wait is `until`, which gives up after 100 000 turns of the runtime.

### Process safety

- The order of XL2 was kept: `cargo test -p pero-wrapper --lib -- --skip real::` (79 passed) and `wrapper_logs_pure` (49 passed) were green before `real::`, `wrapper_logs`, `wrapper_run`, `skeleton` or `scripts/check.sh` ran for the first time. Then cases 51, 54 and 68, then 66, then the whole target (U1).
- No `kill`, `pkill` or `killall` was run, with no signal number either. No test calls `send_signal`. The unit tests of the capture give the stop sequence the recorder over the fixed id 2147483647 and start no process. The two new tests of `real` run commands that end at once and leave nothing behind (XL4).
- No `rm` was run. The product removes one file by the specification, the temporary file of a `LogFile::create` that failed (G3).

### What was run, and the results

Every output is a file under `target/dev1-121/`. Test binaries that could hang were started under `perl -e 'alarm shift; exec @ARGV'`. All on macOS (Darwin 27.3.0); nothing ran on Linux, whose first run is the pull request check (U4).

| Run | Result | Output |
| --- | --- | --- |
| `cargo test -p pero-wrapper --lib -- --skip real::`, the first command of XL2 | 79 passed, 11 filtered out | `unit-noreal-2.log` |
| `cargo test -p pero-acceptance --test wrapper_logs_pure`, four times | 49 passed each time | `pure-1.log` to `pure-4.log` |
| `cargo test -p pero-wrapper` | 90 passed: the 53 of main and 37 new | `unit-all-3.log` |
| `wrapper_logs`, cases 51, 54 and 68 alone, then 66 alone | 3 passed; 1 passed | `logs-first.log`, `logs-066.log` |
| `wrapper_logs` whole, four times, the last three with `--show-output` | 25 passed each time, 2.1 to 2.3 s | `logs-all-1.log` to `logs-all-4.log` |
| Case 58 alone, three times | passed in 2.24 s, 2.22 s and 2.25 s; never the code 9 | `logs-058-1.log` to `logs-058-3.log` |
| `cargo test -p pero-acceptance --test wrapper_run` | 22 passed, the frozen tests of 120 unchanged | `acc-wrapper_run.log` |
| `cargo test -p pero-acceptance --test skeleton` | 43 passed | `acc-skeleton.log` |
| `scripts/check.sh` | green: 1 683 tests passed, 0 failed. Main ffcec34 has 1 572; 37 unit tests and 74 acceptance tests are new | `check-1.log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | nothing found | `clippy-linux.log` |
| `cargo build --workspace --locked` | built | `build-final.log` |
| `grep -rn "unsafe_code\|target_os\|spawn_blocking\|spawn_local\|std::thread\|tokio::spawn" crates/pero-wrapper/src` (case 129) | nothing outside `src/tests/` | |
| `grep -n "send_signal\|SignalTarget\|Signal\b\|Sender"` in `capture.rs`, `mask.rs`, `encoder.rs`, `logfile.rs` (Y3) | nothing | |
| `git diff --exit-code f04cfbee9bd0aed6fc164ef0657481178f0cbc0a HEAD -- tests/acceptance/tests/wrapper_logs_pure tests/acceptance/tests/wrapper_logs` | no difference | |
| `git diff --exit-code ffcec34 -- tests/acceptance/src tests/acceptance/tests/wrapper_run tests/acceptance/Cargo.toml crates/pero Cargo.lock` (case 126) | no difference | |

The ten runs of case 127 belong to the integration tester; this session ran the target four times whole and case 58 three times more.

One failure on the way was mine and not the product’s: the test binary of the crate, started directly and not through `cargo`, fails the test of 120 that asserts `CARGO_PKG_NAME` in its own environment (`unit-all-1.log`). Through `cargo test` it passes. One unit test of my own failed once and was corrected before anything else ran: the encoder test after a `cut_off` expected a line where a generated value holds the line feed back (`unit-noreal-1.log`).

**Looks for processes (XL7)** after every run that started one, and at the end, 25 seconds after the last run: `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-` and `pgrep -fl wrapper_logs-` each found nothing.

**Main has moved.** `origin/main` was ffcec34 when this session fetched and merged it; by the end another session’s fetch shows it at 0e9756e. That commit is not merged here: the publish step updates the branch.

### Not done, and not run

- Nothing on Linux.
- The ten runs of case 127, and a mutation run.
- No measurement of the cost of the mask in the product (U5): the bound of M9 is counted from the tables by a unit test, and the time per byte is argued from the algorithm, not measured.
- `LogFileError::Append` is produced by no test, as check 115 says: the path is `write_all` of `std` on the one handle, with the path and the error of the system in the error.

### For the code reviewer

- The mask (`mask.rs`) and the end of the capture (`capture.rs`, the closure of one pass) are the parts to read with most care.
- `test-cases.md` still has the list of case 89 that F13 corrects, and has no row for the test of F14.
- `capture.rs` and `lib.rs` carry the wording of F18 and F15; the specification itself is unchanged.

### Left behind

Nothing in the source tree. Scratch that git ignores, which `cargo clean` removes with the build output: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/dev1-121/` with the logs named above and the build logs `build1.log`, `build-ws.log`, `unit-build.log`, `pure-build.log`, `logs-build.log`, `clippy-1.log`. The scratch of the earlier sessions under `target/` is as their notes list it. No process is left.

## Publish

Publish, attempt 1. No code and no test was changed.

- The head that is published is the commit that adds this section, on top of d8f13b9, the head that was reviewed and tested. `origin/main` is 0e9756e and is already an ancestor of the branch (merge commit d0bcba8), so no merge was made.
- `scripts/check.sh` on d8f13b9, on macOS: all checks passed, 1 751 tests, none failed, none ignored.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean. `cargo build --workspace --locked`: built.
- Freeze: `git diff --exit-code f04cfbee9bd0aed6fc164ef0657481178f0cbc0a HEAD -- tests/acceptance/tests/wrapper_logs_pure tests/acceptance/tests/wrapper_logs` and `git diff --exit-code 0f7ab0f HEAD -- tests/acceptance/tests/wrapper_run tests/acceptance/src/wrapper.rs` show no difference. Against `origin/main` the branch adds only the 12 files under `tests/acceptance/` (7 in `wrapper_logs_pure/`, 5 in `wrapper_logs/`) and changes none of `Cargo.lock`, `tests/acceptance/Cargo.toml`, `crates/pero-wrapper/Cargo.toml`.
- After the check, `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-` and `pgrep -fl wrapper_logs-` each found nothing.
- Left behind: the logs of this step in `target/publish-121/`, which git ignores and `cargo clean` removes.
