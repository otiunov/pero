# 205-engine-result-check: the result check of a step

Design iteration 2, after `design-review-1.md` of this task. Crate `pero-engine`. The task adds to 200, 201 and 202 as main `1b86457` has them.

**What iteration 2 changed.** The review found that the memory of a check process was stated fifty times too low (its F1). So: the numbers of 2.1, 2.2, 2.3, 6.3, K1 and K2 are corrected; section 9 binds 214 to a limit on that memory where the system has one (statement 10, BD10); and the choice is a new entry for the person (A14). Section 9 also gets the four statements that the review missed for 214 and the two runs that 300 owes. No constant, no item of section 5 and no statement of 6.1 and 6.2 changed. One acceptance case was added (67, for CK14), and the cases 31, 44, 57 and 60 were reworded. `notes.md` lists every finding with what was done.

One thing was found late in the iteration and is not built into this design: the schema library can limit the compiled size of one pattern, which bounds the shape of F1 on macOS too. It was measured on the Mac only, is described in 2.1 and 2.4, and is proposed as a task of its own (section 12). The design review may ask for it in this task instead.

The row of the board: “The result check of a step against a file and a JSON Schema, with the reason `check_failed`; it adds to 201 between E2 and E3 of 200, before the retry decision. It starts from `tasks/201-engine-retries-check/for-205.md` … and must resolve F1 (P0: a check with `Validator::validate` inside the daemon takes seconds and hundreds of MiB for small ordinary documents, and a ring of `$ref` overflows the stack of a blocking thread, which ends the daemon) and F2 (P2: the cost of a 256 KiB schema … and nothing bounds how many checks peak together).”

**The design in one paragraph.** The result check never runs in the process of the daemon. The engine knows *when* a check is due, *what* is asked, *how long* it waits and *what is recorded*; it asks a collaborator, the *checker*, for the verdict and waits for it under a time limit of its own clock. The function that judges, `check_result`, is part of this task, and so is everything the engine does with a verdict. The checker of the daemon is a short-lived process of the same executable; it is the next task, `214-engine-check-process`, and the hidden command that it needs in the binary is `213-engine-wire-check` (section 12). An engine without a checker fails every check and never passes one.

A statement of this file is cited as “CK3”; a statement of another task with its number, as “200 E6” or “201 RT4”. `for-205.md` is the file of that name in `tasks/201-engine-retries-check/`; “design 1” is the text in its part 5, and “the review” is `tasks/201-engine-retries-check/design-review-1.md`. “The review of 205” is `design-review-1.md` in the folder of this task.

## 1. Scope

In scope:

- `check_result`: the file that `check.file` names under the output folder of a step is judged against the JSON Schema that `check.schema` names under its working directory; the error type `CheckError`, the two small enums, the bounds on both files (section 5.2, 6.2).
- The seam: the trait `ResultChecker`, its request and its verdict, the default `NoChecker`, and `Engine::with_checker` (5.3, 5.4).
- The end sequence: when a check is due, the time limit, what each answer records, the reason `check_failed` and its `detail` (6.1).
- The bounds and what the step gets at each (6.3); what keeps a secret out of the state, the log and the errors (6.5); what keeps a schema from opening a connection (6.7).
- What replaces NC1 and NC2 of 201, and what 203, 204, 214, 213 and 300 get (6.9, 7, 8, 9).

Out of scope:

- The process that makes a check for the daemon, both of its ends, and its protocol: 214.
- The hidden command in the binary, the harness helper for it, and every test with a real check process: 213.
- Building the engine of the daemon with a checker: 300.
- Cancel: 204. Adoption after a restart: 203. This file says what each finds (7, 8).
- A report of *where* a result does not match (a keyword or a place): not built; section 2.4 says why, and A2 puts it before the person.
- The limit on the memory of a check process: 214 sets it, on Linux, through a function of `pero-platform` (section 9, statement 10). This task builds nothing of it, and A14 puts it before the person.
- Whether `pero check` judges a schema file before a run: not built (220 D17).

## 2. Where the check runs

The decision is the centre of this task and a question for the person (A1). The criteria, in the order the main session gave them: the daemon is never brought down or starved by a schema or a result; the lightness budget; few moving parts; what the user is told.

### 2.1 What was measured

Everything below was run for this design with `jsonschema` 0.67.0 and `serde_json` 1.0.157 as `Cargo.lock` pins them, with no feature of `jsonschema`, in a scratch program outside the tree. Each row ran in a process of its own, under a time limit and a cap on its heap, on a thread with the stack that the row names. “Mac” is macOS on arm64, “Linux” is a container of `ubuntu:26.04` on arm64; release builds unless a row says debug. Heap is the peak of live bytes that a counting allocator saw, and is the same on both systems; “RSS” is the largest resident size of the process. MiB is 1 048 576 bytes. `notes.md` says what the program is and where its output lies.

The rows marked “iteration 2” were run for design iteration 2, with the same program and one shape more, after the review of 205 had found that shape (its F1). They ran on a thread with a stack of 1 MiB, as statement 5 of section 9 gives the check.

**F1 repeated: judging with `validate`, `iter_errors` or `evaluate`.**

| Shape | Sizes | Call | Result |
| --- | --- | --- | --- |
| The tree of the review: a node is one of two kinds; 16 nodes, the innermost is of neither kind | schema 314 bytes, result 327 bytes | `validate` | 152 ms on the Mac, 158 ms on Linux; 238 MiB of heap, 271 MiB RSS |
| The same | | `iter_errors().next()` | The same cost as `validate` |
| The same | | `evaluate` | 767 MiB of heap, 927 MiB RSS |
| The same | | `is_valid` | 8 µs, no heap beyond the build (0.33 MiB) |
| The same tree, 12 nodes | result 243 bytes | `validate` | 10 ms, 13.5 MiB |
| K1 of design 1: 16 nested `anyOf`, each with the same reference twice; the result is `1` | schema 1 051 bytes | `validate` | 55 ms, 74.6 MiB |
| The same, 20 levels | schema 1 307 bytes | `validate` | 1.05 s on the Mac, 1.36 s on Linux; 1 299 MiB of heap; 1 438 MiB RSS on the Mac, 1 572 MiB on Linux |
| The same, 20 levels | | `is_valid` | 8 µs |
| The same, 2 000 levels | schema 136 733 bytes | `is_valid` | 0.6 ms; the build takes 57 ms and 41.0 MiB |
| The ring of the review: 64 definitions, each names the next, the last goes into the items of an array; the result is 127 nested empty arrays and matches | schema 2 648 bytes, result 254 bytes | `validate`, `iter_errors`, `evaluate` | The thread overflows a stack of 2 MiB and the process is aborted (signal 6), on both systems. `validate` answers on a stack of 8 MiB |
| The same | | `is_valid` | Answers on a stack of 128 KiB in a release build. In a debug build it overflows a stack of 2 MiB |
| A chain of 7 000 definitions | schema 228 840 bytes | build, `validate`, `is_valid` | The build takes 86 ms and 12.7 MiB; all three answer on a stack of 256 KiB. The overflow that the review names was not seen with this text |
| 400 levels, each with the next twice under `allOf` and with `unevaluatedProperties: false` | schema 38 530 bytes | build | Overflows a stack of 2 MiB. On 8 MiB: 409 ms, 192 MiB of heap, 233 MiB RSS |

So F1 stands as the review wrote it, on both systems.

**New: `is_valid` and the build are not bounded either.** These shapes are not in the review.

| Shape | Sizes | Result |
| --- | --- | --- |
| **`is_valid` does not end.** n definitions in a ring that stays on one value: each is `{"allOf":[R,R]}` where R is a reference to the next, and the last names the first. The result is `1` | n = 10: 641 bytes. n = 14: 897 bytes. n = 18: 1 153 bytes. n = 30: 1 921 bytes | n = 10: 6.7 ms. n = 14: 1.74 s on the Mac, 1.89 s on Linux. n = 18, 20, 22 and 30: no answer within 20 s, on both. Each definition more costs four times the time. The heap stays at 0.35 MiB. `validate` does not end either |
| The same ring with `{"oneOf":[R,{"not":R}]}` | n = 14, n = 18 | 2.17 s; no answer within 20 s. The form with `anyOf` answers at once |
| **`is_valid` overflows the stack.** The ring of the review with each definition naming the next twice, and 127 nested arrays | 64 definitions: 4 088 bytes | Overflows a stack of 1 MiB and of 2 MiB; answers on 8 MiB in 0.7 ms. 1 000 definitions overflow 8 MiB. Debug: 20, 63 and 200 definitions overflow 2 MiB, and 200 overflow 8 MiB; 3 definitions answer |
| **The build is quadratic in memory.** n levels, each `{"allOf":[R,R],"unevaluatedProperties":false}` | 97 bytes a level | n = 120: 16.5 MiB. n = 135: 20.6 MiB. n = 140: 23.2 MiB of heap, 32.8 MiB RSS on the Mac and 34.3 MiB on Linux; it is the last of those tried that fits a stack of 1 MiB, and n = 145 overflows it on both systems (iteration 2). n = 290: 100 MiB of heap, 123 MiB RSS on the Mac and 113 MiB on Linux; the last that fits 2 MiB. n = 400: 192 MiB. n = 660, 63 750 bytes: 528 MiB of heap, 629 MiB RSS on the Mac and 556 MiB on Linux, 1.7 to 2.4 s, on a stack of 8 MiB |
| **`is_valid` itself allocates quadratically**, without depth: n definitions that each forbid unevaluated members over one shared list of n others | n = 458: 65 441 bytes, the largest under the bound of D11. n = 900: 129 KiB. n = 1 870: 273 119 bytes | n = 458: 28.0 MiB of heap, 45.8 MiB RSS on the Mac and 48.1 MiB on Linux, 27 ms (iteration 2). n = 900: 102 MiB of heap, 255 MiB RSS. n = 1 870: 417 MiB of heap, 1 114 MiB RSS on the Mac and 641 MiB on Linux, 0.44 to 0.62 s |
| Depth and width together: 250 such levels over a leaf with 2 800 members | 59 285 bytes | 74.1 MiB of heap, 93.9 MiB RSS, on a stack of 2 MiB. On a stack of 1 MiB the deepest that fits (140 levels over 3 000 members, 51 215 bytes) takes 24.9 MiB of heap and 35.1 MiB RSS |
| **The build of patterns is bounded neither by the size of the schema nor by the stack** (iteration 2; found by the review of 205, F1). `{"allOf":[…]}` of 2 000 members `{"pattern":"^\\w{k}z<i>$"}`, with i from 0 to 1 999. The result is `"x"`. The build needs no recursion | k = 50: 56 901 bytes. k = 500: 58 901 bytes. k = 1000 to 9999: 60 901 bytes | k = 50: 5.3 MiB of heap. k = 500: 121.6 MiB of heap; 133 MiB RSS and 0.14 s on the Mac, 163 MiB and 0.24 s on Linux. k = 1000: 228.5 MiB of heap; 244 MiB RSS on the Mac, 301 MiB on Linux. k = 2000: 442.3 MiB of heap; 456 MiB RSS and 0.45 s on the Mac, 577 MiB and 0.81 s on Linux. k = 5000: 1 083.8 MiB of heap; 1 154 MiB RSS and 1.1 s on the Mac, 1 400 MiB and 2.3 s on Linux. k = 9999: the cap of 1 536 MiB is reached after 1.5 s on the Mac and after 2.9 s on Linux |
| One such pattern (iteration 2) | k = 9999: 39 bytes. k = 50 000: 40 bytes. k = 200 000: 41 bytes | k = 9999: 3.0 MiB at the peak, 1.3 MiB alive after the build. k = 50 000: 12.8 MiB at the peak, 5.6 MiB alive after the build. k = 200 000: the pattern engine refuses the pattern for its size, and the build fails with an error that is not of the kind `Referencing` |

No ceiling was seen for the patterns. The cost grows with k and with the number of patterns. 2 000 patterns with k = 50 000 are a schema of 62 901 bytes, and at 5.6 MiB each they would keep 11 GiB. At the rate seen, about 1 GiB a second on the Mac and half of that in the Linux container, the ten seconds of BD4 would end such a check somewhere between 5 and 10 GiB. That was not run.

