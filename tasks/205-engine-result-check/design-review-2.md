Verdict: approved

# Design review 2 of 205-engine-result-check

Reviewed: design 2 (branch head 489ac80) as the diff from 9c2fee2 and the changed sections in full: `spec.md`, `test-cases.md`, `notes.md` (“Design, iteration 2”) and the section `## 205-engine-result-check` of `docs/open-questions.md`; against `design-review-1.md`, `docs/concept.md`, `CLAUDE.md`, the merged engine, the harness in `tests/acceptance/src/` and the source of `jsonschema` 0.67.0 as the designer vendored it.

The one blocking finding of review 1 is resolved. Nothing that 205 builds changed: no constant, no item of section 5, no statement of 6.1 and 6.2, no expected value of the 66 earlier cases. The new acceptance case 67 was written from its text as a scratch test and passes against the prototype of review 1. The findings of this review are all P3; most of them are carried by the texts for the board.

A statement is cited as the specification cites it. “Review 1” is `design-review-1.md` of this task. MiB is 1 048 576 bytes.

## The findings of review 1

| Finding | Level | State | Where |
| --- | --- | --- | --- |
| F1. The memory of a check process | P2 | Resolved | Below |
| F2. The guard of 300 | P3 | Taken | Section 9, “300”: the two runs, and why the old one shows nothing |
| F3. Four statements for 214 | P3 | Taken | Statements 11, 12 and 13, statement 7 reworded, and 10.5 |
| F4. CK14 has a reading case only | P3 | Taken | Case 67 with TC11; run for this review, below |
| F5. The margin of case 31 | P3 | Taken | TC7 and case 31: six rows on a thread with a stack of 8 MiB |
| F6. Three numbers of 2.1 | P3 | Taken | 140 levels and 23.2 MiB; 458 definitions, 65 441 bytes |
| F7. CC1 and CC4 | P3 | Taken | CC1, CC4, K9 and the entry A11 |
| F8. The search for a `check` | P3 | Taken | TC10, section 13 and command case 60; see G4 |
| F9. The unit test that hangs | P3 | Taken | Section 13, TC9 and case 44: both tests replaced in the commit that adds the check |
| F10. K11 | P3 | Taken | K11, and a row of 2.1 |
| F11. systemd and a process ended for memory | P3 | Left as the note for the row 232, rightly | U14 |

### F1 is resolved

Review 1 asked for three things.

- **The numbers, wherever they stood.** 2.1 has the pattern shape with its rows and says that no ceiling was seen; 2.2 (both rows of the table), 2.3 (the second point and a new third), D11, 6.3 (BD9, the new BD10 and the three paragraphs under the table), statement 5 of section 9, K1, K2, A3 and A12 are corrected, and so are the entries A1, A3, A7 and A12 of `docs/open-questions.md`. A search of the specification for the old figures finds “28 MiB” only where it is true (a schema of 64 KiB that is costly by its structure) and where K1 says that design 1 called it the worst case. Statement 5 no longer gives the stack as a bound on memory.
- **What 214 is bound to.** Statement 10 of section 9, with D19 and BD10: on Linux the child limits its own address space to 512 MiB before it reads its request, through a function of `pero-platform`; on macOS there is none, and the design of 214 says so where a user can read it. The statement gives the true reason for a limit at all (against a mistake, not against an attacker) and leaves the number to 214.
- **The choice before the person.** A14, in section 15 and in `docs/open-questions.md`, with four choices and what each changes; 2.4 says what the answers “no limit” and “a limit on macOS too” cost.

The numbers of design 2 agree with mine of review 1 wherever both measured the same thing: 121.6 MiB and 442.3 MiB of heap, the cap of 1 536 MiB reached after 1.5 s and 2.9 s, and under a limit of 512 MiB the ends after 0.36 s (K1 under `validate`), about 0.6 s (the patterns) and 1.4 s (660 levels). I doubted none and repeated none. New in design 2 and not repeated by me: the rows at 256, 128 and 64 MiB, the address space of 206 MiB of the smallest check, the row with a repeat count of 1 000, and everything about the limit of the library on one pattern.

## Findings of this review

All P3. None asks for a change of the specification before the acceptance tests are written.

