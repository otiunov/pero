Verdict: changes requested

# Design review 1 of 205-engine-result-check

Reviewed: `spec.md` and `test-cases.md` of design 1 (branch head f689f37), with `notes.md` and the section `## 205-engine-result-check` of `docs/open-questions.md`, against `docs/concept.md` (“Reliability”, the build plan), `CLAUDE.md`, the specifications of 200 and 201, the two design reviews of 201, the merged engine in `crates/pero-engine/src/`, `crates/pero-wrapper/src/launcher.rs` and `crates/pero-platform/`.

One finding blocks, and it is a finding about numbers and about one decision that rests on them, not about what 205 builds. The central decision is right and is confirmed by my own measurements. The interface compiles against the merged engine and the frozen targets. The cases are exact; three of them were written from their texts as scratch tests and pass against a prototype. Nothing in sections 5, 6.1 and 6.2 of the specification and nothing in the 66 cases has to change for the blocking finding.

A statement of the specification is cited as the specification cites it (“CK3”, “K1”, “statement 5 of section 9”). “The review of 201” is `tasks/201-engine-retries-check/design-review-1.md`. MiB is 1 048 576 bytes. “Mac” is macOS on arm64, “Linux” a container of `ubuntu:26.04` on arm64 with a memory limit of 3 GiB.

## Findings

### F1 (P2). The memory of a check process is stated as 28 MiB at the worst and is not bounded: a schema inside the bounds takes more than 1.5 GiB within seconds

Where: 2.1 (the tables “New” and “F2 repeated”), 2.3 (second point), 6.3 (the paragraph under the table), statement 5 of section 9, K1, K2, A3 and A12; in `docs/open-questions.md` the entries A1, A3 and A12. Against: the row of the board (“must resolve … F2 … nothing bounds how many checks peak together”), the criterion that the main session put first (the daemon is never brought down or starved by a schema), and `CLAUDE.md`, “Lightness budget”.

K1 says: “Under the bounds of 6.3 the worst that was found is 28 MiB of heap … and 21 MiB for a schema of many different patterns.” Measured for this review, with the pinned library, built as CR7 says, on a thread with a stack of 1 MiB, each row in a process of its own:

| Schema, inside the bound of 65 536 bytes | Mac | Linux |
| --- | --- | --- |
| `{"allOf":[…]}` of 2 000 members `{"pattern":"^\\w{500}z<k>$"}`, 58 901 bytes | 121.6 MiB of heap, 133 MiB RSS, 0.13 s | 121.6 MiB, 163 MiB RSS, 0.22 s |
| The same with `{2000}`, 60 901 bytes | 442.3 MiB of heap, 456 MiB RSS, 0.43 s | 442.3 MiB, 577 MiB RSS, 0.78 s |
| The same with `{5000}` | the heap cap of my probe, 1 024 MiB, is reached after 1.0 s (RSS 1 091 MiB) | after 1.9 s (RSS 1 324 MiB) |
| The same with `{9999}` | the cap of 1 536 MiB is reached after 1.5 s (RSS 1 600 MiB) | after 2.9 s (RSS 1 982 MiB) |
| One pattern `^\w{50000}z0$`, 40 bytes | 12.8 MiB at the peak, 5.6 MiB kept | the same |
| One pattern `^\w{200000}z0$` | refused by the pattern engine: the build error is `NotSchema` | the same |

No ceiling was seen. One pattern is held to about ten megabytes by the pattern engine, and a schema of 64 KiB holds two thousand of them, so the arithmetic allows several GiB inside the ten seconds of BD4; that was not run. The build needs no recursion, so the stack of statement 5 does not bound it, and the reason given there and in A12 for 1 MiB (“keeps the costliest deep build at 21 MiB”) does not hold as a bound on memory. The other numbers of K1 stand: the wide shape at 458 definitions (65 441 bytes) takes 28.0 MiB of heap and 46 to 48 MiB RSS, and of the quadratic build a stack of 1 MiB takes 140 levels, with 23.2 MiB of heap, and overflows at 150, on both systems.

What follows from it:

1. K1, 6.3, 2.3 and the entries A1 and A3 for the person state a worst case that is low by a factor of fifty and more. The person would decide A1, A2 and A3 on it, and the designer of 214 would read it as the reason why the child needs no limit.
2. The answer to F2 of the review of 201 has two halves. The first holds and is the important one: the daemon holds nothing of a check. The second, “a small peak, and the step permits bound how many”, does not: the peak of one check is not small for every schema inside the bounds, and until 211 fills the gate nothing bounds the number of checks but the number of runs.
3. K2 (“no limit of the operating system … not proposed”) was decided on the wrong number and is not among the entries for the person. Section 9 binds 214 with nine statements and none is about memory.

A limit exists where the system has one. On Linux, with `setrlimit(RLIMIT_AS)` at 512 MiB set by the process itself before it works: a small check passes (10.3 MiB RSS); the schema with `{5000}` ends with signal 6 after 0.58 s at 443 MiB RSS; K1 at 20 levels under `validate` ends after 0.36 s; the quadratic build of 660 levels ends after 1.34 s. Each is an end without an answer, which statement 8 already turns into `check_failed`. On the Mac `setrlimit(RLIMIT_AS)` answers `EINVAL`, as the design says, and the same check takes its 442 MiB.

What resolves it: (a) the numbers are corrected wherever they stand, with the pattern shape in 2.1; (b) section 9 says what 214 is bound to for the memory of the child: a limit where the system has one, which needs a small function of `pero-platform` and so a row of its own, or expressly none, with the true reason (the schema file lies under the working directory of the step and the result is written by its command, so whoever can make a check costly can already run any command as the same user; the daemon holds none of it; the time limit ends it); (c) the choice is put before the person as an entry of its own. My default is in “For the person”, entry 2. The constants, the interface, the statements CK and CR and the cases need no change for this.

### P3 findings, for the backlog

They do not block. Design 2 may take them along; the ones that concern other rows are also in the texts for the board.

- **F2 (P3). The guard of 300 no longer guards.** Section 9, “300”, and section 12; D5. The row of 300 holds, from design review 2 of 201, “one end-to-end run whose step exits 0 with a failing `check`, expected `failed` with `check_failed`, so that an assembly without 205 cannot be green”. With `NoChecker` an assembly without `with_checker` gives exactly that. 300 needs a run whose check passes, expected `success`, and a failing one whose `detail` names the two files. The specification should say so where it speaks of 300; the text for the board below does.
- **F3 (P3). Four statements that section 9, “214”, does not make.** (1) The child inherits no descriptor but its three standard streams, and no other process that the daemon starts, a wrapper among them, holds the write end of the input of the child: statement 6 and RS4 rest on it. It holds by default (see “The protocol” below), but it is not said and no case of 10.5 shows it with a live wrapper. (2) A write to a child that has already ended is an error of the checker; it must never become a signal that ends the daemon, whatever 300 decides for the quiet end of client commands (166, section 8). (3) The request names its format, so that the child of an executable that was replaced under a running daemon answers an error that says so, and not a line that the daemon cannot read. (4) “Killed and reaped” in statement 7: the child is killed at the drop and reaped a moment later by the runtime (2 to 3 ms in my probe), so a case that looks for a check process after a drop has to poll under its watchdog.
- **F4 (P3). CK14 has a reading case only** (case 57). A test can hold a check with the scripted checker, drop the runtime and count the drop, as the fixture of TC4 already counts drops. 200 Z6; the checklist of the role (“the test cases cover every behaviour statement”).
- **F5 (P3). The deepest row of the acceptance tables has a margin of less than three on the stack of a test thread.** TC7, case 31 (the schema of 127 objects, one in the other), section 16, U4. In a debug build that row needs between 640 and 768 KiB of stack, on the Mac and on Linux alike; every other row that I ran passes on 256 KiB on the Mac and on 512 KiB on Linux. A test thread has 2 MiB. Nothing ran on x86-64, which is what the required check runs, and an overflow there would end the whole frozen target. TC7 could let the acceptance test author run the two deep schema rows of case 31 on a thread of their own with a larger stack.
- **F6 (P3). Three numbers of 2.1.** “n = 135 … is the last that fits a stack of 1 MiB”: 140 levels build on 1 MiB on both systems, 150 overflow. The example for 28 MiB, “n = 460: 65 729 bytes”, is 193 bytes over the bound of D11 and is answered `TooLarge`; 458 definitions, 65 441 bytes, give the same 28.0 MiB. Statement 5 of section 9 repeats the first number.
- **F7 (P3). CC1 and CC4 speak of one end sequence.** Section 8; K9. When several attempts of a run have ended, each is checked before `cancelled` is written (CC3 and 200 C7), so the write of `cancelled` is held back by up to the time limit for each of them, not “at most `CHECK_TIME_LIMIT` and one write”. The sentence for 204 should say it.
- **F8 (P3). The search for a `check` covers six folders.** Section 13, TC10, command case 60. 203 is freezing targets while this task is designed. Whichever of the two is published second has to run the search of 201 case 46 over the targets of the other; case 60 should name every engine target that main holds at that moment.
- **F9 (P3). One of the two unit tests of case 33 of 201 does not fail, it hangs.** Section 13, TC9, case 44. Against the prototype `case_33_a_failed_attempt_of_a_step_with_a_check_is_retried` fails and `case_33_a_step_with_a_check_succeeds_unchecked` never ends: the step waits for a retry on a clock that nobody moves. Section 13 speaks of “the unit test … that holds case 33”; the developer replaces both in the first change, and until then only the time limit of TC9 ends a run.
- **F10 (P3). K11 names one of two ways in which a pattern is given up.** CR7, K11. A pattern that the pattern engine refuses to build for its size, such as `^\w{200000}$`, makes the whole schema `NotSchema` with the text “is not a JSON Schema”. Say it in K11.
- **F11 (P3, for the row 232 or the backlog).** As far as I know the default of systemd (`OOMPolicy=stop`) stops a whole service when the kernel ends one of its processes for lack of memory; that would hold for the command of a step as for a check process. The task that writes the unit should decide it. Not run here.