Harmless in every size tried: doubled references under `allOf`, `oneOf` with `not`, `if`/`then`/`else`, doubled `not`, `dependentSchemas` and `$dynamicRef`, at 1 000 to 2 000 levels (`is_valid` 0.2 to 0.7 ms, the build at most 41 MiB); `{"$ref":"#"}` and nine other forms of a schema that names itself; `uniqueItems` over 26 000 objects (0.8 ms); 6 500 `patternProperties` against 3 000 members (112 ms); a schema of 64 KiB of `patternProperties` against a result of 275 KiB (0.19 s, 5.8 MiB); patterns that backtrack (the library's pattern engine stops at its own limit after 24 to 45 ms and answers “no match”); `format` under draft 7.

**F2 repeated: what an ordinary check costs.** Heap at the peak of one check, in MiB; the process was otherwise empty.

| What is large | 16 KiB | 64 KiB | 256 KiB | 1 MiB |
| --- | --- | --- | --- | --- |
| The result: an array of small objects | | | 4.4 | 16.7 |
| The result: an array of empty arrays | | | 4.3 | 16.3 |
| The result: one object with many members | | | 2.8 | 10.0 |
| The result: one string | | | 0.6 | |
| The schema: many plain `properties` | 1.1 | 3.5 | 13.2 | |
| The schema: many definitions, each used once | 1.1 | 3.5 | 13.2 | |
| The schema: a chain of references | 1.3 | 4.5 | 17.3 | |
| The schema: one long `enum` | | 1.5 | 4.2 | |
| The schema: many `patternProperties` with one pattern | | 3.2 | 11.9 | |
| The schema: many different small patterns | 5.4 | 20.9 | 82.8 | |

After the first check of a process 222 KiB of heap stay alive and nothing grows after it, as the review found. The smallest check has a peak of 0.31 MiB. A pattern of the last row has about 40 characters and no large repeat count; what patterns with one cost is in the table above.

**A process for every check.** Measured with the scratch program, not with `pero`: on the Mac a process that makes one small check and ends takes 7.5 ms from its start to its end, of which 7.1 ms is the start and end of an empty process; its resident size is 5.3 MiB (3.1 MiB for the empty one). On Linux: 1.15 ms (0.72 ms empty) and 9.9 MiB (8.6 MiB empty). A debug build on Linux: 3.6 ms and 13 to 15 MiB. The program, which holds the library and little else, is 9.0 MB on disk on the Mac, not stripped.

**A memory limit of the system.** On Linux `setrlimit(RLIMIT_AS)` with 512 MiB holds: the 20 levels of K1 under `validate` end with “memory allocation of 256 bytes failed” after 0.38 s. On macOS `setrlimit` refuses both `RLIMIT_AS` and `RLIMIT_DATA` with `EINVAL`, and the same run takes its 1.4 GiB.

Iteration 2, on Linux, with the limit set by the process itself before it starts the thread of the check, each row in a process of its own:

| Check | No limit | 512 MiB | 256 MiB | 128 MiB |
| --- | --- | --- | --- | --- |
| The smallest check | Passes; 10 to 12 MiB RSS; the address space of the process is 206 MiB | Passes | Passes | Passes, in 30 ms where it took 1 ms |
| A result of 256 KiB (an array of small objects) | Passes | Passes | Passes | Ends: an allocation fails |
| A schema of 64 KiB: plain properties, a chain of references, many small patterns; the wide shape with 458 definitions; the quadratic build at 140 levels | Passes, 3.5 to 28 MiB of heap | Passes | Passes | Ends for all but the plain properties |
| 2 000 patterns with k = 500: 121.6 MiB of heap | Passes; the address space is 334 MiB | Passes | Ends after 0.36 s | Ends |
| 2 000 patterns with k = 2000, 5000 and 9999 | 442 MiB, 1 084 MiB, more than 1 536 MiB | Each ends after 0.6 s: “memory allocation of … bytes failed”, signal 6 | Ends after 0.25 s | |
| K1 at 20 levels under `validate` | 1 299 MiB | Ends after 0.36 s | Ends after 0.19 s | |
| The tree of 16 nodes under `validate`: 238 MiB of heap | Passes | Passes; the address space is 461 MiB | Ends | |
| The quadratic build at 660 levels, on a stack of 8 MiB | 528 MiB | Ends after 1.4 s | Ends after 0.45 s | |

Every end under a limit is the same: an allocation fails, the program aborts, and the process ends with signal 6 and no answer. The address space of the smallest check is 206 MiB because the C library reserves address space for every thread that allocates, and the scratch program has three threads; it is address space and not memory. So a limit on the address space has to stay well above that base: 128 MiB breaks ordinary checks, 256 MiB lets every ordinary check at the bounds pass and ends the 121.6 MiB shape, and 512 MiB leaves a check about 300 MiB.

On macOS, in iteration 2 as in iteration 1: `setrlimit(RLIMIT_AS, 512 MiB)` answers `EINVAL`, and the schema with k = 2000 takes its 442 MiB.

**A limit of the library on one pattern** (iteration 2; run on the Mac only, release, each row in a process of its own). The library can be told how large one compiled pattern may be: `jsonschema::options().with_pattern_options(jsonschema::PatternOptions::fancy_regex().size_limit(n))`, read in the source of 0.67.0 and then run. A pattern over the limit fails the build with an error that is not of the kind `Referencing`, so the schema would be `NotSchema`. Heap at the peak, with the 2 000 patterns of the table above:

| Limit on one pattern | k = 50 | k = 500 | k = 2000 | k = 9999 | One pattern, k = 500 | Many different small patterns, 64 KiB |
| --- | --- | --- | --- | --- | --- | --- |
| None (the default of the library) | 5.3 MiB | 121.6 MiB | 442.3 MiB | more than 1 536 MiB | Built | 20.9 MiB |
| 262 144 bytes | 27.7 MiB | 121.6 MiB | 442.3 MiB | Refused, 2.3 MiB | Built | 20.9 MiB |
| 65 536 bytes | 27.7 MiB | 121.6 MiB | Refused, 2.0 MiB | Refused, 2.0 MiB | Built | 20.9 MiB |
| 16 384 bytes | 27.7 MiB | Refused, 2.0 MiB | Refused, 2.0 MiB | Refused, 2.0 MiB | Refused | 20.9 MiB |

So the limit holds, on a system that has no limit for a process too, and a refusal costs 2 MiB and about 10 ms. It bounds one pattern and not a schema: what a schema can take is the limit times the number of patterns that fit 65 536 bytes, which by arithmetic is 2 000 to about 4 000. And it has a price that was not studied: the limit decides which ordinary patterns are refused (one pattern with a repeat count of 500 on `\w` needs about 61 KiB), and with any limit set the schema of 2 000 small patterns took 27.7 MiB where it took 5.3 MiB. This design does not take it into CR7; 2.4 and A14 say what taking it would change.

**Depth.** `serde_json` reads 127 levels of nested arrays or objects and refuses the 128th with an error of the category `Syntax` at the place where that level opens, for the result and for the schema alike.

**References.** With a retriever that refuses, a `$ref` to an `https:` or `http:` address, to another file (which the library asks for as `json-schema:///other.json`), to `file:///etc/hosts`, to a `urn:`, an unknown `$schema`, and a sibling of an `$id` are build errors of the kind `Referencing`; the retriever was asked and refused, and nothing was opened. A `$dynamicRef` to an address and a `$ref` to a part that the file lacks are `Referencing` without a request. A `$ref` to `https://json-schema.org/draft/2020-12/schema` is answered from the copy that the library carries.

### 2.2 The ways

| | In the daemon, with `validate` (design 1) | In the daemon, with `is_valid` only | In the wrapper of the attempt | In a process of its own (chosen) |
| --- | --- | --- | --- | --- |
| A schema or a result that ends or holds the daemon | Yes: F1 | Yes, measured: a schema of 1 153 bytes holds a thread at full load for good, and a thread cannot be ended; a schema of 4 088 bytes overflows the stack, which aborts the daemon, and the open attempt makes it abort again at every start; a schema of 61 KiB takes 442 MiB in half a second and more than 1.5 GiB within three, inside the daemon | No | No: the daemon runs no code of the schema library, ever |
| Memory of the daemon for a check | 0.3 MiB to more than 1 GiB | 0.3 MiB to more than 1.5 GiB under the bounds of 6.3, and 222 KiB that stay | None | The request, two pipes and a bounded answer: kilobytes |
| A time limit | Not possible on a thread | Not possible on a thread | Needs a second deadline in the wrapper, after the timeout of the command | Yes, on the clock of the engine |
| Moving parts | None more | None more | A member in the result contract; the wrapper gets a second duty, and a check that kills the wrapper loses the attempt (`lost` is never retried and puts the run into needs attention) | One more hidden command of the same executable; one process of milliseconds per checked attempt |
| Outside `pero-engine` | Nothing | Nothing | A contracts task, a task of `pero-wrapper`, and `check_result` in a crate below both | A few lines in `crates/pero` (213), and one function of `pero-platform` for the limit of statement 10 of section 9 |
| After a restart of the daemon | The check runs in the new daemon | The same | The verdict is in the result file | The check is made again, in a new child (7) |

The second column is what the review offered as its first way, with the words “bounded in every shape measured, not proven”. The shapes of 2.1 that are new show that it is not bounded: it is not a way that this design can offer.

### 2.3 The decision

- **The check runs in a process of its own: the same executable, started by the daemon with a hidden command, for one check, under a time limit.** It is the only way in which no document can end, hold or grow the daemon (criterion 1). The daemon at rest pays nothing, and a check costs it kilobytes (criterion 2). There is no service and no second program (criterion 3): the wrapper is built the same way (`CLAUDE.md`, “One binary and the wrapper”).
- **The verdict is taken with `Validator::is_valid` only, also there.** `validate` takes 1.3 GiB in one second for a schema of 1 307 bytes that nobody wrote to hurt, and macOS gives a process no memory limit. `is_valid` judges such a schema in microseconds. It does not bound what a check costs: the validator is built before anything is judged, and the build takes 442 MiB for one schema of 61 KiB and more than 1.5 GiB for another of the same size (2.1, K1).
- **The memory of that process is limited where the system can limit it** (iteration 2; A14, for the person). On Linux the check process limits its own address space to 512 MiB before it reads its request, and a check that needs more ends without an answer, which is a failed check. macOS refuses such a limit, so there a check is bounded by its ten seconds and by nothing else (K1, K2). The limit is built by 214, with one function of `pero-platform` (section 9, statement 10). Whatever a check takes, the daemon holds none of it.
- **So a failed check says which file does not match which schema, and not at which keyword** (criterion 4). The concept asks that “the file exists and matches a schema. If the check fails, the step counts as failed”, and the contract that `Attempt::detail` is “one line that says more about the failure, for example which check failed”. Both are met. A2 puts the keyword before the person.
- **The engine holds the policy and a seam; the mechanism is behind it.** This task builds everything that does not depend on where the check runs, and tests it in the test process with stand-ins. 214 builds the process. A different answer of the person changes 214 and 213 and leaves this task as it is (2.4).

### 2.4 What another answer would change

- **“In the daemon after all.”** A checker that calls `check_result` in place is about thirty lines in the place of 214; 213 falls away; nothing of this task changes. The cases of 213 with the two hostile shapes (10.5) could not pass, and 2.1 says what such a daemon risks.
- **“In the wrapper.”** Four tasks in the place of 214 and 213: a member for the verdict in `pero_contracts::state::StepResult` (contracts); `check_result` moved to a crate below `pero-wrapper` and `pero-engine`; the wrapper makes the check before it writes its result, with a deadline of its own; and CK3 of this file then reads the verdict from the result where it asks the checker. The statements CK1, CK4 to CK13 and everything of 6.2 stay.
- **“With the keyword.”** A change inside the child (214): after `is_valid` has answered no, a second pass with `iter_errors` names the first keyword, and `CheckError::Mismatch` gets a member for it. It rests on the memory limit of the child, which only Linux gives (statement 10 of section 9), and on macOS the second pass would stay off or unbounded.
- **“No memory limit” (A14).** Statement 10 of section 9 falls away, and with it the function of `pero-platform`. K1 then holds on Linux as it holds on macOS. Nothing of this task changes.
- **“A memory limit on macOS too” (A14).** The system offers none, so the program would have to count for itself: an allocator of the whole binary that counts the bytes alive and ends the process above a cap that only the check command sets. The scratch program has such an allocator, and it ended the runs of 2.1 at their cap on both systems. It is a decision for the whole workspace, so a contracts task; it needs `unsafe`, so the allocator lives in `pero-platform`; and every allocation and every release in every mode of the binary, the daemon among them, then updates an atomic counter. What that costs the daemon was not measured. Statement 10 changes; nothing of this task does.
- **“A limit of the library on each pattern” (A14).** Found while this iteration was written, after the decision on the process limit, and measured on the Mac only (2.1). It is a change of this task and not of 214: CR7 would build the validator with `with_pattern_options` and a limit on the compiled size of one pattern, section 5.2 would get one constant for it, a pattern over the limit would make the schema `NotSchema`, and the acceptance cases would get rows for it; no case of today changes. It bounds the shape that the review of 205 found, on macOS as on Linux, to the limit times the number of patterns in 65 536 bytes: about 130 to 270 MiB at a limit of 65 536 bytes, by arithmetic. It is not taken here, for three reasons. The number was not studied: it decides which ordinary patterns a user may no longer write, and that needs the patterns of real schemas. Setting any limit changed what small patterns cost (27.7 MiB where it was 5.3 MiB), which is not understood. And it bounds patterns only: the limit of the process on Linux stays the answer to a shape that nobody has found yet. It is proposed as a task of its own (section 12), which the design review may instead ask of this task.
- **“With the place of a fault in the schema file.”** Cheap: the build error of the library names a JSON pointer into the schema. It is left out because a pointer quotes member names of the schema file, and this design lets nothing that was read from either file into a `detail` (SC1). One member in `CheckError::NotSchema` if the person wants it.

## 3. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | The check is decided by the engine, in the end sequence of an attempt, between 200 E2 and 200 E3, before the retry decision of 201 | Concept, build plan, row “Run engine” (“retries, result check”); 200 section 8, “201”; 201 section 8, “205” |
| D2 | The check is made only for an attempt that would otherwise succeed: a usable result, `exited` with 0, no `stop` | 012 `FailureReason::CheckFailed` (“The command exited with 0 and the result check failed”) |
| D3 | The verdict comes from a collaborator behind a seam, `ResultChecker`; the engine never judges in its own process | 2.3; the review, F1; lightness budget |
| D4 | The checker is a sixth type parameter of `Engine` with a default, set by `with_checker`; `Engine::new` keeps its signature | 200 section 8, rule 1 |
| D5 | The default, `NoChecker`, fails every check with a reason that says so. It never passes one | Concept, “Reliability”: a step with a `check` must not count as succeeded unchecked. A default that passed would make a missing line in 300 silent |
| D6 | The engine waits for the verdict under a time limit of its own clock, `CHECK_TIME_LIMIT` = 10 s, and drops the check at the limit | 2.1 (`is_valid` that does not end); `CLAUDE.md`, “Clock”. Assumption A4 |
| D7 | The check is awaited in place: from the read of the result to the one write the run task does nothing else for the run | 200 E6 (one write); 200 O5 and K7, the same form for a start sequence; the review, F3 |
| D8 | Every outcome that is not “passed” gives `check_failed`: a refused path, a file that is missing, unreadable or too large, a text that is no JSON, a schema that cannot be used, a result that does not match, a check that could not be made, a check that gave no answer in time. One rule, retried as 201 RT2 says | Concept, “Reliability” (“If the check fails, the step counts as failed”); 220, note for 201. Assumption A6 |
| D9 | `check.file` is looked up under the output folder of the step and `check.schema` under the working directory that the attempt resolved to. Both texts are judged by the rules of 220 S1, and the path is built as 220 S3 builds it | 011 A16; 220 D17, S1, S3 |
| D10 | Both files are opened with `pero_platform::open_walked`: links are followed, only a regular file is read, a named pipe does not hold the call | 220, note for 201; 028; the review, point 5 (“D14 is right”). Assumption A9 |
| D11 | The result file is read up to 262 144 bytes and the schema file up to 65 536 bytes. A larger file fails the check | 2.1, F2 repeated and the quadratic shapes; the review, F2. The bound keeps an ordinary schema cheap; it does not bound what a schema can cost (K1). Assumption A3 |
| D12 | Nothing is kept between two checks | 200 Y6; a schema that a deploy replaces takes effect at the next check |
| D13 | A schema is one file. The validator is built with a retriever that gives no document | `CLAUDE.md`, “JSON Schema” (“so that it never opens a network connection”). Assumption A5 |
| D14 | The verdict is taken with `Validator::is_valid` and with nothing else of the library | 2.1, 2.3 |
| D15 | A `detail` holds nothing that was read from either file: fixed texts, the two paths, the texts of the workflow, the line and column of a syntax error | `CLAUDE.md`, design rule on secrets; 012 `Attempt::detail` (“Never a secret value”). Assumption A2 |
| D16 | A cancel does not interrupt a check that is under way; the check is bounded by D6, and its answer stands | 200 C4, C9; section 8. Proposed to 204 where it goes beyond that |
| D17 | The process that makes a check, and the command that it runs, are the tasks 214 and 213 | `CLAUDE.md`, “Work inside the crate your task owns”; the precedent of 233 and 166 for a command in the binary; section 12 |
| D18 | There is no cap of its own on the number of checks at once: a run makes one at a time, and a check runs while its attempt holds its step permit | 200 E6, G3; the limits are 211's. Assumption A7 |
| D19 | The memory of a check process is limited by that process itself where the system offers a limit: on Linux its address space, at 512 MiB; on macOS there is none. 214 builds it (section 9, statement 10) | The review of 205, F1; 2.1, “A memory limit of the system”; the lightness budget. Assumption A14 |

## 4. The parts

```
 the wrapper of attempt n ends
        │
 200 E2 │ RunStore::step_result(run, key, n)                 read once
        ├── no usable result ───────────────────────────────▶ lost   (200 E4; never retried)
        │
        │ a step with `check`, exited 0, no stop            (CK1)
 CK3    ├──▶ Clock::sleep(CHECK_TIME_LIMIT)  ┐ awaited together,
        │    ResultChecker::check(&request)  ┘ the check polled first
        │         Passed ──────────────▶ no reason
        │         Failed(failure) ─────▶ check_failed, failure.detail()
        │         Err(error) ──────────▶ check_failed, "… could not be made: …"
        │         the sleep completes ─▶ check_failed, "… gave no answer within 10s"; the check is dropped
 200 E3 │ the reason of the attempt
 201 RT │ the decision: a retried reason and an attempt left?
 200 E6 │ ONE write: success │ failed │ waiting_for_retry + retry_at      then the permit is dropped
```

```
 pero-engine (this task)                      214                               213
 ┌───────────────────────────────┐   ┌──────────────────────────────┐   ┌──────────────────────┐
 │ the end sequence (CK)         │   │ a ResultChecker that starts  │   │ the hidden command   │
 │ trait ResultChecker ◀─────────┼───│ the executable and reads one │   │ in crates/pero,      │
 │ NoChecker                     │   │ answer line                  │   │ which runs the       │
 │ check_result (CR) ◀───────────┼───│ the command function, which  │◀──│ command function     │
 └───────────────────────────────┘   │ calls check_result           │   └──────────────────────┘
                                     └──────────────────────────────┘
```

## 5. Interface

All items are public items of `pero_engine`, exported at the root of the crate as the others are.

### 5.1 Types of other crates that appear

`pero_contracts::workflow::ResultCheck`; `pero_contracts::Duration`; `pero_platform::WalkError`.

### 5.2 `check_result` and its types

```rust
/// The most bytes that a result check reads of the result file.
pub const MAX_RESULT_BYTES: u64 = 262_144;

/// The most bytes that a result check reads of the schema file.
pub const MAX_SCHEMA_BYTES: u64 = 65_536;

/// The most characters of a line that `check_detail` keeps.
pub const MAX_CHECK_DETAIL_CHARS: usize = 1_024;

/// One of the two files of a result check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckField {
    /// `check.file`: the result.
    File,
    /// `check.schema`: the schema.
    Schema,
}

impl CheckField {
    /// `check.file` or `check.schema`.
    pub fn name(self) -> &'static str;
    /// `result` or `schema`.
    pub fn what(self) -> &'static str;
    /// `MAX_RESULT_BYTES` or `MAX_SCHEMA_BYTES`.
    pub fn limit(self) -> u64;
}

/// Why a text is no JSON document. `Display`: `a syntax error`, `the text ends too early`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonFault {
    Syntax,
    Eof,
}

impl std::fmt::Display for JsonFault { /* … */ }

/// Why a result check failed. No member holds anything that was read from the result file
/// or from the schema file.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("{} is empty", .field.name())]
    EmptyPath { field: CheckField },
    #[error("{} {text:?} holds a control character", .field.name())]
    ControlCharacter { field: CheckField, text: String },
    #[error("{} {text:?} is an absolute path", .field.name())]
    AbsolutePath { field: CheckField, text: String },
    #[error("{} {text:?} holds the path component \"..\"", .field.name())]
    ParentComponent { field: CheckField, text: String },
    #[error("cannot open the {} file", .field.what())]
    Open { field: CheckField, #[source] source: Box<WalkError> },
    #[error("cannot read the {} file {path}", .field.what())]
    Read { field: CheckField, path: String, #[source] source: std::io::Error },
    #[error("the {} file {path} is larger than {limit} bytes", .field.what())]
    TooLarge { field: CheckField, path: String, limit: u64 },
    #[error("the {} file {path} is not JSON: {fault} at line {line}, column {column}", .field.what())]
    NotJson { field: CheckField, path: String, fault: JsonFault, line: usize, column: usize },
    #[error("the schema file {path} is not a JSON Schema")]
    NotSchema { path: String },
    #[error("the schema file {path} refers to a document, a part or a meta-schema that it does not hold")]
    SchemaReference { path: String },
    #[error("the result file {file} does not match the schema file {schema}")]
    Mismatch { file: String, schema: String },
}

/// Judges the result of a step: the file that `check.file` names under `output_dir` against
/// the JSON Schema that `check.schema` names under `workdir`.
///
/// It blocks: it reads two files, parses them, builds a validator and judges. It keeps
/// nothing. It sets no limit on its time or on its stack: for some schemas it does not
/// return, and for some it overflows the stack of its thread, which ends the process. So it
/// is called where both are bounded from outside, and never in the process of the daemon.
pub fn check_result(output_dir: &str, workdir: &str, check: &ResultCheck) -> Result<(), CheckError>;

/// The line of a failed check: `error_line(error)`, cut after its first
/// `MAX_CHECK_DETAIL_CHARS` characters, with `...` added when it was cut.
pub fn check_detail(error: &CheckError) -> String;
```

`path`, `file` and `schema` of an error are the paths that were opened (CR3). `text` is the text of the workflow. An error value is at most 128 bytes (200 D20). `CheckError` has no variant that `check_result` cannot return (the review, F7).

### 5.3 The seam

```rust
/// How long the engine waits for the answer of one result check.
pub const CHECK_TIME_LIMIT: Duration = Duration::from_secs(10);

/// The `detail` of an attempt whose result check gave no answer within `CHECK_TIME_LIMIT`.
pub const DETAIL_CHECK_TIMED_OUT: &str = "the result check gave no answer within 10s";

/// The beginning of the `detail` of an attempt whose result check could not be made; the
/// line of the error follows.
pub const DETAIL_CHECK_NOT_MADE: &str = "the result check could not be made: ";

/// What the engine asks of a checker for one attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CheckRequest {
    /// The output folder of the step, an absolute path.
    pub output_dir: String,
    /// The working directory that the attempt resolved to, an absolute path.
    pub workdir: String,
    /// The `check` of the step, as the workflow of the run has it.
    pub check: ResultCheck,
}

impl CheckRequest {
    pub fn new(output_dir: String, workdir: String, check: ResultCheck) -> CheckRequest;
}

/// A failed check as the state records it. It can only be made from a `CheckError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFailure { /* private */ }

impl CheckFailure {
    /// The failure of `error`. Its line is `check_detail(error)`.
    pub fn of(error: &CheckError) -> CheckFailure;
    /// The line for `Attempt::detail`.
    pub fn detail(&self) -> &str;
}

/// What a result check answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckVerdict {
    /// The result file matches the schema.
    Passed,
    /// The check was made, and it failed.
    Failed(CheckFailure),
}

