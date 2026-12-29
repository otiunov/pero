Verdict: approved

# 121-wrapper-logs: design review 2

Reviewed at 0a689b8; the design is ec5bf69 on the merge bc89852 of main 3423232: `spec.md`, `test-cases.md`, `notes.md` (“Design, iteration 2”) and the section `## 121-wrapper-logs` of `docs/open-questions.md`, with the diff from 8eeebdf. Read against `docs/concept.md` (“Logs”, “Environments”, “Secrets”, “Reliability”, “Process tracking”), `CLAUDE.md`, sections 5, 6 and 10 of the 120 specification, 015 (F6.8, F7, W1), the note of the 132 specification for the wrapper, the code and the unit tests of `crates/pero-wrapper`, the clocks of `crates/pero-platform`, the log module of `crates/pero-contracts`, and the frozen harness and the frozen target `wrapper_run` in `tests/acceptance`.

No P0, no P1, no P2. Both P2 findings of review 1 are closed, each checked by a run of my own and not only by reading, and the ten P3 findings are closed in the files. The revision brings seven new P3 findings, F13 to F19. None of them stands in the way of the acceptance tests. **The developer should read F13 and F14 before writing unit case 89**, and the acceptance test author the first point of F18.

## The findings of review 1

| Finding | Closed | How it was checked |
| --- | --- | --- |
| F1 (P2) | Yes | By a run, see “No command can block” below. XL3 states the rule for every command, the table of the commands has what each one writes, back pressure is unit case 136, U1 puts case 58 behind the unit cases, and XL7 and case 125 have `pgrep -P` |
| F2 (P2) | Yes | H3 names the two ways, O4 has the exception, Y2 and checks 111 and 113 forbid the loop that starves. Unit cases 135 and 89 fail the wrong captures, see “The bound against a pipe that is always readable” below. One expected value of case 89 is wrong (F13) |
| F3 (P3) | Yes | D15, LIM13 and A13 say what a client cannot see; 019 and 123 are on the board with the dependencies that section 11 names (read from the board branch) |
| F4 (P3) | Yes | D19, M6, V12, the two `cut_off` calls, cases 130 to 132, unit cases 85 and 88, check 138, A15 as a decision of the main session. See “The two ends” below |
| F5 (P3) | Yes | D4, LIM2, A4 and the note for the documentation. The claim that a later flush touches no frozen case holds: no case moves the clock while a line without its end is held (case 62 moves none) |
| F6 (P3) | Yes | Cases 10, 21, 33 and 34 name their seeds and their pieces; case 133 is the fixed case that was asked for; about 5 MB in place of 100 MB |
| F7 (P3) | Yes | Case 134 with the command FDS, O2, XL11, check 116. See F15 and F16 |
| F8 (P3) | Yes | “No test of the capture can hang”: scripted sources with a limit of reads and bounded waits; cases 87, 88, 89, 135 and 136 are built on them |
| F9 (P3) | Yes | All five points: XL2 says that it widens 120 X7 and why; case 68 marks its explanation; case 64 asserts the `out` lines alone; O7 and LIM8; check 115 |
| F10 (P3) | Yes | Section 10 has the notes for 112, 200, 132 and the person. The note for 132 agrees with the 132 specification on its branch (D12, E10, A12 and its section 10) |
| F11 (P3) | Yes | M9: 64 bytes for each byte of a value and a constant of 4 096; the count of 48 and 24 is sound; check 114 |
| F12 (P3) | Yes | D17, “Who uses what”, Y9, check 137 |

The counts are right: 118 cases, A 74 (49 without a process, 25 with a real wrapper), U 22, C 14, I 8; no number of iteration 1 moved, and no kind A case of iteration 1 changes because of F4 (cases 5, 7 and 30 use `finish` and `end`, which are untouched).

## What the main session asked

**No command can block, and the budget is a watchdog.** I built the prototype (`target/dr2-121/proto.py`): the text of BIG and of LONG, copied from `test-cases.md`, as a child of a process that holds both pipes, under `/bin/sh` and `/bin/dash` of macOS; no process group, no signal.

- Nobody reads and no gate is opened, which is the wrapper that reads nothing: BIG left with the code 9 after 22.8 s under both shells, with 11 290 bytes in the pipe of standard error and none in the other. LONG ended at once with its 20 001 bytes in the pipe.
- A reader that opens gate r only when it has read 200·(r + 1) lines, as the test of case 58 does with the log: code 0 after 1.8 s under both shells, every gate found exactly 200·(r + 1) lines, 90 320 and 91 520 bytes.
- The same reader, which stops answering at round 8: code 9 after 22.6 s.