## Rulings on the points of the main session

**1. The central decision (A1): confirmed, and forced by the first criterion.** My repeats, Mac and Linux:

| Shape | Call | Mac | Linux |
| --- | --- | --- | --- |
| The tree of the review of 201, 16 nodes (schema 314 bytes, result 327 bytes) | `validate` | 161 ms, 238.2 MiB of heap, 271 MiB RSS | 155 ms, 238.2 MiB, 270 MiB RSS |
| The same | `is_valid` | 6 µs, 0.33 MiB | 5 µs, 0.33 MiB |
| 20 nested `anyOf` with the same reference twice, 1 307 bytes | `validate` | the cap of 600 MiB is reached after 0.43 s | after 0.47 s |
| The ring of 64 definitions with 127 nested arrays | `validate`, stack 2 MiB | signal 6 | signal 6 |
| The same | `is_valid`, stack 128 KiB | answers | answers |
| **A ring of `allOf` on one value**, n definitions | `is_valid` | n = 10: 7.1 ms. n = 12: 112 ms. n = 14: 1.77 s. n = 18 (1 153 bytes) and n = 30 (1 921 bytes): no answer in 12 s, heap 0.35 MiB | 6.4 ms, 112 ms, 1.75 s, and no answer in 12 s |
| The same with `oneOf` and `not` | `is_valid` | n = 14: 2.23 s. n = 18: no answer in 12 s | 2.22 s; no answer in 12 s |
| **The doubled ring**, 64 definitions with 127 nested arrays (4 152 bytes in my text) | `is_valid` | signal 6 on a stack of 1 MiB and of 2 MiB; answers on 8 MiB in 0.6 ms | the same; 1.2 ms |
| The same, 200 definitions | `is_valid`, stack 1 MiB | signal 6 | signal 6 |
| The quadratic build, 660 levels, 63 750 bytes | build, stack 8 MiB | 527.5 MiB of heap, 629 MiB RSS, 1.7 s | 527.5 MiB, 557 MiB RSS, 2.2 s |
| A process that makes one small check and ends | | 7.0 to 7.5 ms (7.9 ms for an empty one in the same run), 5.4 MiB RSS | 1.08 ms (0.43 ms empty), 10.5 MiB RSS |

So `is_valid` is not bounded in time or in stack, with schemas of one to four kilobytes. I looked for a bounded way inside the daemon and found none: a thread that spins cannot be ended, and it would spin in the daemon at full load for good; a stack overflow aborts the process and cannot be caught, and the open attempt would make the next daemon abort again; a stack large enough for every ring inside the bounds does not help against the ring that never ends; a pass over the schema that refuses the dangerous shapes would have to be right for every keyword and draft of the library and would again be “bounded in every shape measured, not proven”; a fork inside the daemon is not safe in a process with threads. Judging in the wrapper is a real alternative and the design weighs it fairly (2.2, 2.4): it needs a contract change, a second duty for the wrapper, and a check that ends the wrapper loses the attempt.