/// `Ok(())` is `Passed`; `Err(error)` is `Failed(CheckFailure::of(&error))`.
impl From<Result<(), CheckError>> for CheckVerdict { /* … */ }

/// Who makes the result checks of an engine.
pub trait ResultChecker {
    /// Why a check could not be made. Its `Display` texts, and those of its causes, hold
    /// nothing that was read from the result file or from the schema file.
    type Error: std::error::Error + 'static;

    /// Judges one result. `Ok` is the verdict of a check that was made; `Err` says that it
    /// could not be made.
    ///
    /// The engine may drop the future before it has completed. After the drop nothing goes
    /// on working for that check: no thread and no process.
    async fn check(&self, request: &CheckRequest) -> Result<CheckVerdict, Self::Error>;
}

/// The checker of an engine that was given none: it makes no check and says so.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoChecker;

/// Why `NoChecker` makes no check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NoCheckerError {
    #[error("this engine has no result checker")]
    Absent,
}

impl ResultChecker for NoChecker {
    type Error = NoCheckerError;
    /// Always `Err(NoCheckerError::Absent)`, at the first poll.
    async fn check(&self, request: &CheckRequest) -> Result<CheckVerdict, NoCheckerError>;
}
```

`DETAIL_CHECK_TIMED_OUT` is the text `the result check gave no answer within ` followed by the `Display` of `CHECK_TIME_LIMIT`; a unit test holds the two together.

### 5.4 The engine

```rust
/// The run engine. A clone is the same engine.
pub struct Engine<S, P, L, G = Unlimited, H = NoHistory, C = NoChecker> { /* private */ }