Every other command writes at most 1 690 bytes to a stream, reads only from `/dev/null`, and waits only in gates that are bounded in rounds and in sleeps of at most 25 s; a process that is left behind writes 5 bytes. So on a machine whose pipes take 65 536 bytes no command of a kind A case can block, whatever the wrapper does; LIM16 is the honest rest and adds no kind of leftover that K-L13 of 120 does not have already. In a passing run the budget is not waited for: the command spends one pause of its own poll at each gate (F17). The test moves no clock in case 58 and asserts no duration, so this is the wait for an event that “Tests and time” allows, as GATE of 120 is.

**The bound against a pipe that is always readable.** I held unit cases 135 and 89 against three wrong captures. One that takes a ready read before anything else runs into the limit of 1 000 reads in both cases, which is a panic with the named text and no hang. One that finds the bound only through its sleep writes the bytes of read 100, so case 135 finds 100 entries and not 99. One that picks among ready events at random does not stop at exactly 100 or 101 reads. The expected values of case 135 are what H3 gives. Those of case 89 are what O7 gives, with one exception (F13). The listeners’ half of O7 has no such case (F14).

**The two ends (F4, A15) and the read that failed.** Applying the rule to a read that failed (O6) is consistent: there too the wrapper stops reading while a writer may still write, and A15 in `docs/open-questions.md` names both. No path writes a byte of an occurrence at a forced end:

- At the bound found by the sleep, and after a read that failed, `cut_off` writes only text in front of the held bytes, and every occurrence that the bytes read so far begin, or hold whole at their end, lies in the held bytes (M5, M6).
- At the bound found by a read, the bytes of that read are not written at all, and the streams are cut off as above (H3, O4).
- On the path of 120 E6 and after a failed append nothing is written (H8, J3).

I checked M6 with a plain reference of my own (`target/dr2-121/maskref.py`, pure functions): at 251 766 cuts of 20 000 random streams the output of a stream that is cut off equals the masking of its bytes by the flags of the whole stream, and it only grows from one cut to the next; the fixed values of cases 5, 6 and 130, and the mask part of case 132 and of unit cases 85 and 88, came out as written. What stays is LIM3 alone, the real end of a stream, where 015 F6.8 lets a beginning of a value go (see “For the person”).

**LIM16** is acceptable as a stated limit. On macOS the number is now measured with blocking writers of real shells too (above). For Linux it is still from `pipe(7)`; with a wrapper that reads, which every wrapper that passes the unit tests is, nothing depends on it.

**LIM17** is F15, and **the repeat of case 134** is F16.

**The frozen files.** Confirmed against main: `tests/acceptance/src/lib.rs` exports `launcher`, `wait_wrapper`, `wait_for`, `Sandbox`, `t0` and `STEP_PATH`; the manifest of the acceptance crate has `pero-wrapper`, `pero-contracts`, `pero-platform`, `tempfile` and Tokio with `macros` and `rt`, and it lists no test target, so the two new folders are found by themselves; the frozen `wrapper_run` cases and the engine stub build their steps with `StepStart::new`, `env`, `timeout` and `grace`, which keep their signatures and, without a log file, the path of 120. The branch differs from main 3423232 in `docs/open-questions.md` and the task folder only.

**Safety.** The design keeps X1 to X11 of 120. It adds no sender and no id: the capture, the mask, the encoder and the file receive no sender and name no signal (Y3, H4, XL1), the stop sequence is not changed, and the tests ask the product to stop only steps that they started and hold (cases 63 to 66 and 69, 120 X3). The widening of X7 by the pure target is safe, because that target never calls `pero_exe`, so nothing of the tree runs in it but the four types. The one new child of a test, `/bin/sh -c FDS` in case 134, ends at once, reads nothing, writes to no pipe and creates no group. `pgrep -P` in XL7 is a look. Closing a pipe makes the system, not the wrapper, signal a writer.

## New findings

### F13 (P3). Unit case 89 expects the wrong list of signals

`test-cases.md`, unit case 89; specification, scope (“This task changes nothing in the stop sequence”) and O7 (“the signals of 120 S10 are sent”); 120 S6, S9 and S10.

The case expects that the recorder holds `Terminate→Group` and nothing else. With a scripted shell that ends at the termination signal the sequence of 120 sees the shell ended and sweeps (S6): the recorder holds `Terminate→Group`, `Kill→Group`, list 1 of S10. The unit tests of 120 assert exactly that for such a shell (`crates/pero-wrapper/src/tests/sequence.rs`, the cases with `EndsOn::Terminate`). `Terminate→Group` alone is list 3, which only a shell that cannot be described gives (S9). To resolve: expect list 1. The 101 reads, `signaled 15` and `timeout` stand.