It is compatible with the concept and with “one binary, no extra service”: the concept does not say where the check runs; the process is the same executable, started for one check and gone after milliseconds, as the wrapper is built. It adds one hidden command and nothing that stays.

It stays a question for the person as a confirmation. No answer is needed before 205 is developed, because another answer changes only what stands behind the seam (2.4); an answer is wanted before 214 is developed.

**2. The split: confirmed.** `NoChecker` fails closed, and that is the right default (D5). The state in between is safe on main: no workflow of the six frozen engine targets and no file of the harness has a `check` (searched); the embedded workflow of `ops_system_space` has none; the other targets that hold `check:` texts parse or validate and drive no engine; `crates/pero` does not depend on `pero-engine`, so no binary holds an engine. The three frozen in-process targets pass unchanged against the prototype (point 3). The cut is right: `check_result` and everything the engine does with a verdict are testable in the test process, and 205 alone is one pull request of the size of 201. 214 belongs into `pero-engine` because a test cannot link the binary crate, and it can be tested without the `pero` binary: the checker takes the path of an executable, so a stand-in program can answer, flood, stay silent or end (my probe does exactly this). 213 is another crate and so another task, as 233 and 166 were. The path to 300 grows by two tasks; 300 waits for 203, 212, 222 and others that are further away, so the chain 205, 214, 213 is not the longest one. The texts are in “For the board”. F2 above is the one thing the split loses if the row of 300 is not changed.

**3. The sixth type parameter: it compiles, and `Engine::new` keeps its signature.** Built in a scratch copy of the tree at f689f37 (`target/dr1-205/copy`, not tracked): a module with section 5.2 and 5.3 as written, and

```rust
pub struct Engine<S, P, L, G = Unlimited, H = NoHistory, C = NoChecker> { /* … */ checker: Rc<C> }

impl<S, P, L> Engine<S, P, L, Unlimited, NoHistory, NoChecker> {
    pub fn new(/* the same six arguments */) -> Engine<S, P, L, Unlimited, NoHistory, NoChecker>;
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C> where /* … */ C: ResultChecker + 'static {
    pub fn with_checker<C2: ResultChecker + 'static>(self, checker: Rc<C2>) -> Engine<S, P, L, G, H, C2>;
}

// in the end sequence, between the read of the result and the one write
let mut sleep = self.engine.clock.sleep(CHECK_TIME_LIMIT);
let mut asked = std::pin::pin!(self.engine.checker.check(&request));
let answer = std::future::poll_fn(|context| {
    if let Poll::Ready(answer) = asked.as_mut().poll(context) {
        return Poll::Ready(Some(answer));
    }
    if sleep.as_mut().poll(context).is_ready() {
        return Poll::Ready(None);
    }
    Poll::Pending
})
.await;
```

- `cargo build -p pero-engine` and `cargo clippy -p pero-engine --all-targets -- -D warnings` are clean with the lints of the workspace; no feature of `tokio` was added.
- The seven acceptance targets that name `Engine` compile unchanged: `engine_core`, `engine_core_real`, `engine_retries`, `engine_retries_real`, `engine_hooks`, `engine_hooks_real`, `ops_system_space`. Run: `engine_core` 72 passed, `engine_hooks` 64 passed, `engine_retries` 27 passed.
- The unit tests of the crate: 75 of the 77 merged tests pass; the two of case 33 of 201 are F9.
- Three scratch tests written from the texts of the cases 14 and 44, 2 and 5, 16 to 19, with a judging, a holding and no checker, pass on the Mac and on Linux: `the result check could not be made: this engine has no result checker`; the mismatch line with both paths; the deadline of a held check at T0 + 15 s; `retry_at` at T0 + 35 s also when the check ran out of time at T0 + 15 s; the end of the other step of the run not recorded while the check is held; one drop; an answer that is there at the limit stands.

**4. The protocol of section 9: sound; four statements short (F3).** Tried with a probe that starts a child as 214 would (`tokio::process`, a cleared environment, pipes for input and output, standard error to nothing, `kill_on_drop`, one bounded line read under a limit), on both systems:

| The child | What the parent sees |
| --- | --- |
| answers | the line, after 6.8 ms on the Mac and 0.5 ms on Linux |
| spins and answers nothing | the limit; after the drop the child is gone within 2 to 3 ms |
| never reads its input and sleeps | the limit; killed at the drop in the same way |
| writes without end | the read stops at the bound; an error; killed at the drop |
| ends with a code, or overflows its stack | the end of the output with no line, after 1 to 14 ms; an error |
| its parent ends at once, the child spins and watches its input | the child is gone 5 to 13 ms after the parent, also while a sibling that the parent started afterwards lives on |
| its parent ends at once, the child never reads its input | the child is still there after 8 s |

The last row is the limit of statement 6: it holds for a child that watches its input, which is 214's own code, and for no other. A child that is stopped or stuck before it reads is ended by the daemon at the time limit, and by nobody when the daemon is gone. That is acceptable: such a child computes nothing and holds no lock. “Killed when the check is dropped” does not touch the rule that steps survive a restart: a check is no step, it runs no command of a user, it writes nothing, and it is made again from the files (RS2). A zombie lasts until the runtime reaps it, a moment after the drop. Nothing secret is in the arguments: the arguments are the name of the command and nothing of the request.

**5. Bounds and the lightness budget.** The daemon: kilobytes for a check, nothing at rest, and no code of the library ever runs in it; the budget of an idle daemon is not touched. That part of the design holds. What a check costs in the child, and how many there are: F1. The step permits do bound the checks, because the permit is dropped after the one write (confirmed in the merged code and in the prototype); before 211 the gate admits everything, so until then the bound is one check per run and nothing across runs, exactly as for steps. A child of 528 MiB, and by F1 of more than 1.5 GiB, for up to ten seconds is tolerable on a machine whose step commands may take the same, but not as something the design calls 28 MiB. My default: on Linux the check process limits its own address space before it reads its input, through a function of `pero-platform`; on macOS there is no limit, and the specification says so.

**6. Secrets and the report (A2): sound.** No member of `CheckError` can hold content of either file: the paths are built from the two folders and the texts of the workflow; of `serde_json` only the category, the line and the column are read; of the library only the kind of a build error; the text of a `WalkError` names paths and a user id. The engine reads neither file. In 214 the standard error of the child is discarded and its answer line passes the rule for control characters and the cut again. The cases 9 and 36 plant a token in values, member names, a schema text and the address of a reference and search every document. “No keyword” is the right default: the concept asks that a failed check fails the step, and the contract that the `detail` says “which check failed”; both are met. The call that names a keyword costs 238 MiB for a natural recursive schema with a fault sixteen levels down, and doubles with every level.

**7. The place and the retry: right.** Between E2 and E3, only for an attempt that exited with 0 without a `stop`; one write; `retry_at` from `ended_at`, also when the check took its ten seconds (run as a scratch test). Retrying a schema that cannot work (A6) wastes attempts and runs a command again that had succeeded, and it is still the simplest rule that the concept allows: the other choice needs a second reason in the contract. It is rightly before the person. NC1 and NC2 of 201 are replaced by CK1 to CK14; unit case 33 by case 44 (F9), the reading cases 34 and 38 of 201 and 38 of 202 by 52 and 53. No frozen test has a `check`: searched, and the three in-process targets pass.

**8. To 204 and to 203: sound.** CC1 to CC4 follow from 200 C9, C3, C4 and C7 and from CK8; CC5 and CC6 are rightly proposals; F7 is a wording. RS1 is the approved rule of 203 (a watched attempt ends through the end sequence of 200 5.7) applied to the check. RS3 is true as written: the process of the daemon never judges (CK13), so no check can end a daemon at any start, and a closed attempt is not checked again. RS4 rests on statement 6 and on F3 (1). I could not read the specification of 203; this is judged against its rule as the main session gave it.

**9. The network: enough.** `cargo tree --workspace -e features -i jsonschema --locked --offline` on this branch shows the library with no feature; `Cargo.lock` holds no package `reqwest`, `ureq`, `hyper-tls` or `rustls`. In my probe the retriever was asked once and refused for an `https:` address, another file, a `file:` address, a `urn:`, an unknown `$schema` and a sibling of an `$id`; it was not asked for a part that the file lacks or for the `$dynamicRef`; the two meta-schema addresses were answered from the library. The designer is right that an acceptance row cannot tell a refused request from a failed connection, and the cases 33 (the other file exists and holds `true`), 49, 53 and 62 hold it between them.