- **G1 (P3). Statements 10 and 14 together hold a trap for 214.** Section 9. Statement 14 has the function of the command called in the test process; statement 10 has the child limit the calling process for good. A test that calls a function which sets the limit would put the whole test binary under 512 MiB of address space, on Linux only: such tests pass on the Mac, where the loop runs, and fail or flake on the required check. The design of 214 sets the limit in a part of the command that no in-process test reaches, and tests the limit in a child. The row 214 below says so; the same holds for the tests of the platform function.
- **G2 (P3). “The number is for 214 to confirm with the `pero` binary”, but the binary has the command only with 213.** Statement 10; section 9, “213” (“the first task that can measure the `pero` binary with the schema library in it”). The design of 214 can measure a scratch build. The first checks that the real binary makes under the limit, and the first on x86-64, are the ordinary cases of 213: a limit that breaks an ordinary check shows there and not earlier. The rows 214 and 213 below say so.
- **G3 (P3). Statement 10 fixes the kind of limit, and only one kind was tried.** Statement 10, U11. A limit on the address space counts what the C library reserves for every thread, which is why the smallest check already has 206 MiB and the number cannot be small. Linux has a second limit, on the data size; nobody tried it, I neither. The design of the platform function should be free to take the one that a measurement favours. I read statement 10 as binding 214 to “a limit that the child sets for itself on Linux through `pero-platform`, and none on macOS”, with the address space at 512 MiB as the measured default; the rows below are written that way.
- **G4 (P3). Command case 60 runs “on the tree of the task branch after it was updated with main”.** Case 60, TC10; `CLAUDE.md`, “Push once per task”. The integration tester runs before the session that publishes updates the branch. If main gains an engine target between the two, which 203 makes likely, nobody has run the search over it. The net exists: `scripts/check.sh` of the publishing session runs the frozen targets, and a test that drives a workflow with a `check` through an engine without a checker fails there, on the watchdog at the worst. The main session should have the search of case 60 repeated whenever main gained an engine target after the integration run.
- **G5 (P3). “Which is not understood” (2.1, 2.4, U12, the entry A14) can be understood by reading.** In `src/keywords/pattern.rs` of `jsonschema` 0.67.0 a pattern that the sequence analysis of the library accepts is given a matcher whose regular expression is built at its first match when no limit is set, and at the build of the schema when one is set, so that the limit can refuse it there. So the 5.3 MiB of 2 000 small patterns is the cost of a schema that compiled none of them (the result `"x"` fails at the first member), and 27.7 MiB is the cost of compiling them. Two things follow for whoever takes the limit up: its price is bounded and is a move of work from the first match to the build; and the rows of 2.1 for small patterns measure a build, not what `is_valid` can allocate when a result makes many patterns be tried. Read and not run. It goes into the row 215.
- **G6 (P3). The memory case of 10.5 was timed by nobody in a debug build.** Section 10.5, “A schema that costs memory”. On macOS the child builds the schema of 442 MiB inside an ordinary test run, in the debug build that the tests use; in a release build that took 0.45 s. The design of 213 measures it and may take a cheaper schema of the same shape on macOS. The case also depends on the row 215 (ruling A). The row 213 below says both.
- **G7 (P3). Two notes of design 2 for the main session go stale with ruling B.** Section 12 (“One row more, later”) and the line “For the main session, the split” of `docs/open-questions.md` say that the platform function gets its row when the design of 214 asks. The board decides rows; no change of either file is asked.

## Ruling A: the limit of the library on one pattern

**It is a task of its own after 205, `215-engine-check-pattern-limit`. It is not part of 205, and it is not dropped.**

- **Nothing that is frozen now is in its way.** The acceptance cases of 205 hold three rows with a pattern (`(` in case 32, `^[a-z]+$` in cases 35 and 36), all far below any limit that could be chosen. The task adds rows in a target of its own. The sentence “No other option of the library is set” of CR7 is held by reading and by the search of case 63, which are not frozen; 215 amends it. So pinning 205 today costs no reviewed test change later. That was the one reason that could have forced it into 205.
- **The number is a decision about what users may write, and it is not studied.** One pattern with a repeat count of 500 on `\w` already needs about 61 KiB. A length check written as a pattern is an ordinary thing, so a limit of 65 536 bytes would refuse schemas that work today. The regular expression engine holds one pattern to about 10 MiB by default, so the shape of F1 needs thousands of heavy patterns in one file: a generated or a hostile schema, not the mistake that statement 10 is written against. Putting an unstudied constant into tests that are about to be frozen, in the last design iteration but one, is the worse risk.
- **It does not replace the limit of the process.** It bounds one pattern: a schema can still take the limit times the number of its patterns, by the designer's arithmetic 130 to 270 MiB at 65 536 bytes. It bounds no other shape. macOS stays without a limit for the process either way; the pattern limit would be the only bound there for the one shape found, which is why the row is kept and not dropped.
- **205 stays one readable pull request.** It has 821 lines of specification and 67 cases.
- **One cost of taking it later, to be carried by the rows:** the memory case of 213 is built from patterns that a limit would refuse at the build. Whichever of 213 and 215 is designed second reads the other.

The unexplained cost is explained in G5. The designer's measurements of the limit ran on the Mac only, and I did not repeat them.

## Ruling B: statement 10, and the rows

**Statement 10 may bind 214 to the default as written.** It is how the loop treats every undefined point: the simplest decision is taken, recorded as an assumption and put before the person, and nobody waits. A1 to A6 bind in the same way. An answer of “no limit” removes statement 10 and changes nothing that 205 builds (2.4). Two readings go with it: the kind of limit is the measured default and may change on a measurement (G3), and the limit is never set in a test process (G1).