### F14 (P3). The listeners’ half of O7 rests on a turn of the runtime, and no case holds it

Specification O7, Y2, D5 and U1 (“O7 and H3 do not rest on that”); unit case 89, check 113; the head of `sequence::run` in `crates/pero-wrapper/src/sequence.rs`; `CLAUDE.md`, “Design rules” (a step can be stopped).

O7 says that between two reads the wrapper looks at the notification of an ended child and at a stop request, so that a signal is late by one read at most. A listener of Tokio shows a signal only after the runtime has turned its driver; the merged code says so where it yields before its first look. Between two reads of a pipe that is always readable nothing turns the driver, unless the capture gives the runtime a turn itself (`tokio::task::yield_now`, which waits for nothing) or the budget of Tokio stops the read after 128 of them. So for the two listeners “one read” holds only with such a turn, and without it the delay is the budget that U1 says the design does not rest on. It is bounded either way, and for the clock the statement holds as written, because a sleep reads the clock at every poll. No case can tell: case 89 moves the clock, and it never needs a notification. To resolve: say in O7 which of the two the wrapper does, and add one unit case beside 89 with the scripted listeners of 120: a stop request that is fired inside read 100 of a source that is always ready gives `requested` and 101 reads. A capture that compares the clock after every read but leaves the listeners behind a ready read passes cases 89 and 135 today, and only check 113 finds it.

### F15 (P3). LIM17 is right as a limit, but it is recorded nowhere as a question, and O2 and case 134 turn it into a promise

Specification O2 (last sentence), LIM17, section 13; test case 134; concept, “Environments” (“A step’s environment is built explicitly … A step inherits nothing else from the daemon”); `CLAUDE.md`, “Design rules” (the same sentence) and “Source of truth”; 120 K-L11.

LIM17 does not contradict the rule as the concept states it. The sentence stands in “Environments” and closes the list of what the environment holds, and in the wider sense that 120 and this task give it, nothing that the daemon or the wrapper opened reaches a step (O2, Y7, case 134, check 116). LIM17 is about what neither of them opened: a descriptor that was open and inheritable when the daemon was started. That is the class of K-L11 of 120, a signal that the daemon inherited as ignored, which two reviews of 120 accepted as a limit that needs the platform crate. It is also no change: main has it since 020, in the same two starts, and this crate cannot close it without `unsafe`. So it is no P1 against this design. In the widest reading of the rule it is a difference between merged code and the concept, and a P3: a daemon that `pero install` set up is started with three descriptors, and a step runs as the daemon’s user. Three things are missing:

- The question is not in `docs/open-questions.md`. Record it for the person: does “inherits nothing else” cover descriptors that the daemon was started with, and should a function of the platform crate start a program with the named descriptors alone? Add a note for 232 and 301, that the service starts the daemon with the three standard descriptors only.
- The last sentence of O2 promises a step that such a descriptor “passes through”. Keep that in LIM17 and out of the behaviour statement.
- Case 134 asserts that the two files are equal, which freezes the limit wherever a test process holds such a descriptor. Assert that every line of the step’s file is in the file of the test’s own child: that finds every descriptor of the wrapper, and it holds unchanged if the limit is closed later.

### F16 (P3). The repeat in case 134 is sound; its second round should not be silent

`test-cases.md`, case 134 and case 127; specification XL11, U8; `CLAUDE.md`, “Tests” (a flaky test is recorded).

The repeat cannot hide a fault of the product: the wrapper has one thread (Y1), so a descriptor that it hands on is handed on in every round, and both rounds fail. What it absorbs is a race inside the test process, and that race is real. I measured it (`target/dr2-121/racefd.rs`, `std` of the pinned toolchain on this Mac): while four threads started children with a piped standard input, 1 of 1 500 children of a fifth thread found a descriptor from 3 to 9 open. Without the repeat the case would fail about that rarely for no fault of the product; with it, two such rounds in a row are out of reach. So the repeat is right where it is. One thing to add: a first round that differed leaves no trace, so the ten runs of case 127 cannot count it. Let the test write a line to its standard error when it takes the second round, and let case 127 run this target once with `--show-output`.

### F17 (P3). Case 58 has less budget for each event than any other gate

Specification XL3; `test-cases.md`, the command BIG, case 58, case 127; 120 X5; `CLAUDE.md`, “Tests and time” (a watchdog only ends a failing test).