impl<S, P, L, G, H, C> Clone for Engine<S, P, L, G, H, C> { /* … */ }

impl<S, P, L> Engine<S, P, L, Unlimited, NoHistory, NoChecker>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
{
    /// As 200 and 202 have it: the same six arguments.
    pub fn new(
        store: Rc<S>,
        spaces: Rc<Spaces>,
        secrets: Rc<P>,
        launcher: Rc<L>,
        clock: SharedClock,
        settings: EngineSettings,
    ) -> Engine<S, P, L, Unlimited, NoHistory, NoChecker>;
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    pub fn with_gate<G2: Gate + 'static>(self, gate: Rc<G2>) -> Engine<S, P, L, G2, H, C>;
    pub fn with_history<H2: HistoryStore + 'static>(self, history: Rc<H2>) -> Engine<S, P, L, G, H2, C>;

    /// The same engine with the checker that makes its result checks.
    pub fn with_checker<C2: ResultChecker + 'static>(self, checker: Rc<C2>) -> Engine<S, P, L, G, H, C2>;

    /// As 200 has it.
    pub async fn start_run(&self, start: RunStart) -> Result<StartedRun, StartRunError>;
}
```

`Engine<S, P, L>`, `Engine<S, P, L, G>` and `Engine<S, P, L, G, H>` name the same types as before, with `C` = `NoChecker`.

### 5.5 What does not change

`RunStart`, `StartedRun`, `EngineSettings`, `StepLaunch`, `StepLauncher`, `StartedAttempt`, `Gate`, `Unlimited`, `NoHistory`, `StartRunError`, `StepStartError`, `RunError`, `error_line`, `retry_delay` and every other public item of 200, 201 and 202: no member, no bound, no method and no variant is added or changed. No contract type changes.

## 6. Behaviour

### 6.1 The check in the end sequence

- CK1. **When.** At the end of an attempt, after 200 E2, the engine makes the result check exactly when all of these hold: the command is a step of the workflow and not an entry of a close (202); the step has a `check`; the result is usable (200 E3); `exit` is `exited` with the code 0; `stop` is absent. In every other case no check is made: the checker is not called, no sleep is created, and the attempt gets what 200 E3 and E4 give it.
- CK2. **The request.** It is `CheckRequest { output_dir, workdir, check }`: `output_dir` is `StepFiles::output_dir` of the step, the folder of 200 A3; `workdir` is `Invocation::workdir` in the state of the step, which is the working directory that this attempt resolved to (200 A5 writes the invocation before every launch); `check` is the `check` of the step in the workflow of the run, unchanged. The engine judges no text and builds no path. Should the state name no invocation, which 200 A5 rules out for an attempt with a result, the checker is not called and the attempt gets the third row of CK4 with the line `the step state names no working directory`.
- CK3. **The call and the limit.** The engine creates one sleep, `Clock::sleep(CHECK_TIME_LIMIT)`, calls `ResultChecker::check(&request)` once, and awaits the two together in the run task. Whenever both are polled, the check is polled first. The engine starts no task, no thread and no blocking task for a check.
- CK4. **The answer.** The first of these that happens decides:

  | What happens | Reason of the attempt | `detail` |
  | --- | --- | --- |
  | `Ok(CheckVerdict::Passed)` | None | Absent |
  | `Ok(CheckVerdict::Failed(failure))` | `check_failed` | `failure.detail()` |
  | `Err(error)` | `check_failed` | The cut (CR13) of the text that is `DETAIL_CHECK_NOT_MADE` followed by `error_line(&error)`: the whole `detail` has at most 1 027 characters |
  | The sleep completes and the check has not answered | `check_failed` | `DETAIL_CHECK_TIMED_OUT` |

  In the last row the future of the check is dropped at once, before the write of the attempt, and nothing of that check is awaited afterwards. In the other rows the sleep is dropped before that write. An answer that is there when the sleep has completed stands (CK3).
- CK5. **What the attempt gets.** In every row `ended_at` is `StepResult::ended_at`, `exit_code` is 0, `signal` is absent and `log_stop` is copied as 200 T1 says. With a reason, the status and the `retry_at` of the write are those of 201 RT4, and 201 DL3 counts from `ended_at`: the time that a check took does not move `retry_at`. Without a reason the step is `success` (201 RT8).
- CK6. **One write.** The end of the attempt is written once, by 200 E6, with the answer of the check in it, and the permit of the step is dropped after that write. Nothing is written between the read of the result and that write, so no state says that a check is under way.
- CK7. **Once.** `ResultChecker::check` is called at most once for an attempt, and the result of the attempt is read once (200 E2). The next attempt of the step is checked anew, with a request of its own.
- CK8. **One piece.** From the read of the result to the write of 200 E6 the run task does nothing else for the run: no other end sequence, no start sequence, no request to the gate, no retry that came due, no close. What arrived meanwhile is taken up after the write, in the order that 200 and 201 give. So a run makes one check at a time, and one check holds its run for at most `CHECK_TIME_LIMIT` (200 K7 says the same of a start sequence that waits). Other runs and everything else on the runtime go on: the wait is an `await`.
- CK9. **A run that needs attention or is broken.** The check is made in such a run too: the one write of the end needs its answer, and the document is that of any run (201 HL2; in a broken run it is the write that 200 Z1.2 still tries). A run cannot come to need attention or break while a check of it is under way, because both begin with a write of its own run task (CK8); so nothing of a check is dropped for 201 HL1.
- CK10. **Not finished.** A run is not finished and not closed (201 WT7, 202 CL1 and CL2, 200 L5) while a check of it is under way: the run task is inside the end sequence (CK8).
- CK11. **The permit.** The attempt holds its step permit through the check (200 A8, E6).
- CK12. **Nothing for a step without a `check`.** For such an attempt, and for every entry of a close, nothing of this task shows: no call of the checker, no sleep, no write and no line of the log beyond 200 to 202. An engine with any checker drives a workflow without a `check` as the engine of 202 does.
- CK13. **The engine never judges.** Nothing that runs for an engine calls `check_result`, builds a validator or opens one of the two files. With `NoChecker` every check that is due ends in the third row of CK4, with the `detail` `the result check could not be made: this engine has no result checker`.
- CK14. **A dropped run task.** When the run task is dropped (200 Z6), the future of a check under way is dropped with it.

### 6.2 `check_result`

- CR1. The function does these in this order and returns the first error: it judges the text of `check.file`, then the text of `check.schema` (CR2); it opens, bounds, reads and parses the result file (CR4 to CR6); it opens, bounds, reads and parses the schema file; it builds the validator (CR7); it judges the result (CR8).
- CR2. A text is judged by these rules, and the first that applies is the error, with `field`: it is empty (`EmptyPath`); it holds a character for which `char::is_control` is true (`ControlCharacter`); it starts with `/` (`AbsolutePath`); one of its parts between the `/` characters is `..` (`ParentComponent`). A part such as `a..b` or `...` is a name. These are the rules of 220 S1.
- CR3. *The rest* of a text is its parts between the `/` characters, without the empty parts and without the parts that are `.`, joined by `/`. *The path* of a file is its folder when the rest is empty, and otherwise the folder, a `/` unless the folder ends with one, and the rest. The folder is `output_dir` for `check.file` and `workdir` for `check.schema`. So `./out//result.json` under `/d/output` is `/d/output/out/result.json` (220, `rest` and `J`).
- CR4. A file is opened with `pero_platform::open_walked(path)`, and with nothing else. An error is `Open` with `field` and that error. So: nothing at the path is `WalkError::Io` with the kind `NotFound`; a folder, a named pipe, a socket or a device is `WalkError::NotRegular`; a symbolic link on the path, the last part included, is followed; a folder that does not start with `/` is `WalkError::NotAbsolute`.
- CR5. The bound of a file is `field.limit()`. When `OpenedFile::size()` is above it, the error is `TooLarge` with that `limit`, and nothing is read. Otherwise at most the bound plus 1 bytes are read; when more than the bound came, the error is `TooLarge`; an error of the read is `Read`. A file of exactly the bound is read whole.
- CR6. The bytes are parsed as one JSON document into a `serde_json::Value`. An error is `NotJson` with `line` and `column` of the error of `serde_json`, and with the fault `Eof` when `serde_json::Error::classify()` is `Category::Eof` and `Syntax` otherwise. So: an empty file is `Eof` at line 1, column 0; a byte order mark, text after the document, bytes that are no UTF-8 and a number such as `1e999` are `Syntax`; a document in which more than 127 arrays and objects are open at once is `Syntax` at the place where the 128th opens. Every JSON value is a document, `null` and a number too. Of a member that an object names twice, the last is judged.
- CR7. The validator is built with `jsonschema::options().with_retriever(r).build(&schema)`, where `r` answers every request with an error and touches nothing. An error of the build whose kind is `ValidationErrorKind::Referencing` is `SchemaReference`. Every other error of the build is `NotSchema`. No other option of the library is set. So:
  1. a `$ref` to an address of any scheme, to another file, or to a part that the file does not hold, and a `$schema` that the library does not know, are `SchemaReference`; no file and no connection is opened for them, also when the other file exists;
  2. a `$ref` to a part or an `$anchor` of the same file is followed;
  3. a schema without `$schema` is read as draft 2020-12; `true`, `false` and `{}` are schemas;
  4. a document that is no schema, such as `5` or `{"type": 5}`, is `NotSchema`;
  5. the exception to the first point is the address of a meta-schema that the library carries, such as `https://json-schema.org/draft/2020-12/schema`: a `$ref` to it is answered from the library's own copy, and nothing is opened for it either.
- CR8. The result is judged with `Validator::is_valid`. `true` is `Ok(())`; `false` is `Mismatch` with the two paths.
- CR9. No `CheckError` holds a byte that was read from the result file or from the schema file, in no member and so neither in its `Display`, its `Debug`, `error_line` nor `check_detail`: no value, no name of a member and no place inside a document other than the line and the column of CR6. Of an error of `serde_json` the function reads `classify()`, `line()` and `column()`; of an error of the build the variant of its kind; it never takes a text of either library.
- CR10. The function keeps nothing. Every call opens both files and builds the validator anew; when it returns, both files are closed and the texts, the parsed documents and the validator are dropped.
- CR11. The function sets no time limit, starts no thread and never waits for a writer of a named pipe.
- CR12. `check_detail(error)` is the cut (CR13) of `error_line(error)`.
- CR13. *The cut* of a text is the text itself when it has at most `MAX_CHECK_DETAIL_CHARS` characters, and otherwise its first `MAX_CHECK_DETAIL_CHARS` characters followed by `...`.
- CR14. `CheckFailure::of(error).detail()` is `check_detail(error)`. `CheckVerdict::from(Ok(()))` is `Passed`, and `CheckVerdict::from(Err(error))` is `Failed(CheckFailure::of(&error))`.
- CR15. `NoChecker::check` answers `Err(NoCheckerError::Absent)` for every request, at the first poll, and touches nothing.