**The row for the platform function is opened now, not when the design of 214 asks.** With statement 10 binding, the design of 214 has no choice left that could make the row unneeded; only the answer of the person can. Opened now, the function can be built while 205 is developed, and 214 does not wait for one more whole task between its design and its development. If the person answers A14 with “no limit”, a small function is closed unbuilt or removed.

**“The nine statements”** become fourteen in the row 214. **“The search of 201 case 46”** in the row 203 becomes a search for the key `check:` that is read and not counted: the designer is right that case 46 of 201 searches two targets and five more keys. I repeated the search over the six frozen engine targets: one line, `tests/acceptance/tests/engine_core/support.rs`, line 111, the text of a panic, and no key of a workflow.

## The cases

- **Case 67 (new, acceptance).** Writable from the specification: TC11 gives the runtime, TC4 the count of dropped checks with the events at that moment, and the case its steps. No real time: inside `block_on` it awaits through `within`, whose timer needs the time driver that `enable_all()` turns on (`tests/acceptance/src/within.rs`); after the drop it awaits nothing. It cannot only hang: a wrong engine gives a count of 0 or a changed list of events. `ManualClock::pending_sleeps` falls to 0 because a dropped sleep removes itself (`crates/pero-contracts/src/clock.rs`). **Run for this review:** written from its text as a scratch unit test against the prototype of review 1 (the check in the end sequence of the merged engine), with the bench of the unit tests in place of the fixture of the acceptance target. It passes: one drop, no pending sleep, the list of events unchanged, and the engine, the handle of the run and the bench are dropped after the runtime without a panic.
- **Case 31 (reworded).** The six deep rows on a thread with a stack of 8 MiB, started with `std::thread::Builder::stack_size` and joined. Writable; `clippy.toml` disallows nothing that it needs. It awaits nothing and cannot hang. The expected values are those of design 1.
- **Case 60 (reworded, command).** It lists the engine targets of the tree, runs them, compares the whole of `tests/acceptance/` outside `tests/engine_check/` with main, and reads the lines of the search. Exact enough to run. See G4 for who runs it last.
- **The other cases.** The diff of `test-cases.md` touches the header, the table of kinds, case 67, the paragraph under the table of case 31, the cases 44 and 57, case 60 and the closing table. No expected value of the 66 earlier cases changed. Case 44 now says that its tests compare at the write and do not await the end of the run, which is what keeps them from hanging.

## For the board

Each text is one line. The id of the platform row is the main session's to give.

**Stand as they are:** the new scope of the row 205; the additions to the rows 300, 204 and 211; the note for the row 232.

**The row 214, whole, in the place of the text of review 1:**

“214-engine-check-process. Run engine, crate `pero-engine`. Split from 205 by its design and confirmed by 205 design review 1; the memory sentence and the count of the statements are those of 205 design review 2. The process that makes a result check for the daemon: a `ResultChecker` that starts the own executable of the daemon for one check, and the `clap` arguments type and the function of the hidden command, both ends in one crate with what passes between them private to it, as `pero-wrapper` owns the wrapper. Bound by the fourteen statements of section 9 of the 205 specification. Statements 1 to 9: the request as one line on standard input and nothing of it in the arguments; an empty environment; standard error discarded; one answer line of which the daemon reads a bounded number of bytes; the check on a thread of its own with a stack of 1 MiB, which bounds the recursion of a check and not its memory; the child ends when its input closes; it is killed when the check is dropped and reaped a moment later; every end without an answer is an error of the checker, so the attempt is `check_failed` and never `lost`; `check_result` has no other caller. Statement 10, the memory of the child, which neither the size bounds nor the stack bound (a schema of 60 901 bytes with 2 000 patterns takes 442 MiB in under a second and more than 1.5 GiB within three, on macOS and on Linux): it binds 214 to the default of A14 of 205, which is before the person. On Linux the child limits its own memory before it reads its request, through the function of the platform row that 205 design review 2 opened, by default its address space at 512 MiB (measured in a scratch program: every ordinary check at the size bounds passes at 512 and at 256 MiB, 128 MiB breaks ordinary checks, and the smallest check already has 206 MiB of address space); on macOS there is no limit, because `setrlimit` refuses one, and its design says so where a user can read it. Its design confirms the number, and with the design of the platform row the kind of limit, by measuring the `pero` binary in a scratch build, because the binary has the command only with 213. The limit is set in a part of the command that no test calls in its own process: a test of 214 never limits the test binary, and the limit is tested in a child. If the person answers A14 with no limit, statement 10 and the dependency on the platform row fall away and nothing else changes. Statements 11 to 14: it states and tests that the child inherits no descriptor but its three standard streams and that no other process that the daemon starts, a wrapper among them, holds the write end of the input of the child; a write to a child that has already ended is an error of the checker and never a signal that ends the daemon; the request names its format, so that a child of an executable that was replaced under a running daemon answers an error that says so; its own tests need no `pero` binary: the checker is given the path of a stand-in program that answers, floods, stays silent, ends without an answer or outlives the limit, and the judging part of the command is called in the test process. It amends 200 Y1 and the `tokio` features of section 10 of 200 and says so. It reads the row 215 if that is designed first. Depends on 205 and on the platform row of 205 design review 2. 213 depends on it.”

