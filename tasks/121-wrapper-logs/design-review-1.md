Verdict: changes requested

# 121-wrapper-logs: design review 1

Reviewed at d04f84f: `spec.md`, `test-cases.md`, `notes.md` and the section `## 121-wrapper-logs` (A1 to A16) of `docs/open-questions.md`. Read against `docs/concept.md` (“Logs”, “Secrets”, “Investigation commands”), `CLAUDE.md`, the specifications of 015, 120, 110 and 013 with their design reviews, the code of `crates/pero-wrapper`, the log module of `crates/pero-contracts`, the clocks of `crates/pero-platform` and the frozen harness in `tests/acceptance`.

No P0 and no P1. The substance of the design holds: the mask is exact, nothing secret travels where a step or the process list could see it, the file keeps the writer’s rules of 015, the frozen surface of 120 is untouched, and the split is right. Two P2 findings are open, and both are closed with a few sentences and one unit case: a test command that cannot end by itself under the very fault its case looks for, against a binding safety rule that says it does (F1), and no test of the one-second bound against a pipe that is always readable (F2). The rest is P3.

## Findings

### F1 (P2). BIG does not end by itself when the wrapper does not read, and the safety rules say that it does

Specification section 7 (XL3, XL7) and LIM15; `test-cases.md`, “Safety rules for every test” (third point), the commands table (BIG), case 58 and check 121; 120 X5, X9, section 7.3 “When a launcher test fails” and K-L13; the comment at the head of the frozen `tests/acceptance/src/wrapper.rs` (“every command of a test step ends by itself”); `CLAUDE.md`, “Tests and time” (a watchdog only ends a failing test).

BIG writes about 140 KB to standard error and then as much to standard output, and a pipe holds 64 KiB. With a wrapper that does not read both pipes, which is the fault case 58 exists to find and a likely state during development, the shell of BIG blocks in a write for ever while the wrapper waits for that shell: two processes that nothing ends, because no test may signal (120 X2). With `/dev/null` every command of 120 ended whatever the wrapper did; with a pipe that cannot hold for a command that fills it. Yet 120 X5 (“also when the test fails or the product does nothing”), which section 7 binds “as it stands”, XL3 and the third safety point of `test-cases.md` all say that every command ends within 30 seconds, and section 7 calls a breach a P0: a code reviewer who makes check 121 would have to raise it against a frozen test that was written exactly from this text. The four patterns of XL7 do not find the blocked shell either. LONG is in the same position whenever a pipe holds less than its 20 001 bytes, as a pipe of macOS can before it grows.

To resolve: state the exception, since no command can leave a blocked write without a signal and a BIG below the size of a pipe would no longer test O3. In XL3, in the safety point and in the commands table, say that a command which writes more than a pipe holds ends by itself only while its wrapper reads; that its blocked shell lives exactly as long as the hung wrapper of K-L13 and dies of SIGPIPE when a person ends that wrapper; and that XL7 records it with its id as well (a look such as `pgrep -P <id of the wrapper>`). The order that U1 gives the developer should put case 58 behind green unit cases 83 to 89.

### F2 (P2). The bound of H3 is never tested against a pipe that is always readable

Specification D6, H3, H6, H7, O7 and LIM1; test cases 84, 85, 89, 111 and 113; 120, section 10.1; `CLAUDE.md`, “Design rules” (a step can be stopped: termination signal, wait, kill).

D6 promises that the wrapper “never waits for a pipe without a bound”, and H6 makes that bound the only way out once the shell is collected: a stop request changes nothing then. Cases 84 and 85 test the bound with idle pipes only, and case 89 puts an always-ready source only against the deadline before the collection. A capture that prefers a ready read to the sleep after the collection passes every listed case and never ends when a process left behind writes without a pause (`yes &`): no step result, a wrapper that no stop request ends, and, in the interim of 123, a disk that fills.

To resolve: one unit case next to 89, with the shell reported as collected, a source that is always ready, and the clock moved by `LOG_DRAIN`: the capture ends and the sink gets nothing more. Add to check 111 or 113 that the bound is looked at on every turn, also when a read is ready.

### F3 (P3, for the person). A failed append is recorded nowhere a client can see

Specification J3, D15, A11, A13, LIM13; concept “Logs” (the dropped middle carries “a note of how much was skipped”) and “Investigation commands”.