### 6.3 The bounds

| # | What is bounded | The bound | Where it is held | At the bound | The step gets |
| --- | --- | --- | --- | --- | --- |
| BD1 | The result file | `MAX_RESULT_BYTES`, 262 144 bytes | CR5 | The file is not read | `check_failed`, `the result file <path> is larger than 262144 bytes` |
| BD2 | The schema file | `MAX_SCHEMA_BYTES`, 65 536 bytes | CR5 | The file is not read | `check_failed`, `the schema file <path> is larger than 65536 bytes` |
| BD3 | The nesting of either document | 127 arrays and objects open at once | CR6, by the parser | The parse stops where the 128th opens | `check_failed`, `… is not JSON: a syntax error at line L, column C` |
| BD4 | The time of one check | `CHECK_TIME_LIMIT`, 10 s on the clock of the engine | CK3, CK4 | The check is dropped; the checker leaves nothing working | `check_failed`, `DETAIL_CHECK_TIMED_OUT` |
| BD5 | The recursion of building and judging | The stack of the thread that 214 gives the check: 1 MiB | 214 (9) | That thread overflows its stack, which ends the check process | `check_failed`, `DETAIL_CHECK_NOT_MADE` and the line of 214's error |
| BD6 | The length of a `detail` | `MAX_CHECK_DETAIL_CHARS`, 1 024 characters, and `...` | CR13, CK4 | The line is cut | |
| BD7 | The answer that the daemon reads from a check process | A fixed number of bytes that 214 names | 214 (9) | The answer is an error of the checker | `check_failed`, `DETAIL_CHECK_NOT_MADE` and the line of 214's error |
| BD8 | The checks of one run at once | One | CK8 | The end of another attempt of the run is recorded after the write | |
| BD9 | The checks of the daemon at once | No bound of its own: every check belongs to an attempt that holds its step permit, so the limits and pools of 211 count it as that step. Until 211 fills the gate nothing bounds the number but the number of runs, one check for each (BD8) | CK11 | | |
| BD10 | The memory of one check process | On Linux the address space of the process, 512 MiB, which the process sets for itself. On macOS there is no bound | 214 (9, statement 10) | An allocation fails, which ends the check process | `check_failed`, `DETAIL_CHECK_NOT_MADE` and the line of 214's error |

Why the two sizes differ: a result costs its parsed form, four to five times a megabyte for 256 KiB, and that is all. A schema costs what the library builds from it: for an ordinary schema three to five megabytes at 64 KiB and 13 to 17 at 256 KiB; for a schema of many different small patterns 21 MiB at 64 KiB and 83 MiB at 256 KiB; and for the quadratic shapes 28 MiB at 64 KiB and 417 MiB at 273 KiB (2.1). A schema is written by a person; 64 KiB is more than any schema file in this repository has.

What the bound on the schema does not do: it keeps an ordinary schema cheap, and it does not bound what a schema can cost. 2 000 patterns with a repeat count fit 61 KiB and take 442 MiB, 1 084 MiB or more than 1.5 GiB, by the count (2.1). No bound on a size holds that, and the stack of BD5 does not either, because the build of a pattern needs no recursion. What holds it is BD10 on Linux and only the time of BD4 on macOS (K1, K2).

How much the checks of a daemon take together: each check is one process for at most ten seconds, and there is one for each run that has a check under way (BD8, BD9). On Linux that is at most 512 MiB of address space for each; in the scratch program that left a check about 300 MiB (2.1). An ordinary check takes at most 5 MiB of heap and 5 to 15 MiB resident.

### 6.4 The failure reason

- FR1. `check_failed` is the one reason that this task starts to write. It is written in the one write of 200 E6, by CK4, and nowhere else. The six other reasons are written where 200 writes them.
- FR2. An attempt has `check_failed` only together with `exit_code: 0`, no `signal` and a `detail`.
- FR3. `check_failed` is a retried reason since 201 (RT2): this task adds no retry rule, and 201 RT1 to RT9, DL1 to DL4, WT1 to WT9 other than what 6.9 amends, HL1 to HL4 and GT1 to GT3 hold for it as for every retried reason.

### 6.5 Secrets

A result file, and a schema file too, may hold a value that is a secret of the step.

- SC1. The `detail` of an attempt with the reason `check_failed` is one of three things: the line of a `CheckFailure`, which can only be made from a `CheckError` (5.3) and so holds nothing that was read from either file (CR9); the fixed text `DETAIL_CHECK_TIMED_OUT`; or `DETAIL_CHECK_NOT_MADE` with the line of an error of the checker, whose texts hold nothing that was read from either file by the contract of `ResultChecker::Error`.
- SC2. The engine reads neither file and holds no byte of either. What it passes to the checker is two paths and the two texts of the workflow.
- SC3. What a `CheckError` can hold that did not come from this crate: the two texts of the workflow; the two folders; the text of a `WalkError`, which names paths, the path of a link and a user id; the text of an error of the system; a line, a column and the kind of a JSON fault. None of it is content of a file.
- SC4. No line of the log holds a `detail` of a failed check (LC3), and a line about a check that could not be made holds the line of the checker's error and nothing else of the check (LC1).
- SC5. So no state document, no line of the log and no text of an error of this task holds a byte of a result file or of a schema file. The acceptance cases 9 and 36 plant a made-up token in both files and search for it.

### 6.6 The log of the daemon

- LC1. When a check could not be made (CK4, third row), the engine logs one line at `warn`: the run as 200 I2 names it, the key of the step, the number of the attempt, and `error_line(&error)`.
- LC2. When a check gave no answer in time (CK4, fourth row), the engine logs one line at `warn`: the run, the key of the step, the number of the attempt, and the limit.
- LC3. A check that was made logs nothing of its own, passed or failed. The line of 201 LG1 for a write of `waiting_for_retry` names the reason `check_failed` and no `detail` (201 LG2).
- LC4. 200 I2 holds for both lines: no text of a command, no value of a variable, no secret, and every text that comes from an error goes through `error_line`.

### 6.7 The network

- NW1. A validator is built only as CR7 says, with a retriever that answers every request with an error and does nothing else. No other way to build one is used (DC4).
- NW2. `jsonschema` is a dependency of `pero-engine` with no feature. In the build of the workspace it has none of the features `default`, `resolve-http`, `resolve-file` and `tls-aws-lc-rs`, and `Cargo.lock` holds no package `reqwest`: the program has no code that could open a connection for a schema.
- NW3. So a `$ref` to an address opens no connection for two reasons that do not depend on each other: the program holds no client (NW2), and the retriever refuses before a feature of the library could be asked (NW1), also if a later task turned such a feature on.
- NW4. A `$ref` to another file opens no file (CR7, point 1).
- NW5. The crate names nothing of `std::net` and nothing of `tokio::net`.

How the design shows it: NW2 and NW1, each alone. How a test shows it: case 33 gives schemas that name another file, which exists and holds `true`, and expects `SchemaReference`, where a check that read the file would answer `Ok(())`. For an address a test in the test process cannot tell a refused request from a connection that failed, so three cases hold that part: the unit case 49 asks the retriever itself; the command case 62 reads the features of the library and the lock file, which hold no client; the reading case 53 reads how a validator is built.

### 6.8 Discipline of the code

- DC1 (in the place of 200 Y3, 201 DS1 and 202 CD1). The crate touches the file system in three places: the output folder (200 A3), the lookup of `pero-config` (200 W1), and `check_result`, which opens two files for reading through `pero_platform::open_walked` and through nothing else. The third is reached by no code that runs for an engine (CK13): outside tests, `check_result` has no caller in this task, and from 214 on its one caller is the function of the hidden command.
- DC2 (in the place of 200 Y4 and 201 DS2). Time comes from the clock that the engine was built with. The engine awaits two kinds of sleep: `Clock::sleep_until(retry_at)` of 201 WT1, and `Clock::sleep(CHECK_TIME_LIMIT)` of CK3. Nothing of `tokio::time` is named.
- DC3 (added to 201 WT9 and DS3). A sleep of CK3 is alive only while its check is under way: it is created for a check and dropped before the write that records the attempt. A run of a workflow without `retries` and without `check` never holds a sleep. For a check under way a run task holds one sleep, the future of the checker and the step permit, and no thread.
- DC4. `jsonschema` is named only in the module of `check_result`. A validator is built only as CR7 says and asked only through `Validator::is_valid`: `validate`, `iter_errors`, `evaluate` and `apply`, the free functions `jsonschema::is_valid`, `jsonschema::validate` and `jsonschema::validator_for`, and a build without `with_retriever`, are not used.
- DC5. Between two checks the crate holds no schema, no validator and no result: no `static`, no `OnceLock` and no cache.
- DC6. 200 Y1, Y2 and Y5 hold unchanged in this task: the crate starts no process and sends no signal, nothing calls a `StopFn`, and no secret value is held for a check. 214 amends Y1 for the process that it starts, and says so.
- DC7 (added to 200 Y6). An engine that drives no run holds the checker as one more of the values it was built with, and no task, no timer and no thread for it.

### 6.9 The statements of 200, 201 and 202 that this task changes

| Statement | As it is | With this task |
| --- | --- | --- |
| 200 E3 | `exited` with 0 has no reason | For a step with a `check`, CK4 decides |
| 200 K7 | A start sequence that waits holds its run | And an end sequence with a check, for at most `CHECK_TIME_LIMIT` (CK8) |
| 200 Y3, 201 DS1, 202 CD1 | Two places of the file system | DC1 |
| 200 Y4, 201 DS2 | One kind of sleep, for the retry | DC2 |
| 201 WT9, DS3 | A sleep only for a step that waits for its retry | DC3 |
| 201 NC1, NC2 | The engine makes no result check | CK1 to CK14 |
| 201 FR1, and the row `check_failed` of its 5.7 | Nothing writes the reason | FR1 |
| 201 K13, A19; 200 K3, A12 | The result check stays open until 205 | Closed by this task together with a checker: 214, 213 and 300 (section 9) |
| 200 4.4, 202 4.2 | `Engine<S, P, L, G, H>` | A sixth parameter with a default, and `with_checker` (5.4) |
| 201, unit case 33 and reading cases 34 and 38; 202, reading case 38 | They hold NC1, NC2, DS1, DS2 and CD1 | Replaced by the cases 44, 52 and 53 of this task. None of them is frozen |
| 202 CD2 | A close awaits no sleep “(201 DS2 holds)” | A close still awaits no sleep: no entry has a `check` (CK1). The statement it names is DC2 |

200 Y1 and the list of `tokio` features in section 10 of 200 are not changed by this task.

For a workflow without a `check` nothing of this table shows (CK12). No workflow of the frozen targets of 200, 201 and 202 has a `check` (201 TH11, 202 TK11), so those tests stand as they are (section 13).

## 7. A daemon that died, and a result that a later daemon finds

The check only reads, and it reads files that the engine never writes. Nothing is written while it runs (CK6).

| The daemon died | On disk | What can be concluded |
| --- | --- | --- |
| After the result of an attempt of a step with a `check` was written, before the write of its end: before, during or after the check | An open attempt, its result file, and what the command left in the output folder | As the row “After 6” of 200 and of 201: the end can be recorded. The check is due again, from the output folder, `invocation.workdir` and the workflow of the run; then the decision of 201 RT4 |
| After the write of the end | The attempt with `ended_at`, and with `check_failed` and its `detail` if the check failed | The attempt is never checked again (201 RT6) |

- RS1. **The same place.** An open attempt whose result a later daemon finds is ended by the end sequence of 200 5.7 with CK1 to CK14 at the same place: the request of CK2 is built from the state of the step and the workflow of the run, and the check is made by the checker of that daemon, with its own time limit, which counts from the moment that daemon starts the check.
- RS2. **The verdict is that of the later moment.** The two files are judged as they are when the later daemon looks. A check only reads and keeps nothing (CR10), so making it again after a daemon died between the answer and the write is harmless.
- RS3. **No daemon dies of a check, at no start.** The process of the daemon never judges (CK13). A check that overflows a stack, takes memory or does not end does so in the process that 214 starts for it; the daemon sees an end without an answer or the time limit, and writes `check_failed` in the one write. Once that is written the attempt is closed, and no start makes the check again. This is the answer to the review, F1, point 4, and to the note of 203.
- RS4. **A check of a daemon that is gone.** The process of a check ends by itself when the daemon that started it is gone (9, “214”): it keeps nothing, writes nothing, and no later daemon looks for it.
- RS5. **How many at once after a restart.** A run task makes one check at a time (CK8), so a daemon that adopts runs makes at most one check per adopted run at once. Whether an adopted attempt holds a permit while its end is recorded is 203's and 211's to say.