**10. The test cases: writable from the specification, and none waits for real time.** Every held check ends by a move of the `ManualClock` or at `within`. CK1 to CK13 each have an acceptance case; CK14 has a reading case only (F4). The hostile shapes are cases on both sides: here with the scripted checker (15, 16, 18, 21, 24), in 213 with the real documents (10.5). Between the two tasks three things would be lost without the texts below: the guard of 300 (F2), a live wrapper beside the child whose parent is gone (F3), and a document that costs memory (F1). The rows of the tables that I judged in a debug build, 56 of them with every row of case 31 and case 42, give the answer of their case on a stack of 2 MiB and of 1 MiB on both systems; F5 is the margin below that.

**11. The entries for the person.** Each default is the simplest that does not contradict the concept, with the correction of F1 to the reasons of A1 and A3. None has to be answered before 205 is developed. See below.

## For the board

The split is confirmed and does not depend on F1. Each text is one line. The line of 214 on memory is to be confirmed or changed by design review 2, when design 2 has answered F1.

The new scope of the row 205:

“Narrowed by its design 1 and by 205 design review 1. The side of the engine of the result check of a step, in `pero-engine`: the function `check_result` (the file that `check.file` names under the output folder of the step against the JSON Schema that `check.schema` names under the working directory of the attempt; bounded in size and nesting; judged with `is_valid` only; a schema is one file, and no request for another document is answered); the seam `ResultChecker` with its request and its verdict, the default `NoChecker`, which fails every check, and `Engine::with_checker` as a sixth type parameter with a default; and the check in the end sequence between E2 and E3 of 200, only for an attempt that exited with 0, under a time limit on the clock of the engine, with the reason `check_failed`, which 201 RT2 retries. It replaces NC1 and NC2 of 201 by CK1 to CK14 and says what binds 204 and 203. The engine never judges in its own process, which resolves F1 of 201 design review 1; the process that judges is 214, and its command in the binary is 213. Tested in the test process only, with stand-in checkers. Depends on 201 and 202, both merged. 214 depends on it.”

The row 214:

“214-engine-check-process. Run engine, crate `pero-engine`. Split from 205 by its design and confirmed by 205 design review 1. The process that makes a result check for the daemon: a `ResultChecker` that starts the own executable of the daemon for one check, and the `clap` arguments type and the function of the hidden command, both ends in one crate with what passes between them private to it, as `pero-wrapper` owns the wrapper. Bound by the nine statements of section 9 of the 205 specification: the request as one line on standard input and nothing of it in the arguments; an empty environment; standard error discarded; one answer line of which the daemon reads a bounded number of bytes; the check on a thread of its own with a stack of 1 MiB; the child ends when its input closes and is killed when the check is dropped; every end without an answer is an error of the checker, so the attempt is `check_failed` and never `lost`; `check_result` has no other caller. It amends 200 Y1 and the `tokio` features of section 10 of 200 and says so. From 205 design review 1, each to be answered by its design: (1) the memory of the child is bounded neither by the size bounds nor by the stack: a schema of 60 901 bytes with 2 000 patterns took 442 MiB in under a second and went past 1.5 GiB within three seconds, on macOS and on Linux; its design says what limits the child; the default of the reviewer is an address space limit that the child sets for itself on Linux through a function of `pero-platform`, a task of that crate that is opened when the design asks (measured: at 512 MiB a small check passes and the costly ones end without an answer), and none on macOS, where `setrlimit` refuses it; the choice is a question for the person. (2) It states and tests that the child inherits no descriptor but its three standard streams and that no other process that the daemon starts, a wrapper among them, holds the write end of the input of the child. (3) A write to a child that has already ended is an error of the checker and never a signal that ends the daemon. (4) The request names its format, so that a child of an executable that was replaced under a running daemon answers an error that says so. (5) Its own tests need no `pero` binary: the checker is given the path of a stand-in program that answers, floods, stays silent, ends without an answer or outlives the limit, and the function of the command is called in the test process. Depends on 205. 213 depends on it.”

The row 213:

“213-engine-wire-check. Assembly, crate `pero`, with one helper file of the acceptance harness. Split from 205 by its design and confirmed by 205 design review 1. The hidden command of the result check in `crates/pero/src/main.rs`, with its line in `reads_config`; a helper of the harness in a file of its own that gives a test the checker of 214 for the `pero` binary of its sandbox; and the acceptance target with a real wrapper and a real check process, with the cases of section 10.5 of the 205 specification: the ring that overflows the stack of the child (`check_failed`, the engine and the test process live, the next attempt and the next run are driven); the check that never answers and ends at the time limit on the clock of the test, with no real time measured; the child whose parent is gone; and the two ordinary cases, a check that fails and then passes on the next attempt, and a command that writes no result file. From 205 design review 1: the case of the child whose parent is gone runs while a wrapper that the same parent started is still alive; a case that looks for a check process after a drop polls until none is left, under the watchdog, because the child is killed at the drop and reaped a moment later; and one case with a schema that costs memory, as the design of 214 decides its limit. It measures the `pero` binary with the schema library for the first time: its size, and the time and the resident size of one check process, on macOS and on Linux. Depends on 214. 300 depends on it.”

Added to the row 300, and in its list of dependencies 205 is replaced by 213:

“From 205 design review 1: it depends on 213 where it named 205. It builds the engine with `with_checker` and the checker of 214, which it gives the path of its own executable. The guard of 201 design review 2 no longer guards, because an engine without a checker also answers `check_failed`. In its place 300 owes two end-to-end runs under a daemon of a sandbox: a step that exits 0 with a result that matches its schema, expected `success`, and one with a result that does not match, expected `failed` with `check_failed` and the detail that names the result file and the schema file; so an assembly without `with_checker` cannot be green. The note of 201 design review 1 on the lightness tests changes: the daemon never runs the schema library, so its memory after a run with a check is measured to be what it was before it, and the size of the binary with the library and the cost of one check process are measured too.”

Added to the row 204:

“From 205 design review 1: section 8 of the 205 specification. CC1 to CC4 bind: the cancel request is recorded at once and acted on after the end sequence with the check has written its attempt; nothing is stopped for a check; the answer of the check stands, and a step with a `check` is never `success` without the answer passed; an end sequence that is under way holds back the write of `cancelled` until its own write. CC5 and CC6 are proposals that the design of 204 confirms or changes: a check under way is not dropped at a cancel, and an attempt whose check failed after the request is written `failed` and not as waiting. Its design says how long `cancelled` is held back when several attempts of the run have ended and each is still to be checked: up to the time limit of a check for each of them.”

Added to the row 203:

“From 205 design review 1: section 7 of the 205 specification, RS1 to RS5. An open attempt whose result a later daemon finds is ended through the end sequence, so its check is made there, by the checker of that daemon, from the state of the step and the workflow of the run, with a time limit of its own, and the verdict is that of the later moment. No daemon judges in its own process, so no check can end a daemon at a start, and a closed attempt is never checked again. A daemon that adopts runs makes at most one check per run at once; whether an adopted attempt holds a step permit while its end is recorded is said by 203 and 211. Whichever of 203, with 207 and 208, and 205 is published second shows by the search of 201 case 46 that no frozen target of the other drives a workflow with a `check`.”

Added to the row 211:

“From 205 design review 1: a result check runs while its attempt holds its step permit (205 CK11), so a pool or a global limit counts the check as part of its step and no permit is asked for a check. Until 211 fills the gate nothing bounds how many checks run at once but the number of runs, one check for each.”

A note for the row 232, or for the backlog if 232 is merged:

“From 205 design review 1, not verified: as far as the reviewer knows, systemd by default stops a whole service when the kernel ends one of its processes for lack of memory (`OOMPolicy`); that would hold for the command of a step as for a check process. The design of the unit decides it.”

## For the person

None of these has to be answered before 205 is developed. Entries 1 and 2 are wanted before 214 is developed. Entries 4, 5 and 6 are pinned in frozen acceptance tests, so an answer that differs from the default costs a reviewed test change afterwards.