A run can end `succeeded` with a log that stops in the middle, and only one `warn` line on the standard error that the wrapper inherited from the daemon says so. A client of the API, which is how an agent investigates, cannot tell that log from a complete one. It does not contradict the concept, which is silent, and it cannot be closed in this crate: 015 has no entry for it, nothing may be appended behind a torn write, and `StepResult` of 012 has no member. It also needs an append to fail and the result write in the same folder to succeed, so it is rare. Recommended: a small contracts task for an optional member of `StepResult` that the wrapper sets when it gave up the log. J1 (`not_started` when the log cannot be created) is right as it is.

### F4 (P3, for the person). At the forced end of H3 the bytes that the mask held back are written

Specification H3, M6, A15, LIM3, unit case 85; 015 F6.8 and its design review 2, finding 3; `CLAUDE.md`, “Secret values never appear in … logs”.

At a real end of a pipe the command wrote only a part of a value. At the forced end another process may have written the value whole, and the wrapper, which knows that the stream did not end, cuts it and puts up to `longest() − 1` leading bytes of it into the file. The review of 015 already said that the held bytes are let go there, so the design contradicts nothing, and the case needs a process left behind that writes a value across two reads exactly at the bound. Dropping the held bytes at the forced end only would cost nothing, because they belong to output that is being cut off anyway (LIM11), and would leave no part of a value. It changes unit case 85 and no frozen case.

### F5 (P3, for the person). A line without its end is bounded in size and not in time

Specification D4, V5, A4, LIM2, LIM7; concept “Following a log” (“returns the lines after a given position”).

A4 agrees with the concept, which speaks of lines, and the held line is bounded at 16 384 bytes (V5), so no bound on size is missing. A prompt or a progress line shows only when it ends, is lost when the wrapper dies, and carries the time of its end, which hides when a command that hangs printed its last words. A flush after a pause on the clock can be added later without touching a frozen case of this task (the test clock stands, and the pure cases call no such method). Worth a sentence in the note for the documentation: most programs buffer their output in blocks when it goes to a pipe, which delays following far more than the wrapper does.

### F6 (P3). The generated cases of the encoder rarely cut where it matters, and are large

`test-cases.md`, cases 33, 34 and 11; specification V1, V2, V8, I5.

Case 33 divides “in pieces of 1 to 9 000 random bytes”: a short stream stays undivided, and in a long one nearly every cut falls inside a run of `x`. State the distribution, for example half of the rounds in pieces of 1 to 7 bytes as case 10 does, and add one fixed case of a value with characters of several bytes that is cut inside a character and goes through `LogEncoder` (case 11 cuts between characters and uses `MaskStream` alone). The design handles it: my probe found the value masked at every pair of cuts. And 3 000 rounds of streams of up to 491 KB are about 100 MB through a debug build in case 33 and twice that in case 34; fewer long rounds test the same.

### F7 (P3). No test looks at what a step inherits

Specification O2, Y7, I1; `CLAUDE.md`, “It inherits nothing else from the daemon”; check 116 is the only cover.

Reading says the step gets descriptors 0, 1 and 2 and nothing else, since `std`, Tokio and mio open everything close-on-exec. One acceptance case would hold that against a later change: a command that tries the descriptors 3 to 9 and prints each one that is open, for example `for fd in 3 4 5 6 7 8 9; do ( : >&$fd ) 2>/dev/null && echo open-$fd; done`, with a final log of the header alone. Under `/bin/sh` and `/bin/dash` of macOS, with descriptors 3 and 5 opened on purpose, it printed exactly `open-3` and `open-5`.

### F8 (P3). Unit cases 87 and 89 hang where they should fail

`test-cases.md`, cases 87 and 89, and the case that F2 asks for; 120 X7 and XL2, which allow exactly these tests on unfinished code; `CLAUDE.md`, “Tests and time”.

With a capture that stops reading, the writers of case 87 wait for ever, and with a capture that starves the sequence, case 89 spins on `tokio::io::repeat` for ever. An in-process test has no watchdog, so the result is a test binary that a person has to end. Say for each how it fails without hanging: a source with an end, or a bounded number of turns, and the assertion that the signal or the end of the capture came before the source ran dry.

### F9 (P3). Small points in section 7 and in the cases