## 8. Cancel: what binds 204, and what is proposed to it

This task builds none of this. 200 C11 and 201 section 8 ask it to say what a cancel does with a check under way; 204 is designed after this task and reads this section.

Binding, because it follows from what this task builds:

- CC1 (200 C9). The cancel request is recorded at once, without waiting for the run task. The run task acts on it when the end sequence that is under way has written its attempt: at most `CHECK_TIME_LIMIT` and one write later.
- CC2 (200 C3). A check has no wrapper and no `StopFn`: nothing is stopped for it and no signal is sent. The wrapper of that attempt has ended (200 E7).
- CC3 (200 C4). The answer of the check stands. A step whose check passed is `success`; a step whose check failed, could not be made or gave no answer in time has the reason `check_failed`. A step with a `check` is never `success` without the answer `Passed`, cancel or not.
- CC4 (200 C7). An end sequence that is under way holds back the write of `cancelled` until its own write, and no longer. That is said of one end sequence. Every attempt of the run whose wrapper has ended and whose end is not yet recorded is ended through an end sequence of its own before `cancelled` is written (200 C4, C7), each with its check when CK1 asks for one (CC3), and a run makes them one after the other (CK8). So with several such attempts the write of `cancelled` is held back by up to `CHECK_TIME_LIMIT` for each of them. The design of 204 says how long that may be.

Proposed to 204, which confirms or changes it in its own design:

- CC5. 204 does not drop a check that is under way: the wait is bounded by ten seconds, and the answer tells a person whether the work of the step was good. The seam would allow the other choice, because a check may be dropped at any moment (5.3); a design that takes it says what the attempt then gets, and CC3 forbids `success`.
- CC6. CN4 of 201 covers an attempt whose check failed after the request: it is written `failed` and not `waiting_for_retry`.

## 9. What other tasks get

The four rules of 200 section 8 stay. This task uses rule 1 (the parameter `C`).

**203.** Section 7. It ends a watched attempt through the end sequence, so the check is where CK1 puts it; it adds no second way to make a check. Its acceptance targets (`engine_adopt` and `engine_adopt_real`, with those of 207 and 208) are frozen while this task is in work. Whichever of the two is published second shows, by the search of command case 60, that no frozen engine target other than `engine_check` drives a workflow with a `check` (section 13).

**204.** Section 8.

**214, `214-engine-check-process`.** It builds, in `pero-engine`, a `ResultChecker` that starts the executable of the daemon for one check, and the `clap` arguments type and the function of the hidden command, as `pero-wrapper` owns both ends of the wrapper. What passes between the two ends is private to the crate. These statements bind its design. The statements 1 to 9 are those of design iteration 1, which the row of 214 on the board calls “the nine statements”. The statements 10 to 14 were added in iteration 2 on the word of the review of 205 (its F1 and F3 and its ruling on the split); they are the points (1) to (5) of that row, in its order.

1. The child is started from the path of the daemon's own executable, which the checker is given when it is built. Nothing of the request is in the arguments; the request is one JSON line on the standard input of the child.
2. The child gets an empty environment and reads no variable and no configuration.
3. The standard error of the child is discarded: a text of the library may quote a value. Nothing that the child prints there reaches the log of the daemon or a `detail`.
4. The answer is one line on the standard output, and the daemon reads no more than a fixed number of bytes of it (BD7). It carries `Passed`, or the line of `check_detail` of the `CheckError`; the daemon makes the `CheckFailure` from it through a constructor that stays private to the crate, which passes the line through `error_line`'s rule for control characters and the cut of CR13 again.
5. In the child, `check_result` runs on a thread of its own with a stack of 1 MiB (BD5). The stack bounds the recursion of a check and nothing else. 2.1 has the reasons for the size: the shapes with a real use (the tree at the depth bound, the ring of 64 definitions with 127 nested arrays, 2 000 levels of doubled references, a chain of 7 000 references) answer on it in a release build, and a ring that recurses without end overflows it at once. It is no bound on memory: the deepest quadratic build that fits it takes 23.2 MiB of heap (140 levels) where a stack of 2 MiB lets it take 100 MiB, but a schema that needs no recursion takes hundreds of megabytes on any stack (statement 10). The design of 214 may take another size if it shows, by measuring the `pero` binary, a shape with a real use that needs it.
6. The child ends when its standard input is closed, whatever its check is doing. The daemon keeps the input open until it has the answer. So the child of a daemon that died, and the child of a test that failed, end by themselves; the child keeps no clock and no deadline of its own.
7. When the future of a check is dropped (CK4, CK14), the child is killed at the drop, and the runtime reaps it a moment later (two to three milliseconds in the probe of the review of 205). So a test that looks for a check process after a drop polls until none is left. This is the only signal that 214 sends, to a process that it started and that runs no command of a user; it amends 200 Y1 for it and says so, with the `tokio` features `process` and `io-util` that section 10 of 200 kept off.
8. Every end of the child other than an answer is an error of the checker, so the attempt is `check_failed` (CK4, third row) and never `lost`: the child could not be started, it ended with a code or a signal and gave no answer, the answer is too long or cannot be read. The texts of these errors quote nothing of what the child wrote (SC1).
9. `check_result` has no caller in the product other than the function of the command (DC1).
10. **The memory of the child** (BD10, D19; for the person: A14). Neither the two size bounds nor the stack bound what a check takes: a schema of 60 901 bytes with 2 000 patterns takes 442 MiB in under a second and more than 1.5 GiB within three, on macOS and on Linux (2.1).
    - *On Linux* the child limits its own address space to 512 MiB before it reads its request, through a function of `pero-platform` that sets the limit for the calling process. That function is a task of `pero-platform`, opened when the design of 214 asks for it. A check that needs more fails to allocate, which ends the child without an answer, and statement 8 makes that `check_failed`. Measured at 512 MiB in 2.1: every ordinary check at the bounds passes, and the costly ones end within 0.4 to 1.4 s.
    - *On macOS* there is no limit, and the design of 214 says so where a user can read it. `setrlimit` refuses a limit on the address space and on the data size there, with `EINVAL` (2.1). A check is bounded by the time limit of CK3 only, and by the arithmetic of 2.1 that allows several gigabytes for up to ten seconds.
    - The number is for 214 to confirm with the `pero` binary. It cannot be much smaller: the address space of the smallest check was already 206 MiB in the scratch program, because the C library reserves address space for every thread that allocates, and a limit of 128 MiB broke ordinary checks. The `pero` binary may have more threads than the scratch program; the design of 214 measures its base before it fixes the number, and may take another number for that reason.
    - Why a limit at all, when the author of a schema is the author of the command of the step and that command may take any memory: the limit is against a mistake, not against an attacker. A pattern with a large repeat count is an ordinary thing to write, and without the limit one such schema takes the memory of the machine for ten seconds at every attempt of its step.
11. **No descriptor but the three.** The child inherits no descriptor other than its three standard streams, and no other process that the daemon starts, a wrapper among them, holds the write end of the input of the child. Statement 6 and RS4 rest on it: a child whose input is also held by a wrapper that outlives the daemon would not end with the daemon. The design of 214 states it and tests it.
12. **A write to a child that has ended** is an error of the checker (statement 8). It is never a signal that ends the daemon, whatever 300 decides for the quiet end of client commands whose reader went away (166, section 8).
13. **The request names its format.** A child of an executable that was replaced under a running daemon then answers an error that says so, and not a line that the daemon cannot read.
14. **Its own tests need no `pero` binary.** The checker is given the path of an executable, so the tests of 214 give it a stand-in program that answers, floods, stays silent, ends without an answer or outlives the limit; the function of the command is called in the test process.

**213, `213-engine-wire-check`.** It adds the hidden command to `crates/pero/src/main.rs`, with its line in `reads_config`, a helper of the acceptance harness in a file of its own that gives a test the checker of 214 for the `pero` binary of its sandbox, and the acceptance target with a real wrapper and a real check process (10.5). It is the first task that can measure the `pero` binary with the schema library in it: its size, and the time and the resident size of one check process, on macOS and on Linux.

**211.** A check runs while its attempt holds its step permit (CK11): a pool or a global limit counts the check as part of the step, and no permit is asked for a check. Until 211 fills the gate nothing bounds how many checks run at once but the number of runs, one check for each (BD9).

**220, 223.** Nothing changes. The run applies the text rules of 220 S1 again (CR2) and builds the path as 220 S3 does (CR3). Layer 2 asks with `std::fs::metadata` and the check opens with `open_walked`; they differ in one case, a link of another user in a folder that every user may write (`WalkError::ForeignLink`), which the check refuses.

**300.** It builds the engine with `with_checker` and the checker of 214, which it gives the path of its own executable, and depends on 213 where its row named 205. Without that call every step with a `check` fails with `this engine has no result checker` (CK13).

The guard that design review 2 of 201 gave the row of 300 no longer guards. It was one end-to-end run whose step exits with 0 and whose check fails, expected `failed` with `check_failed`, “so that an assembly without 205 cannot be green”. With D5 an assembly that forgot `with_checker` gives exactly that answer. In its place 300 owes two end-to-end runs under a daemon of a sandbox: a step that exits with 0 and whose result matches its schema, expected `success`; and one whose result does not match, expected `failed` with `check_failed` and a `detail` that names the result file and the schema file. The first cannot pass without a checker, and the second cannot show that `detail` without one.

Its lightness budget tests measure a daemon that never runs the schema library: at rest and after a run with a check its own memory is what it was without one, and the review's note for the row 300 (3.4 MiB after the first check) no longer applies to the daemon. The size of the binary with the library and the cost of one check process are measured too.

**303, 304, 151 to 153, 161.** The views show `check_failed` with its `detail` as 013 defines them.

## 10. How it is tested

### 10.1 One target

`tests/acceptance/tests/engine_check/`: the engine in the test process with the stand-ins of 200 9.3, a `ManualClock`, and a stand-in for the checker; and `check_result`, `check_detail` and the small types called directly. It starts no process and never names `pero_acceptance::launcher`, `pero_exe`, `Sandbox` or `pero_wrapper::Launcher`. A test is `#[tokio::test(flavor = "local")]`, or a plain `#[test]` when it awaits nothing; case 67 is a plain `#[test]` with a runtime of its own (TC11).

This task has no target with a real process: the wrapper adds nothing to a check that the stand-in launcher does not show, and the real check process is 213's.

### 10.2 The harness

- TC1. 200 H2 holds: a test awaits only through `within` and never calls `poll_until`.
- TC2. **What the acceptance test author may add under `tests/acceptance/`:** the folder `tests/engine_check/` with its `main.rs` and the modules that it declares. Nothing else changes: no file of the harness in `src/`, no entry of `Cargo.toml`, no file of another target. The crate has every dependency that the target needs.
- TC3. The target may take the frozen file `tests/engine_core/support.rs` in as a module with `#[path]`, unchanged, with `#[allow(dead_code)]` on that one `mod` line (201 TH3, 202 TK3). Its helpers `started`, `refused` and `one_step_run` take an engine without a checker; a module of the new target has its own for an engine with one. The helpers of 201 TH4 for an attempt after the first are written again in that module, or taken from the text of TH4. For the one entry of a close that a case drives (case 25), the module does what 202 TK3 and TK4 say for an entry.
- TC4. **The stand-ins of the new target.** Each implements a public trait and is built from public items alone.
  - *The judging checker* implements `ResultChecker`. It keeps every `CheckRequest` it got, in order, each with the names of the events of the fixture at that moment. It answers at the first poll with `Ok(CheckVerdict::from(check_result(&request.output_dir, &request.workdir, &request.check)))`.
  - *The scripted checker* implements `ResultChecker` and keeps its requests in the same way. For each call it takes the next instruction that the test gave it: *answer* a given verdict at the first poll; *refuse* with its own error, whose `Display` text, and where a case says so whose cause, the test gives; or *hold*, which stays pending until the test gives the answer. A held future that is dropped without an answer is counted, and the names of the events of the fixture at that moment are kept with it. A call without an instruction fails the test.
  - *The counting clock* implements `pero_contracts::Clock` around the `ManualClock` of the fixture: `now` and `sleep_until` are passed on, and every `sleep_until` is counted. The default `sleep` of the trait reaches `sleep_until`, so every sleep that the engine creates is counted once.