1. **Where does the result check run? (A1)** Default: in a process of its own, the same executable, for one check, under a time limit. Confirmed by this review: the cheapest call of the library does not end for a schema of 1 153 bytes and ends the process for one of about 4 KiB, and neither can be contained inside the daemon. Another answer changes 214 and 213 and leaves 205 as it is: “in the daemon” makes the daemon as safe as every schema that any workflow author writes; “in the wrapper” is four tasks, one of them on the contracts.
2. **Is the memory of a check process limited? (new, from F1)** The design: no. Measured: a schema of 61 KiB can take 442 MiB in under a second and more than 1.5 GiB within three; an ordinary check takes under 20 MiB. Default of the reviewer: on Linux the check process limits its own address space before it reads anything, and a check that hits the limit is a failed check; on macOS the system offers no such limit and there is none. The other choice is no limit on either system, on the ground that the author of a schema is the author of the command of the step, which may take any memory. A “yes” adds one small task of `pero-platform` and one statement to 214; nothing in 205 changes.
3. **What does the state say when a check fails? (A2)** Default: which result file does not match which schema file, or why a file cannot be used; no keyword and no place. Naming the keyword needs the call that takes hundreds of MiB for a natural recursive schema, so it needs the limit of entry 2 first and stays off on macOS. Another answer changes 214.
4. **How much does a check read? (A3)** Default: 262 144 bytes of the result and 65 536 bytes of the schema. The reason in the entry has to be read with F1: the bound on the schema keeps an ordinary schema cheap (3.5 MiB at 64 KiB against 13 MiB at 256 KiB); it does not bound what a schema can cost. Another answer changes two constants and the frozen cases 3, 28, 30 and 40.
5. **Has the check a time limit? (A4)** Default: ten seconds, a constant. Another constant changes the frozen cases 16 to 21 and 40; a setting is a task of the configuration or of the contracts.
6. **May a schema refer to another document? (A5)** Default: only to parts of its own file, and to a meta-schema that the library carries. Following files under the working directory would change CR7 and the frozen case 33, and the bound of entry 4 would have to hold for the sum.
7. **Is a schema that cannot be used a failed check, and is it retried? (A6)** Default: yes to both. Not retrying a fault of the schema needs a second reason in the contract, or a kind in the verdict that the engine reads; it can be added later without touching what 205 builds.

## What was built and run

All of it in `target/dr1-205/` of the worktree, which is not tracked; no tracked file but this review changed.

- A scratch copy of the tree at f689f37 with one more member, a probe program (the pinned `jsonschema` 0.67.0 with no feature, a counting allocator with a cap, a watchdog, every measurement in a process of its own on a thread with a named stack), and the prototype of point 3 in `crates/pero-engine` of the copy.
- On the Mac: the probe in a release and in a debug build; four batches (the shapes of F1 of the review of 201 and of 2.1; the memory shapes; patterns; the process and its protocol); 56 rows of the acceptance tables in a debug build at stacks from 128 KiB to 2 MiB; one run with `RLIMIT_AS` asked for. The prototype: build, clippy for `pero-engine` with all targets, the seven targets compiled, three of them run, the unit tests of the crate with three scratch tests.
- On Linux: one container run, under a memory limit of 3 GiB, as an ordinary user under a time limit: the same batches in both builds, four rows under `RLIMIT_AS` of 512 MiB, and the three scratch tests of the prototype.
- In the worktree itself: `cargo tree` for the features of `jsonschema`, and searches.
- The builds ran offline. On the Mac they ran without `--locked`, because the copy has one more member and `pero-engine` two more dependencies; in the container they ran with `--locked` against the lock file that the copy then had. The only use of the network was the package manager at the setup of the container.

## What nobody has verified

- Anything on x86-64 (U4), which is what the required check on GitHub runs: the stack margins of F5 above all.
- The `pero` binary with the schema library: its size, the time and the memory of a check process (U3). My numbers, like those of the design, are of a small program.
- That the prototype is what the developer will write. It shows that the shape compiles and that the cases can be met; it is not reviewed code. The three `_real` targets were compiled against it and not run; the whole acceptance crate and `scripts/check.sh` were not run on it.
- What the kernel or a service manager does when a check process takes all memory: no run was made to exhaust the container, and F11 is from memory.
- How much a schema of patterns takes beyond the caps of my probe (1 024 and 1 536 MiB).
- The specification of 203: not in this worktree; point 8 is judged against its rule as given.
- What the keyword `format` asserts without the feature `idna` (U6), and the size of the values of `CheckError` (U8): not looked at.