**The row 213, whole, in the place of the text of review 1:**

“213-engine-wire-check. Assembly, crate `pero`, with one helper file of the acceptance harness. Split from 205 by its design and confirmed by 205 design review 1. The hidden command of the result check in `crates/pero/src/main.rs`, with its line in `reads_config`; a helper of the harness in a file of its own that gives a test the checker of 214 for the `pero` binary of its sandbox; and the acceptance target with a real wrapper and a real check process, with the cases of section 10.5 of the 205 specification: the ring that overflows the stack of the child (`check_failed`, the engine and the test process live, the next attempt and the next run are driven); the check that never answers and ends at the time limit on the clock of the test, with no real time measured; the child whose parent is gone; the schema that costs memory; and the two ordinary cases, a check that fails and then passes on the next attempt, and a command that writes no result file. From 205 design review 1: the case of the child whose parent is gone runs while a wrapper that the same parent started is still alive; a case that looks for a check process after a drop polls until none is left, under the watchdog, because the child is killed at the drop and reaped a moment later. From 205 design review 2: the case with the schema that costs memory (2 000 patterns with a repeat count of 2 000, 60 901 bytes, 442 MiB where nothing limits it) expects what the limit of 214 gives: on Linux `check_failed` with a detail that starts with `DETAIL_CHECK_NOT_MADE`, and the engine, the test process and the next attempt live; on macOS the verdict of the check. Its design measures that case in the debug build that the tests run, which nobody has timed, and may take a cheaper schema of the same shape on macOS. If the row 215 is designed first, that schema is refused at the build on both systems and the case is written for what 215 says; if 215 comes after the freeze of this target, 215 brings the change through a specification review. Its ordinary cases are the first checks that the real `pero` binary makes under the limit of 214, and the first on x86-64: a limit that breaks an ordinary check shows there. It measures the `pero` binary with the schema library for the first time: its size, the time and the resident size of one check process, and the address space of that process before a check, on macOS and on Linux. Depends on 214. 300 depends on it.”

**Added to the row 203, in the place of the addition of review 1:**

“From 205 design review 1 and 2: section 7 of the 205 specification, RS1 to RS5. An open attempt whose result a later daemon finds is ended through the end sequence, so its check is made there, by the checker of that daemon, from the state of the step and the workflow of the run, with a time limit of its own, and the verdict is that of the later moment. No daemon judges in its own process, so no check can end a daemon at a start, and a closed attempt is never checked again. A daemon that adopts runs makes at most one check per run at once; whether an adopted attempt holds a step permit while its end is recorded is said by 203 and 211. No frozen target of 203, 207 or 208 drives a workflow with a `check`: an engine without a checker fails every check. Whichever of these tasks and 205 is published second shows it by a search for the key `check:` over the engine targets of the other, read line by line and not counted; for 205 that is its command case 60, and over the six targets of 200 to 202 the search finds one line, the text of a panic in `tests/acceptance/tests/engine_core/support.rs`, and no key of a workflow. If main gains an engine target after the integration run of 205, the search is repeated before 205 is published.”

**A new row, `215-engine-check-pattern-limit`:**

“215-engine-check-pattern-limit. Run engine, crate `pero-engine`. Proposed by 205 design 2 and made a task of its own by 205 design review 2; low priority, outside the path to 300. `check_result` builds its validator with a limit of the schema library on the compiled size of one pattern (`with_pattern_options` of `jsonschema` with `size_limit`), so that a schema inside the size bound cannot take hundreds of megabytes through its patterns on a system that gives a process no memory limit, which is macOS: one option in CR7 of 205, one constant, a row in the bounds of 6.3, a pattern over the limit makes the schema `NotSchema`, and new acceptance cases in a target of their own. No frozen case of 205 changes: its three rows with a pattern are far below any limit. Its design decides the number, or shows that no number serves and closes the row without a change. It studies: which ordinary patterns a number refuses (a repeat count of 500 on `\w` already needs about 61 KiB, so a length check written as a pattern is at risk); what a schema can still take, which is the limit times the number of its patterns, by arithmetic 130 to 270 MiB at 65 536 bytes; the second limit of the same option, on the cache of a pattern at the match; patterns with lookaround; and both systems, because 205 measured on macOS only (at 65 536 bytes the schema of 442 MiB is refused for 2 MiB and the one of 122 MiB is still built). Read by the reviewer in the source of `jsonschema` 0.67.0 and not run: with any limit set the library builds at the build of the schema the patterns that it otherwise builds at their first match, which is why 2 000 small patterns took 27.7 MiB with a limit and 5.3 MiB without; so the numbers of 205 for small patterns are those of a build that compiled none of them. It changes what the memory case of 213 expects and says so: whichever of 213 and 215 is designed second reads the other. Depends on 205. Nothing depends on it.”

**A new row for the platform function** (the id is given by the main session, in the range of the platform tasks; a name could be `platform-self-memory-limit`):