- TC5. *The judging engine* of a case is the engine of the fixture with the judging checker, and *the scripted engine* the same with the scripted checker: `Engine::new` with the store, the spaces, the provider and the launcher of the fixture, the counting clock and `Fixture::settings()`, then `with_checker`.
- TC6. No test waits for real time (201 TH5): a test moves the `ManualClock`, and before it does, it has awaited what the case names, an event or a pending sleep through `wait_for_pending`. Where a case says that something does not happen, the test waits for the last event that the case expects, gives the runtime 32 turns and compares (201 TH6).
- TC7. **The shapes that run in the test process.** A test thread has a stack of 2 MiB and the build is a debug build. No document that a case gives to `check_result` in the test process has more than 16 levels, except in case 31, whose six rows with a document of 127, 128 or 200 levels are judged by the schemas `true` and `{}` or are the schema of an empty array. Those six rows are judged on a thread of their own with a stack of 8 MiB: the test starts it with `std::thread::Builder::stack_size`, calls `check_result` on it and joins it, and a thread that cannot be started or that panics fails the test. The reason is the margin (the review of 205, F5): in a debug build the schema of 127 objects overflows a stack of 640 KiB and passes on 768 KiB, and the result of 127 arrays overflows 128 KiB and passes on 256 KiB, on the Mac and on Linux alike; nothing was measured on x86-64, which is what the required check runs, and an overflow there would end the whole target and not one test. A schema of a case that names itself is judged to a small depth: the two of case 34 to three levels, the tree of case 42 to 16, and the meta-schemas that case 33 names judge a result of one level. Every pair of a schema and a result of the cases was judged in such a build on such a stack for this design (section 16). No case runs a shape that 2.1 saw hang, overflow or take tens of megabytes: those are cases of 213 (10.5).
- TC8. Every secret value of a test is made up and holds the text `not-real`. No case depends on a permission that root ignores.
- TC9. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_check` only (200 Q6). Neither starts a process. Every run of the unit tests of the crate has a time limit around it. The limit is needed from the first change on: once the check is in the end sequence, one of the two unit tests of case 33 of 201 never ends (section 13).
- TC10. No workflow of a frozen engine target other than `engine_check` has a `check`: not of the six targets of 200, 201 and 202, and not of a target that another engine task has frozen by the time this task is published (`engine_adopt` and `engine_adopt_real` of 203 are being frozen now). The new target is the first that has one. Command case 60 searches every such target that main holds at that moment.
- TC11. **The one test that drops its runtime (case 67).** It is a plain `#[test]`. It builds the runtime that `#[tokio::test(flavor = "local")]` builds: `tokio::runtime::Builder::new_current_thread()` with `enable_all()`, made with `build_local(Default::default())`. The time driver is needed because `within` sets its one timer on it; the apply tests of the acceptance crate build such a runtime by hand already. The test drives the case inside `block_on` up to the held check, lets `block_on` return, and drops the runtime while the fixture with its engine, its checker and its clock is still alive. After the drop it awaits nothing: it reads the drops of the scripted checker, the list of events and `ManualClock::pending_sleeps`. TC1 holds inside `block_on`. That the runtime drops what a local task awaits while a value outside still holds the handle of the task was run for this design with `tokio` 1.55.1 (section 16).

### 10.3 Unit tests

The developer's tests in `pero-engine` cover what the acceptance tests cannot reach from outside: the two path rules of CR3; the `Display` text of every variant of `CheckError` for both fields; that the result of an attempt is read once when a check follows, with a store that counts; the lines of LC1 and LC2 with a logger that records, and that a check which was made logs nothing; that `DETAIL_CHECK_TIMED_OUT` names `CHECK_TIME_LIMIT`; that the retriever answers an error for any address; the branch of CK2 for a state without an invocation; that `with_gate`, `with_history` and `with_checker` give the same engine in any order; and the case that replaces unit case 33 of 201 (case 44). They are the cases 43 to 51 of `test-cases.md`. Section 13 says what the developer does with the two unit tests of case 33 of 201, and when.

### 10.4 What no test of this task does

No test of this task runs `validate`, builds a ring that overflows, builds a schema that takes hundreds of megabytes, or waits for a check that spins: each would end, hold or starve the test binary and not one test. What such shapes do is shown by the numbers of 2.1, by reading (cases 52 to 58) and by a search of the source (case 63) here, and with a real process in 213.

### 10.5 The cases that 213 carries

They are not cases of this task. They are listed so that the row of 213 is complete, and its designer gives them their final form.

- **The ring that overflows.** The schema has the definitions `r0` to `r199`, each `{"allOf":[R,R]}` with R a reference to the next, and `r200`, which is `{"type":"array","items":{"$ref":"#/$defs/r0"}}`; the root refers to `r0`; about 13 KiB. The result is 127 nested empty arrays. In the child the check overflows its stack, in a debug and in a release build (2.1). Expected: the attempt has `check_failed` with a `detail` that starts with `DETAIL_CHECK_NOT_MADE`; the engine and the test process live; the next attempt and the next run are driven.
- **The check that never answers.** The schema has the definitions `l0` to `l29`, each `{"allOf":[R,R]}` with R a reference to the next and `l29` naming `l0`; the root refers to `l0`; 1 921 bytes. The result is `1`. `is_valid` does not return (2.1). The test waits for the pending sleep of the engine's clock, moves the clock by `CHECK_TIME_LIMIT`, and expects `check_failed` with `DETAIL_CHECK_TIMED_OUT`. Afterwards no check process is left: the test polls for it until none is found, under the watchdog of the harness, because the child is killed at the drop and reaped a moment later (214, statement 7). No real time is measured: if the limit were broken the test would end on the watchdog of the harness, and the child with its parent (214, statement 6).
- **A child whose parent is gone** ends by itself. The case runs while a wrapper that the same parent started is still alive (214, statement 11): a child whose input that wrapper held would live on.
- **A schema that costs memory** (iteration 2). One case with the schema of 2.1 that has 2 000 patterns and k = 2000, 60 901 bytes, which takes 442 MiB where nothing limits it. What it expects follows the limit that the design of 214 decides (statement 10): where the child is limited, `check_failed` with a `detail` that starts with `DETAIL_CHECK_NOT_MADE`, and the engine, the test process and the next attempt live; where it is not, the verdict of the check.
- **The two ordinary cases with a real wrapper**, 54 and 55 of design 1: a check that fails and then passes on the next attempt, and a command that writes no result file.

## 11. Files and dependencies

The task owns `crates/pero-engine`: `Cargo.toml` and everything under `src/`. It changes no other crate. Under `tests/acceptance/` the acceptance test author adds exactly what TC2 lists. `Cargo.lock` gets two names in the entry of `pero-engine` and no new package: `jsonschema` is in it already, through the acceptance crate.

Dependencies that `pero-engine` gets, both from `[workspace.dependencies]`:

| Crate | Why |
| --- | --- |
| `jsonschema`, with no feature | `check_result`. `CLAUDE.md`, “JSON Schema”, names it for exactly this, with its default features off. It is its first use in a product crate |
| `pero-platform` | `open_walked` and `WalkError` (D10) |

`serde_json`, `tokio` with `rt`, `thiserror` and `log` are there since 200 and keep their features. The wait of CK3 can be written with `std::future::poll_fn`, or with `tokio::select!` and `biased`, for which the developer may add the feature `macros` under `[dependencies]` as 200 section 10 allows. No other feature of `tokio` is added: `process`, `io-util`, `time`, `fs`, `net` and `signal` stay off in this task. No crate outside the workspace list is added, and `referencing` is not named: the kind `ValidationErrorKind::Referencing` is matched without its content.

What the library costs the binary is not known for `pero`: the scratch program with the library is 9.0 MB on disk on the Mac, not stripped (2.1). No binary links `pero-engine` before 213 and 300.

## 12. Split, and for the board

**Size of this task.** About 350 lines of product code (`check_result` and its types about 200, the seam about 80, the end sequence and the sixth parameter about 70), 350 of unit tests and 1 300 of acceptance tests, in one crate. It is one pull request, of the size of 201.

**Split.** The result check of the board row is three tasks. This one is the first and keeps the id.

| Id | Crate | Scope | Depends on |
| --- | --- | --- | --- |
| `205-engine-result-check` | `pero-engine` | This file | 201, 202 (merged) |
| `214-engine-check-process` | `pero-engine` | The checker that starts a process, and the function of the hidden command; section 9, “214” | 205 |
| `213-engine-wire-check` | `pero`, and one helper file of the acceptance harness | The hidden command in the binary, the helper, the target with a real check process; section 9, “213”, and 10.5 | 214 |

**The rows are on the board.** The review of 205 confirmed the split, and the board carries its texts (“For the board” in `design-review-1.md`): the narrowed scope of the row 205; the rows 214 and 213; the row 300, which depends on 213 where it named 205 and owes the two end-to-end runs of section 9; and the additions to the rows 204, 203, 211 and 232. This file is written to agree with those texts. Design iteration 1 proposed its own one-line texts for 214 and 213 here; they are withdrawn in favour of the board's.

**The memory sentence of the row 214, and statement 10.** The row says: the memory of the child is bounded neither by the size bounds nor by the stack; the design of 214 says what limits the child; the default of the reviewer is an address space limit that the child sets for itself on Linux through a function of `pero-platform`, a task of that crate that is opened when the design asks, measured at 512 MiB, and none on macOS; the choice is a question for the person. Statement 10 of section 9 says the same and takes that default as its own: on Linux the child limits its own address space to 512 MiB through a function of `pero-platform`; on macOS there is no limit; the entry for the person is A14. It adds to the row that 214 confirms the number with the `pero` binary, and the measured reason why the number cannot be much smaller: a base of 206 MiB of address space for the smallest check (2.1).

**One row more, later.** The function of `pero-platform` that limits the address space of the calling process is a task of that crate. This design proposes no row for it: the row of 214 says that it is opened when the design of 214 asks. With the answer “no memory limit” to A14 it is never opened.

**One row proposed, for the limit of the library on a pattern** (2.4). The id is the main session's to give, in the range of the engine; the text has no bar character:

- engine-check-pattern-limit. Run engine, crate `pero-engine`. Proposed by 205 design 2. `check_result` builds its validator with a limit of the schema library on the compiled size of one pattern, so that a schema inside the size bound cannot take hundreds of megabytes through its patterns on a system that gives a process no memory limit: the option `with_pattern_options` of `jsonschema`, one constant, a pattern over the limit makes the schema `NotSchema`, and new acceptance cases in a target of their own. Its design studies which ordinary patterns the number refuses, why any limit raises the cost of small patterns (27.7 MiB against 5.3 MiB for 2 000 of them), the cache limit of the same option and patterns with lookaround, and measures on macOS and on Linux; measured by 205 on macOS only, section 2.1 of its specification. Depends on 205. Nothing depends on it; 214 reads it if it is designed first.

## 13. Frozen tests

No frozen test changes, so the task folder has no `frozen-change.diff`.