BIG looks for its file right after the last `echo` of a round, before any test can have seen the round, so every gate costs one pause: a passing run used 16 of the 200 rounds (1.8 s). The other 184 are what the wrapper and the test may take over all sixteen gates together, about 1.3 s for each on average, where GATE of 120 has 23 s for one event and STEPS 11.5 s. That is enough by a wide margin on this Mac and most likely on the runner. If case 127 or the pull request check ever shows the code 9 with a wrapper that works, the remedy is fewer gates and not more budget, which X5 caps: six rounds for each stream are 67 740 bytes and still more than a pipe holds.

### F18 (P3). Small points

- **A look before the log exists.** “Wait until the log has n lines” does not say what a look gives when the file is not there yet, and cases 54, 58 and 68 look right after “Start”, before the wrapper has created the file (G6, G9). Such a look counts as no lines. This follows from G9; the conventions should say it.
- **“Wherever else”.** 4.4 says that the wrapper calls `cut_off` “wherever else it stops reading a stream”. On the path of 120 E6 and after a failed append it calls nothing (H8, J3, unit cases 95 and 87). Name the two places, as check 138 does.
- **A pipe closed after a failed read.** O6 closes the pipe while the command may still run, so the command finds it closed at its next write, as in LIM6. Say so in a limit.

### F19 (P3, for the board, not against this design). On macOS a wrapper of one test can inherit the document pipe of another

`tests/acceptance/src/wrapper.rs` and section 7.3 of the 120 specification; specification U8; `CLAUDE.md`, “Tests” (flaky tests).

The race of F16 does not stop at case 134. A wrapper that one test starts while another test’s launcher is creating its pipe inherits that pipe, and hands it on to its step. The other wrapper then reads its input to the end only when the first step and what it left behind have ended, up to 25 s later. This is from reasoning on the measured race, not observed: it would show as a rare slow test of any launcher target on macOS, inside the watchdog of 60 s, and it exists on main since 120. The product is not touched, because the daemon creates its pipes on the one thread that starts wrappers. Nothing changes in this task; keep it in mind when a launcher test is slow once on the Mac and never on Linux.

## For the person

- **F15:** whether “a step inherits nothing else from the daemon” is to cover descriptors that the daemon itself was started with. If so, it is a platform task, and the wrapper then uses it.
- **A15,** decided by the main session: I find it right, and rightly applied to a read that failed. What it leaves is LIM3: at the real end of a stream the beginning of a value is written, as 015 F6.8 says. That also covers a command that is killed in the middle of a write that held a value: never the whole value, at most all but its last byte. Dropping the held bytes at every end would close it, at the price of the last bytes of an output that ends, without a line feed, in the beginning of a value.
- A4, A5, A9, A11, A13 and A14 stand as review 1 left them.

## How this was checked

- By reading, as listed at the top, and `tasks/board.md` and the 132 specification from their branches through `git show`.
- `target/dr2-121/proto.py`, eight runs, each under an alarm: LONG and BIG under `/bin/sh` and `/bin/dash` as described above. Each child was a plain child of the script, in no group of its own, and ended by itself; nothing was signalled.
- `target/dr2-121/maskref.py`: the reference of M2, M5 and M6 described above, pure functions.
- `target/dr2-121/racefd`, built with `rustc -O` from `racefd.rs`: the measurement of F16. Its children are `/usr/bin/true` and `/bin/sh -c` with the loop of FDS over the descriptors 3 to 9; each ended at once.
- Not run: no `cargo` command, no `scripts/check.sh`, no test target, no `pero` process, no wrapper, no signal. Nothing on Linux. The commands that are stopped (cases 63 to 65) and FDS as a whole were not run by me; the designer’s prototypes were not run again.
- Looks at the end: `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_logs-`, `racefd`, `proto.py` and `big.cmd` found nothing.

## Left behind

Scratch that git ignores; nothing was removed, and nothing is in the source tree.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/dr2-121/`: `proto.py`, `maskref.py`, `maskref.out`, `racefd.rs`, `racefd`, `racefd.out`, `racefd-build.out`; the texts `big.cmd`, `long.cmd`, `fds.cmd`; the outputs `long-sh.out`, `long-dash.out`, `big-noread-sh.out`, `big-noread-dash.out`, `big-gated-sh.out`, `big-gated-dash.out`, `big-stop8-sh.out`, `big-stop8-dash.out`; the working folders of those runs, `long-sh`, `long-dash`, `big-noread-sh`, `big-noread-dash`, `big-gated-sh`, `big-gated-dash`, `big-stop8-sh`, `big-stop8-dash`, with their `go-<r>.txt` files; the diffs `spec.diff`, `tc.diff`, `oq.diff`; and two copies for reading, `board.md` and `132-spec.md`.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/dr2-121-tc.diff`: one more copy of `tc.diff`, written beside the folder by mistake.
- No process.