“Platform module, crate `pero-platform`. Opened on the word of 205 design review 2, for statement 10 of section 9 of the 205 specification (its D19 and BD10; before the person as A14 of 205). One function that limits the memory of the calling process for good. On Linux it sets a limit of the system: 205 measured the one on the address space at 512, 256 and 128 MiB in a scratch program, where it counts what the C library reserves for every thread, so the smallest check already has 206 MiB; the limit on the data size was tried by nobody (U11 of 205), and its design says which of the two the function sets, by measuring. On macOS it sets nothing and answers a value that says so, because `setrlimit` refuses both limits there with `EINVAL`. The number is an argument of the caller. The one caller is the check process of 214: nothing of the daemon, of the wrapper or of a client command calls it. Its design says how the function is tested when a limit once set cannot be raised again: in a child process, never in the test binary. If the person answers A14 of 205 with no limit, the row is closed unbuilt, or its function is removed. Depends on nothing. 214 depends on it.”

## For the person

None has to be answered before 205 is developed; the loop goes on with the defaults. The acceptance tests of 205 are written right after this approval, so a different answer to entry 3, 4, 5 or 6 is cheapest now and costs a reviewed test change later. Entries 1 and 2 are wanted before 214 is developed, and entry 2 before the platform function is built.

1. **Where does the result check run? (A1)** Default: in a process of its own, the same executable, for one check, under a time limit. Another answer changes 214 and 213 and leaves 205 as it is: “in the daemon” makes the daemon as safe as every schema that any workflow author writes; “in the wrapper” is four tasks, one of them on the contracts. Before 214.
2. **Is the memory of a check process limited? (A14, new)** Default: where the system can. On Linux the check process limits itself, by default its address space at 512 MiB, and a check that needs more is a failed check; on macOS the system offers no limit and there is none, so one such schema can take what the machine has for up to ten seconds at every attempt of its step. Measured: an ordinary check takes at most 5 MiB; a schema of 61 KiB with 2 000 heavy patterns takes 442 MiB in half a second and more than 1.5 GiB within three. What an answer changes: “no limit on either system” removes statement 10 of 214 and the platform row, and the memory case of 213 then expects the verdict on both systems; “a limit on macOS too” needs a counting allocator for the whole binary, which is a contracts task with `unsafe` in `pero-platform` and a cost for the daemon that nobody measured. Nothing in 205 changes with any answer. The limit of the schema library on one pattern is the row 215 whatever the answer is; the person may strike it. Before 214, and before the platform row is built.
3. **What does the state say when a check fails? (A2)** Default: which result file does not match which schema file, or why a file cannot be used; no keyword and no place. Naming the keyword needs the call that takes hundreds of MiB for a natural recursive schema, so it rests on the limit of entry 2 and stays off on macOS. It also gives `CheckError::Mismatch` one more member, and that is a type of 205 which its frozen cases build by name: if the keyword is wanted at all, the answer is cheapest before the acceptance tests of 205 are written.
4. **How much does a check read? (A3)** Default: 262 144 bytes of the result and 65 536 bytes of the schema. The bound keeps an ordinary schema cheap and does not bound what a schema can cost. Another answer changes two constants and the frozen cases 3, 28, 30 and 40.
5. **Has the check a time limit? (A4)** Default: ten seconds, a constant. Another constant changes the frozen cases 16 to 21 and 40; a setting is a task of the configuration or of the contracts.
6. **May a schema refer to another document? (A5)** Default: only to parts of its own file, and to a meta-schema that the library carries. Following files under the working directory would change CR7 and the frozen case 33, and the bound of entry 4 would have to hold for the sum.
7. **Is a schema that cannot be used a failed check, and is it retried? (A6)** Default: yes to both. Not retrying a fault of the schema needs a second reason in the contract, or a kind in the verdict that the engine reads; it can be added later without touching what 205 builds.

## What was run

All of it under `target/dr2-205/` of the worktree, which is not tracked; no tracked file but this review changed. On the Mac only, as an ordinary user.

- The diff between 9c2fee2 and 489ac80, into files, and the changed sections read in full.
- Searches: the old figures in the specification; every mention of a pattern in the test cases; `build_local` in the acceptance crate; the search of command case 60 over the six frozen engine targets.
- Read: `tests/acceptance/src/within.rs`, `crates/pero-contracts/src/clock.rs`, `clippy.toml`, and of the designer's vendored `jsonschema` 0.67.0 the files `src/keywords/pattern.rs`, `src/regex.rs` and `src/options.rs`.
- A copy of the scratch tree of review 1 with one more scratch test, case 67 from its text; the unit tests of `pero-engine` of that copy built offline and locked, in a debug build; that one test run by its name under a time limit: passed. The build folder was cleared with `cargo clean`.

## What nobody has verified