- No workflow of the frozen targets `engine_core`, `engine_core_real`, `engine_retries`, `engine_retries_real`, `engine_hooks` and `engine_hooks_real` has a `check` (200 `test-cases.md`, “The workflows”; 201 TH11; 202 TK11; the command case 46 of 201 searches for it). CK12 says that nothing of this task shows for such a workflow: no call, no sleep, no write, no line.
- Their support files name `Engine<RecStore, RecProvider, RecLauncher>`, `Engine<…, G>` and `Engine<…, G, H>`; with the sixth parameter defaulted these are the same types as before, with `NoChecker` (5.4). 202 added the fifth parameter in the same way.
- The unit case 33 and the reading cases 34 and 38 of 201, and the reading case 38 of 202, are not frozen: they are the developer's and the reviewer's, and the cases 44, 52 and 53 of this task replace them.
- **The two unit tests of case 33 of 201** are `case_33_a_step_with_a_check_succeeds_unchecked` and `case_33_a_failed_attempt_of_a_step_with_a_check_is_retried` in `crates/pero-engine/src/tests/retries.rs`. Both drive a step with a `check` through an engine without a checker, so both are wrong once the check is in the end sequence, and they fail in different ways (the review of 205, F9). The second fails where it compares the end of the run: its second attempt is now `check_failed`, and the run is `failed`. The first never ends: the step is now `waiting_for_retry`, the test awaits the end of the run, and nobody moves its clock. So the developer replaces both by the tests of case 44, in the same commit that puts the check into the end sequence. No commit of the branch holds the check together with one of the two old tests. A working tree that has the check and still has the first of them is ended only by the time limit of TC9.
- **Targets that are frozen after this design.** 203 adds `tests/acceptance/tests/engine_adopt/` and `engine_adopt_real/` while this task is in work, and 207 and 208 may add theirs. None of them may drive a workflow with a `check`: it would be driven by an engine without a checker, and its step would fail where its author expected `success`. Whichever task is published second checks it. For this task that is command case 60, which does not name six folders: it lists the engine targets that main holds at that moment, `tests/acceptance/tests/engine_*` without `engine_check`, searches each of them for the key `check:`, runs each of them, and compares the whole of `tests/acceptance/` outside `tests/engine_check/` with main. The search is read and not counted: over the six targets of today it finds one line, the text of a panic in `tests/acceptance/tests/engine_core/support.rs` (`does not pass the check: {error}`), and no key of a workflow. Design 1 said that it finds nothing; it had taken that from case 46 of 201, which searches the two targets of 201 only.

The command case 60 runs the frozen targets and compares their files with main.

## 14. Known limits

- K1. **The size bounds and the stack do not bound the memory of a check.** An ordinary check takes at most 5 MiB of heap; a schema of 64 KiB that is costly by its structure takes 21 to 28 MiB. But a schema of 61 KiB with 2 000 patterns that each have a repeat count takes 122 MiB, 442 MiB, 1 084 MiB or more than 1.5 GiB, by the count, each within three seconds, on macOS and on Linux; no ceiling was seen, and the arithmetic of 2.1 allows several gigabytes within the ten seconds of a check. Design iteration 1 called 28 MiB the worst case; the review of 205 found the patterns (its F1). What holds: the daemon has none of that memory; the check has a process of its own that lives at most ten seconds; on Linux that process cannot have more than 512 MiB of address space (BD10); and there is one check for each run that has one under way (BD9). These numbers are measured, not proven, and a costlier shape may exist.
- K2. **On macOS nothing limits the memory of a check process.** The system refuses a limit on the address space and on the data size (2.1), so a check there can take what the machine has, for up to ten seconds, at every attempt of its step. Whoever can write the schema file can also write the command of the step, which may take any memory in the same way; the limit on Linux is against a mistake, and on macOS a mistake of this kind is not caught. Closing it for every shape needs an allocator of the whole binary that counts; closing it for the one shape that was found needs only the limit of the library on a pattern, which is proposed as a task (2.4, section 12). A14 puts both before the person. On Linux the limit is one on the address space and not on the memory in use, so the number has to leave room for what the C library reserves (statement 10 of section 9).
- K3. **A schema that cannot work uses up the attempts of its step**, and a command that succeeded runs again for it (201 A1, the review, F4). It is the same for a check that could not be made and for one that gave no answer in time. For the person: A6.
- K4. **The check judges the output folder as it is when the attempt ends.** A file that an earlier attempt left passes the check of a later one (201 WT5, K6 and A7, which is before the person).
- K5. **A failed check does not say where.** The `detail` names the two files. A person finds the place with a validator of their own (A2).
- K6. **A document nested deeper than 127 levels is reported as a syntax error**, at the place where the 128th level opens (CR6).
- K7. **Which recursive schemas fit the stack of the check depends on the build.** In a release build the ring of 64 definitions with 127 nested arrays answers on 128 KiB; in a debug build it overflows 2 MiB. Tests run a debug build, so the cases of this task stay shallow (TC7), and a check of a deep recursive schema can pass in a released `pero` and fail in a test build.
- K8. **A jump of the wall clock can cut a check short** or let it run longer: the limit is a sleep of the daemon's clock, which follows the time of the system, as the retry wait does.
- K9. **The end sequence with a check holds its run** for the time of the check, at most ten seconds each: the ends of other attempts of that run are recorded later (CK8). Other runs are not held. A cancel of the run waits in the same way, for each attempt that has ended and is still to be checked (CC4).
- K10. A number of the result that is not a whole number of 64 bits is judged as a floating-point number, and of a member that is named twice the last counts (CR6).
- K11. What the keyword `format` asserts is what the library does by default for the draft of the schema, without its feature `idna`. A pattern is given up in two ways. One is at the match: a pattern that the pattern engine of the library gives up on while it matches counts as no match. The other is at the build: a pattern that the pattern engine refuses to build for its size, such as `^\w{200000}z0$`, makes the whole schema `NotSchema`, and the `detail` says only that the schema file is not a JSON Schema (CR7, point 4).
- K12. Until 300 builds the engine with a checker, every step with a `check` fails (CK13). No binary holds the engine before 300.

## 15. Assumptions

Each is also in `docs/open-questions.md`, under `## 205-engine-result-check`.

- A1. The check runs in a process of its own, the same executable, under a time limit (2.3). **For the person.**
- A2. A failed check reports the two files and not the keyword, the place in the result or the place in the schema (D14, D15, K5). **For the person.**
- A3. The result file is read up to 262 144 bytes and the schema file up to 65 536 bytes (D11). The bound on the schema keeps an ordinary schema cheap; it does not bound what a schema can cost (K1). **For the person.**
- A4. A check has ten seconds; the limit is a constant and no setting (D6). **For the person.**
- A5. A schema is one file: a reference to an address or to another file is refused, and only a meta-schema that the library carries can be named (D13). **For the person.**
- A6. Every fault of a check is `check_failed` and is retried like a failed command; a broken schema, a missing checker and a check that ran out of time use up the attempts (D8, K3). **For the person.**
- A7. The number of checks at once has no bound of its own (D18, BD9).
- A8. An engine without a checker fails every check (D5).
- A9. Links are followed for both files, through `open_walked` (D10).
- A10. The result file is looked at before the schema file, so of two faults the one of the result is named (CR1).
- A11. A cancel does not interrupt a check under way (D16, section 8); proposed to 204.
- A12. The stack of the thread that judges in the check process is 1 MiB (BD5); 214 may change it with a measurement. The stack bounds the recursion of a check and not its memory.
- A13. The task is split in three (section 12). The review of 205 confirmed it.
- A14. The memory of a check process is limited where the system can limit it: on Linux the process limits its own address space to 512 MiB, and on macOS there is no limit (D19, BD10, statement 10 of section 9, K2). The limit of the library on one pattern, which would hold on both systems for the one shape that was found, is not built here and is proposed as a task (2.4, section 12). **For the person.** Added in iteration 2.

## 16. Verified and not verified

Verified for this design, by running the scratch program of `notes.md`:

- Every number of 2.1, on macOS and in a Linux container, both on arm64; the debug rows on both.
- With `jsonschema` 0.67.0, no feature and a retriever that refuses: the kinds of the build errors for the ten reference forms and the five documents that are no schema which 2.1 names.
- With `serde_json` 1.0.157: the depth at which it stops and the category of that error.
- That `setrlimit` holds on Linux and is refused on macOS.
- In iteration 2, each row in a process of its own under a time limit and under a cap of the scratch program on its heap:
  - The rows of 2.1 that are marked “iteration 2”: the schemas of 2 000 patterns with a repeat count of 50 to 9 999, and the one pattern with a count of 9 999, 50 000 and 200 000, on both systems. The numbers of the review of 205, F1, came out again to the tenth of a MiB where both measured the same schema.
  - On Linux, a limit on the address space that the process sets for itself before it reads anything, at 512, 256, 128 and 64 MiB: which checks at the bounds of 6.3 pass and which end, and how a check that goes over the limit ends (signal 6 after a failed allocation). The address space of the smallest check without a limit, 206 MiB.
  - On macOS, that the same call is refused with `EINVAL` and that the schema of 442 MiB is then built as without it.
  - The deepest quadratic schema of 2.1 that is built on a stack of 1 MiB (140 levels) and the first that overflows it (145), on both systems, and the wide schema of 458 definitions.
  - The deep rows of case 31 in a debug build, on both systems: the stack each needs (TC7).
- In iteration 2, on the Mac only:
  - What case 67 rests on (TC11): a small program with `tokio` 1.55.1, the version of the lock file, starts a local task that awaits a future which never completes, returns from `block_on` with the handle of the task, and drops the runtime. The future was polled once and was dropped at the drop of the runtime, not before. The engine was not in that program.
  - The search of command case 60 over the six frozen engine targets of this tree: one line, which is no key of a workflow (section 13).
  - The limit of the library on one pattern, at 16 384, 65 536 and 262 144 bytes, in a release build, each row in a process of its own: the table of 2.1. The option was first read in the source of `jsonschema` 0.67.0.
- **The pairs of a schema text and a result text in the tables of the acceptance cases** (3, 7, 9, 26, 28, 30 to 36, 38 and 42) were judged by the scratch program, 120 pairs in one run, in the order of CR1 (the bound and the parse of the result, the bound and the parse of the schema, the build with a retriever that refuses, `is_valid`), in a debug build on a thread with a stack of 2 MiB, on the Mac. The answer, and for a text that is no JSON the fault, the line and the column, are those that the cases give. For the references of case 33 the retriever was asked and refused; for a reference to a part that the file lacks and for the `$dynamicRef` it was not asked. Not among the 120, and taken from the batches of 2.1: K1 at 20 levels in case 42, and the two schemas of 127 and 128 objects in case 31. The row of case 33 with a `file:` address was run with a path that does not exist.

Taken from design 1 and the review, not run again: the answers of `open_walked` that the cases name; the texts of the `WalkError` variants, which were read in the source.

Not verified:

- U1. The design built nothing into the engine. The review of 205 did, in a scratch copy: it added the sixth type parameter to the merged engine and compiled it, with the tests of 200, 201 and 202 unchanged. The design did not repeat that.
- U2. The design ran no case as a test. The review of 205 wrote three of them as scratch tests and judged 56 rows of the tables again; the other cases were run by nobody.
- U3. The `pero` binary was never measured with the schema library: its size, the time to start it for a check and the memory of such a process are first known in 213 and 300. The numbers of 2.1 are those of a small program.
- U4. Nothing ran on x86-64, which is what the check on GitHub runs. The sizes at which a stack overflows differ by system and by build.
- U5. The stack of 1 MiB (BD5) was measured on both systems, in a release build; the deep rows of case 31 in a debug build on both. Both on arm64 only (U4).
- U6. What the keyword `format` asserts without the feature `idna` (K11).
- U7. The memory that a check costs the daemon itself, which is said to be kilobytes by construction and was not measured, because 214 is not built.
- U8. The size of the values of `CheckError` (200 D20).
- U9. The `pero` binary under a limit on its address space. The 512 MiB of statement 10 of section 9 was measured with a program of three threads whose smallest check has 206 MiB of address space. The binary has its own base, and 214 measures it before it fixes the number.
- U10. What a schema of patterns takes beyond 1 536 MiB, the cap of the scratch program. “Between 5 and 10 GiB” in 2.1 is arithmetic from the rows below the cap and was not run.
- U11. Another limit of Linux than the one on the address space (the limit on the data segment, a control group of the service) was not tried. Neither was any way to limit the memory of one process on macOS other than `setrlimit`.
- U12. The limit of the library on one pattern (2.1) was run on the Mac only, with one shape of pattern and three limits. Not looked at: which patterns of real schemas each limit refuses; why a limit raises the cost of small patterns; the limit on the cache of a pattern, which the same option has and which counts when a pattern is matched; a pattern with lookaround, whose program the pattern engine builds itself; anything on Linux.
- U13. What a counting allocator would cost the daemon (2.4, the third answer to A14).
- U14. What the kernel and the service manager do when a check process takes all the memory of the machine, on macOS, and on Linux when the limit of statement 10 is not set: which process is ended first. The review of 205, F11, names the setting of systemd that decides it for the service; that belongs to the row 232 and was not tried.