- XL2 allows a second command on a tree with unfinished code, and it is an acceptance target, which 120 X7 excludes by name, while section 7 says that X1 to X11 bind “as it stands”. The extension is safe, because the target never calls `pero_exe`; say that XL2 widens X7 and why.
- Case 68, “the wrapper has ended while the process that the command left behind still runs”: a test cannot assert this without looking at processes. Mark it as an explanation.
- Cases 63 to 65 assert the whole log, and U6 says their commands were never run. By my reading, bash reports no job that was ended by a signal it traps, and `wait` of dash prints nothing, so standard error stays empty; asserting the `out` lines alone in case 64 would make the frozen case safe against a shell that says more.
- O7 says the capture “never delays” the stop sequence. A write in place (D5) delays it for as long as the disk blocks; LIM8 should say so.
- `LogFileError::Append` is produced by no test of any kind: the failing sink of case 87 is not a `LogFile`. Acceptable, since a failing append is hard to provoke on both systems; say that check 115 is its only cover.

### F10 (P3). Notes for other tasks that are missing in section 10

- 112: a log is also missing while an attempt is starting, between the step state and G6, and after a wrapper that SIGTERM ended before it listened (G6, 120 R3). A reader treats the missing log of a running attempt as empty.
- 200: give `mask` only values that the step itself receives. The mask is an oracle for whoever can read the log, and it lives in the memory of the parent of the step. And on a test clock that stands, the bound of H3 never passes: a daemon test whose step leaves a process on its output gets its result only when that process ends.
- 132: a secret that ends with a line feed, as one read from a file does, is masked only where the line feed follows, so the value without it must be given too; and a secret that is not UTF-8 cannot be a value at all.
- For the person, with A5 of 120 and A5 here: if the group is to be killed after every step, cases 67 and 68, and case 16 of 120, change.

### F11 (P3). The memory bound of the mask is loose

Specification M9, U5; `CLAUDE.md`, lightness budget.

128 bytes for each byte of a value is half a megabyte for one key of 4 KB, in every wrapper that runs. The budget is tested for the daemon only, but there is one wrapper per running step, and a flat table of edges needs about 20 bytes by my estimate, which I did not measure. Consider a tighter bound, or say why this one is enough.

### F12 (P3). Say who may use the four public types

Specification D17, 4.3 to 4.5; `CLAUDE.md`, “One binary and the wrapper” (what passes between the two ends is private to the crate).

Making `Mask`, `MaskStream`, `LogEncoder` and `LogFile` public is worth its cost: it lets the mask, the heart of a security rule, be tested by someone who has not read it. The crate documentation should say that the daemon of the first version calls none of them, so that 200 does not write a log beside the one writer.

## The eleven points