- Case 67 in the acceptance harness itself, with `within` and the fixture of `engine_core`: it was run with the bench of the unit tests. The six deep rows of case 31 on a thread with a stack of 8 MiB: review 1 ran them on 2 MiB and less.
- The limit of the library on one pattern: measured by the designer on the Mac only and not repeated; G5 was read and not run.
- The limit of Linux on the data size; any limit under the real `pero` binary; the base of its address space.
- Anything on x86-64, which is what the required check runs. Nothing ran on Linux for this review: the numbers of design 2 that I did not measure in review 1 (the limits of 256, 128 and 64 MiB and the base of 206 MiB) are the designer's.
- What the memory case of 10.5 costs in a debug build.
- The text of the board: the rows were taken as the texts of review 1.

## Ruling on the acceptance tests of step 2a

Ruling: changes requested

Judged: the acceptance tests of step 2a at the branch head 97eebcd, which are the six files of `tests/acceptance/tests/engine_check/` (3 772 lines, 48 tests for the cases 1 to 42 and 67), and the section “Acceptance tests” of `notes.md`. The verdict of this review stands and the first line of this file does not change.

The tests assert nothing that the approved specification does not give, and all 48 pass against the prototype of review 1, which was written from the specification before they existed and was not changed for them. The change asked is two rows. Each is an instance of a statement that is already approved, and each catches one of the three faults that survived the author's seeding. Nothing is removed.

### A. The assertions beyond the words of the cases

Each of the thirteen groups of the author's list is given by a statement, so a correct engine passes. None has to go.

| # | The assertion | Given by | Ruling |
| --- | --- | --- | --- |
| 1 | “The attempt of `x`” read as exactly one attempt (cases 1, 3, 4, 8, 9, 11 to 17, 19, 21, 24) | 201 RT4 and RT8: a step without `retries` has no attempt after its first. In the cases 12 and 13 the step waits for its retry with its first attempt alone, and 201 WT4 adds the next one only at its start | Stands |
| 2 | The number of attempts in the cases 5, 6, 7 and 18 | 201 RT4 (the end of an attempt is one write that holds it) and 201 WT4 (the number of the next attempt is the number of attempts plus 1) | Stands |
| 3 | Exactly one write of `a failed` (cases 2, 21) and of `a waiting_for_retry` (cases 5, 18) | The lists of events of the cases 2 and 5; CK6 and 200 E6 in case 21; 201 RT4 with `attempts: 2` in case 18 | Stands |
| 4 | `end_attempt_with` asserts the number and the `result_file` of the last launch of the step | 201 TH4 (the path is that of the launch whose `attempt` is n) and 201 WT5; by 201 WT6 the last launch of a step is the attempt that runs | Stands |
| 5 | The frozen `Fixture` asserts at its drop that no `StopFn` was called | 200 Y2, which DC6 keeps; in case 67 also 200 Z6. It is an assertion of the frozen file of 200, which the target takes in unchanged (TC3) | Stands |
| 6 | Case 13: `end()` had not finished after the refused write and 32 turns | 200 Z1.2 and Z1.4: the attempt of `a` still runs, so `end()` has no answer yet. The case says “only after the event `a waiting_for_retry`” | Stands |
| 7 | Case 19: the events end exactly with `a success`, `b success`, `run success` | The words of the case; CK6 (one write for each end and nothing between) and CK12 | Stands |
| 8 | Case 25: exactly one launch of `on_failure.0` | 202 CE3 | Stands |
| 9 | Case 31: `path` of `NotJson` is `R` or `W` | 5.2, its last paragraph, and CR3 | Stands |
| 10 | Case 11, second form: the stored state of `a` is `success`, and the test ends `b` | CK4, first row, and 201 RT8; the store holds the last write (200 E6). Ending `b` lets the run end and asserts nothing | Stands |
| 11 | Waits that a case does not spell out | Each is for an event that its own case lists (cases 1, 12, 13, 15, 20, 21), for the second `a running` of a launch, which the list of case 1 shows for every launch (case 22), or for the pending sleep and the call that CK3 gives (`held`). Each is under `within`: a wrong engine ends at the watchdog, and a right one is not held | Stands |
| 12 | A held check counts as dropped when its future is dropped before it returned its answer | TC4. By CK3 and the last sentence of CK4 a right engine polls the check first and takes an answer that is there, so it never drops a check that was answered | Stands |
| 13 | Checks of what a test built itself | They say nothing of the product | Stands |

**What I read.** The six files in full: `main.rs` (43 lines), `kit.rs` (724), `judging.rs` (812), `scripted.rs` (699), `function.rs` (1 309) and `small.rs` (185), each test against the text of its case, the two fixture paragraphs of `test-cases.md` and TC1 to TC11. I found no assertion beyond the words of a case other than the thirteen groups. The places that look like one and are in the words of their case: the comparison of a `detail` with `check_detail` of the error that `check_result` gives the test after the run (case 3); the sleeps counted and the pending sleeps (cases 1, 12, 15, 16, 18, 19, 23, 25); the whole document of `a failed` (case 2); `active_runs()` and the unfinished task of `end()` (case 21); the two failures that are not equal (case 37); the four `Display` texts of case 27 and the `error_line` texts of the cases 29 to 33 and 35; the byte lengths of case 42.

A search of the six files finds no `poll_until`, no `std::time`, no `tokio::time`, no `thread::sleep`, and no name of the harness that starts a process (TC1, TC6, 10.1). The branch adds these six files and changes no other file under `tests/acceptance/` (TC2).

### B. The three surviving faults and the two gaps

**1. `ascii_control_only` (CR2): added to the frozen tests now.** One more row in the table of case 27:

| Text | Error |
| --- | --- |
| `a`, U+0085, `b` | `ControlCharacter` |

It is driven as every row of the case: once as `check.file` with the schema text `schema.json` and once as `check.schema` with the file text `result.json`; the error has the `field` of the call and `text` equal to the text. Given by CR2, which names `char::is_control`: U+0085 is a control character outside ASCII, so `char::is_control` is true for it and `char::is_ascii_control` is false; and by CR1 for the second call. The rule of 220 S1 that CR2 refers to is the same one in the merged code: `crates/pero-preflight/src/environment.rs` asks `char::is_control`. `spec.md` needs no change. This ruling is the specification review of the row, and the designer need not write it into `test-cases.md` first.

**2. `formats_asserted` (CR7, K11): not added to the frozen tests; a unit test of the developer.**

- The specification gives no expected value for a row with `format`. K11 says that what the keyword asserts is what the library does by default for the draft, and U6 lists it as not verified. A frozen row would take its expected value from a probe of one version of the library, which is the kind of assertion that A would have to strike.
- The behaviour differs by draft. My probe through `check_result` of the prototype, with `jsonschema` 0.67.0 and no feature, on the Mac, agrees with the author's and adds two drafts:

  | `$schema` of `{"format":"ipv4"}` | Result `"x"` | Result `"127.0.0.1"` |
  | --- | --- | --- |
  | none | `Ok(())` | `Ok(())` |
  | draft 2020-12 | `Ok(())` | `Ok(())` |
  | draft 2019-09 | `Ok(())` | `Ok(())` |
  | draft 7 | Mismatch | `Ok(())` |
  | draft 4 | Mismatch | `Ok(())` |

  A row under draft 7 would freeze a default of the library that Pero does not decide. A row without `$schema` would freeze the opposite default, and would contradict K11 on the day the library changed it.
- What Pero itself states is “No other option of the library is set”. That is a statement about the code. Reading case 53 holds it (a validator is built only through `jsonschema::options().with_retriever(…).build(…)`), and the row `215-engine-check-pattern-limit` amends that sentence anyway.
- The entries 3 to 6 for the person are already pinned on their defaults by frozen rows, and each costs a reviewed test change when the answer differs. `format` is a known limit without an entry. One more pin, on a point where the specification only defers to the library, is not worth a frozen row.

The developer writes it as a unit test of `pero-engine`, beside the cases 43 to 51: `check_result` with the schema `{"format":"ipv4"}` and the result `"x"` answers `Ok(())`. That catches the fault. The test may hold the row of draft 7 too, with a comment that it pins a default of the library, as reading case 58 asks of a test that pins what no statement gives. The code reviewer looks for the test.

**3. `canonical_paths` (5.2, CR3): added to the frozen tests now.** One more row in case 29, for the result file only:

| At the place of the result file | The schema file | Answer |
| --- | --- | --- |
| a symbolic link to a regular file in the folder `D/elsewhere` that holds `{"rows":0}` | `S` | `Err(CheckError::Mismatch { file: R, schema: W })`, where `R` is `<D>/o/result.json`, the path of the link, and not the path of the file behind it |

The action is the one call of the fixture. Given by the last paragraph of 5.2 (“`path`, `file` and `schema` of an error are the paths that were opened (CR3)”), by CR3 (the path is the folder and the rest), by CR4 (a link is followed, the last part included) and by CR8. The fault is a likely one: `pero-platform` offers `walk_path`, which returns the path with every link resolved. `spec.md` needs no change. This ruling is the specification review of the row, and the designer need not write it into `test-cases.md` first.

**4. Case 16, its *Catches*: the author is right, and no test changes.** In case 16 the attempt ends and the check is called at the same moment, so a limit counted from the end of the attempt passes it. Case 19 catches that fault and its own *Catches* names it. Only the sentence in `test-cases.md` is off, which is the designer's file. It is H2 below.

**5. CK8, no retry that came due during a check: not added to the frozen tests; a unit test of the developer.**

- In the merged engine a retry that came due is an arrival of the run task, like the end of an attempt and a grant of the gate: the sleep of 201 WT1 is one of the pending waits of the run task (`crates/pero-engine/src/run.rs`). An engine that awaits the check inside the end sequence, as CK3 asks and reading case 52 holds, takes up no arrival until the write. The cases 19 and 20 hold that for the two other kinds of arrival, and the fault `side_by_side` fails both.
- What is left is an engine that polls the waits for a retry while a check is under way, but neither the ends nor the grants. The structure does not invite it.
- An acceptance case for it needs a workflow that the design does not have and a wording of the fixture for two pending sleeps at once. That is a change of `test-cases.md` by the designer with a review of its own, for a small risk that is left.