1. **Secrets on disk: sound** (F4, F6, F11). No complete value can reach the file in any split of the reads: the streamed mask equals the definition of M2 at every cut, and `held()` equals M5 (probe below). Text before mask is right and cannot make the mask miss: a value is a string, valid UTF-8 survives the conversion unchanged, and a first byte of a character never completes an earlier one; a character cut across two reads stays one character (V1, cases 20 and 21); a value next to an invalid byte is masked. A value that could not be UTF-8 cannot exist as a `String` (note for 132 in F10). The limits are stated: two streams (LIM4, case 17b), other encodings and escapes (LIM4 and the note for 132), a part of a value at the end of a stream (LIM3). When a write fails nothing more is written (J3), and when the wrapper dies the held bytes are lost with it (LIM7); neither shows a value. The held tail is bounded by the longest value. **A9 is the right default**: the rule has no exception, and a wrapper can neither refuse a value nor leave one alone without breaking it silently. `***` shows no length; it shows the place, which no mask can avoid, and a value of one or two bytes is given away by what is missing from the log, which is one more reason for 220 to warn or refuse. That, and not the wrapper’s rule, is for the person. Kind A cases exist for every cut of a value (3, 4, 10, 28), for overlap and nesting (2, 6, 8, 11), the border of two entries (27), a line feed (29, 31) and the end (7, 30).
2. **How the values arrive: sound** (F7, F10). In no argument, not in the environment of the wrapper, in no file; only in the document on standard input, which is at its end and is not inherited. The step gets `/dev/null` and the writing ends of the two pipes, and its environment as the daemon built it.
3. **The end of the capture: P2 open (F2), otherwise sound.** No kind A case freezes what 122 changes; I checked the table of “What 122 changes” case by case. Cases 67 and 68 freeze only D5 of 120, as its case 16 already does. Case 68 moves the clock at every look, which has no race and needs no harness change (`sb.clock().advance` inside the probe of `wait_for`). What is lost at the bound is stated (LIM6, LIM11), and SIGPIPE for a process that writes to a closed pipe is acceptable with the documentation note. No deadlock with a full pipe: the wrapper only reads, reads through the whole stop sequence (O3), and a pipe read in Tokio gives way after its cooperative budget, so the signals and the clock get their turn.
4. **Order and time: sound** (F5). O5 and LIM10 say that the order between the streams is the order of the reads, and section 8.2 with cases 53, 54 and 63 to 65 accounts for a test clock that stands.
5. **The file while it grows: sound** (F10). G1 to G10 keep 015 F7 and are stricter: a file without its header cannot be seen. A torn last entry has no line feed, so the reader of 015 leaves it out (015 F4), and J3 never appends behind one. The header is there before `started_at` for every attempt (cases 52, 70, 91). One writer; a stale file is replaced, never shared (G2).
6. **Failures: acceptable** (F3, P3, with a contracts task recommended and the person’s word).
7. **The split: endorsed**, see below.
8. **The frozen surface of 120: confirmed.** The signatures the frozen files use are unchanged, their steps and those of the engine stub name no log, `tests/acceptance/Cargo.toml` lists no test targets and has every dependency, and the harness already exports what the new targets need. The path of the log and the values go through the builder in each test, so no harness code is needed. No frozen test prints a `StepStart`, so D18 breaks nothing.
9. **U1 to U6: implementation risks, none carries a design decision.** U1 and U2 agree with my reading of Tokio 1.55 and of `std`; U3 with `FileClock`, which reads the file every 10 ms while a sleep is pending; U4 and U5 are for the first runs; for U6 see F9.
10. **Safety: P2 open (F1), otherwise complete.** XL1 to XL10 add to X1 to X11 and bind all four roles. No case needs a signal from a test; cases 63 to 66 and 69 ask the product to stop a step the test holds; the processes that SOON and HOLDER leave end by themselves after 1 and 20 seconds.
11. **The test cases: writable from the specification alone** (F6, F8, F9, F12). No real time beyond events of a real process, no network, temporary folders, made-up values, both systems (8.4).

## The split

Keep it as proposed; no further split, and do not undo it. The cap is separable: `LogFile::append` takes whole entries, the header of 015 needs `gap=` only from the first drop, which comes through a new file and a rename, and no frozen case writes more than 1 MiB. Masking rightly stays with the capture, so main never holds a capture that writes values unmasked. In between nothing is shipped without a cap: the engine stub names no log, 200 is the first to, and 300 is the assembly.

Two conditions for the main session: 123-wrapper-log-cap is on the board before 121 merges, and 300-assembly depends on it. The estimate of 1 100 lines of acceptance tests looks low to me, 1 500 to 2 000 is more likely for 69 cases, but 45 of them are short and pure, and it is still one pull request.

## For the person

- A4, with F5: a line without its end is not written until it ends.
- A5: one second after the shell, then the pipe is closed and nothing is signalled; the alternative of 120 A5, to kill the group after every step, would change cases 67 and 68.
- A9: one-character values are masked; whether `pero check` warns or refuses is the open part.
- A11 and A13, with F3: a log that stops silently, and a contracts task for a mark in the step result.
- A14: the split, 50 MiB, a quarter each for head and tail.
- A15, with F4: write or drop the held bytes at the forced end.

## How this was checked

- By reading, as listed at the top. No `cargo` command, no `pero` process, no signal, no probe of a pipe. The one command I ran as a child is the loop of F7, which ends at once.
- A pure probe, `target/dr1-121/check`: the first 420 lines of the designer’s prototype with a `main` of my own, functions over bytes only. `held()` equals M5 in 726 490 looks and M8 holds in 459 096; the sequences of cases 5, 6, 7, 8, 9, 11, 12, 17(c), 20, 24, 25, 27, 29 and 31 come out as `test-cases.md` writes them; a value of several-byte characters cut inside a character is masked at every pair of cuts; a value next to an invalid byte is masked.

## Left behind

- Scratch, ignored by git: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/dr1-121/check.rs`, `check`, `build.out` and `check.out` in the same folder.
- No process: I started none, and `pgrep -fl "pero wrapper"`, `"pero daemon"`, `pero_wrapper-` and `wrapper_logs-` found nothing.