The developer writes it as a unit test, with the bench of the unit tests. Two steps side by side: `a` with `retries: {attempts: 2, delay: 30s}` and no `check`, `b` with a `check`. `a` ends with code 1 at T0 + 5 s, so its `retry_at` is T0 + 35 s. `b` ends with code 0 at T0 + 30 s and its check is held. The clock is moved to T0 + 36 s, which is after `retry_at` and before the limit of the check at T0 + 40 s. Expected: no launch of attempt 2 of `a` while the check is held; after the answer `Passed` the write `b success`, and after it the launch of attempt 2 of `a`. The code reviewer looks for the test.

### C. The approval, and the freeze

**The approval stands.** Nothing in the author's account changes it.

- The three surviving faults and the gap of CK8 are places where the cases hold less than a statement says. In each the statement is there and is exact, so none is a finding against the specification.
- The prototype of review 1 was written from the specification before the tests existed, and the author's stand-in by another session. Both pass the same 48 tests, so an engine written from the specification passes them.
- The author's probe of `format` answers a part of U6 and agrees with K11. For a user it means, as far as the one format `ipv4` shows: a schema without `$schema`, or of the drafts 2019-09 and 2020-12, asserts no `format`; one of the drafts 4 and 7 does. That is worth a line where a user reads about the check. It opens no entry for the person.
- The author's stand-in was built on the merged code of 200 to 202. No expected value of a test comes from it: every one I compared is in the words of a case or is given by a statement of A.
- The slips that the author reports are about the rules of the loop and touch no test.

**The changes asked of the acceptance test author.** Exactly these, and nothing else under `tests/acceptance/`:

1. `tests/acceptance/tests/engine_check/function.rs`, the test `case_27_the_texts_of_the_check`: the row of B1 is added to the rows of the test.
2. The same file, the test `case_29_files_that_cannot_be_opened_and_links`: the row of B3 is added, for the result file only.
3. `tasks/205-engine-result-check/notes.md`, the section “Acceptance tests”: the two rows are named under “Where a test says more than the words of its case” with this ruling as their source; the table of faults and the section “For the specification review” say what became of each point; and what was run again.

No existing line of a test is changed or removed, no test is added, and the number of tests stays 48. The author runs the target again against its stand-in, on the Mac and in the Linux container, and the two faults `ascii_control_only` and `canonical_paths`, which must now fail the tests of the cases 27 and 29.

**The freeze.** The tests are frozen at the commit of that change. I need not see it again when these hold, which the main session can check with git:

- `git diff --numstat 97eebcd HEAD -- tests/acceptance` gives one line, for `tests/acceptance/tests/engine_check/function.rs`, with no removed line;
- the added lines stand inside the two tests named above;
- the author reports the target green on both systems and the two faults caught.

A removed line, a change in another file of the target, or a row that the author's stand-in does not pass comes back to me.

**For the developer.** The two unit tests of B2 and B5.

**For the backlog, both P3, both in the designer's file.**

- **H1 (P3).** `test-cases.md`, the tables of the cases 27 and 29, lack the two rows of this ruling. Whoever next changes the file writes them in; until then this section is their record. CR2; 5.2.
- **H2 (P3).** `test-cases.md`, case 16, *Catches*: the second fault that it names, a limit taken from the end of the attempt, is not caught by case 16. Case 19 catches it. CK3.

### What was run for this ruling

All of it in the scratch copy under `target/dr2-205/` of the worktree, which is not tracked. On the Mac only, as an ordinary user, in a debug build, offline and locked, every run under a time limit. No tracked file but this one changed, and I wrote no test of the repository.

- The six new files were copied unchanged into the scratch copy that holds the prototype of review 1: the check in the end sequence of the merged engine, and `check_result`. They compiled without a change of the prototype. `cargo test -p pero-acceptance --test ops_wire_prune case_67` ran alone first. Then `cargo test -p pero-acceptance --test engine_check`, twice: 48 passed, 0 failed, each time.
- The two rows of B1 and B3, written into the scratch copy of `function.rs`: the target stays green against the prototype. With two faults put into the prototype, both in one run, `char::is_ascii_control` in the rule on control characters and the path of the result resolved before it is named, exactly the tests of the cases 27 and 29 fail, each at its new row, and the 46 other tests pass. So each row catches its fault. It agrees with the author's finding that the tests as they are committed pass under both; what stands after the new row in each of the two tests did not run under the fault here.
- The probe of `format` in the table of B2: ten calls of `check_result` of the prototype.
- Searches of the six files, and the statements of 200, 201 and 202 that the author cites, read where they stand.

Not run: anything on Linux or in a container, so the two new rows ran on the Mac only; anything on x86-64; the author's stand-in and its series of faults; a release build; `scripts/check.sh`, which cannot compile the new target on this branch before the development step.
