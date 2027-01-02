Verdict: approved

# 174-api-answer-cut-flaky: design review 1

Design iteration 1, reviewed at the head `cbf9c61` of the task branch, one commit on main `bffecbd`. Read: `spec.md`, `test-cases.md`, `frozen-change.diff` (git blob `c7c2a4fd50fe23d14b48cda24ceb2b5505b4e64f`, 87 lines), `notes.md` and the section `## 174-api-answer-cut-flaky` of `docs/open-questions.md`. Read beside them: T4, R4 and N6 of `tasks/150-api-server/spec.md` and T4 and N4 of `tasks/160-dashboard-ui-command/spec.md` in their own words, the rows 51, and 41 and 87, of their test cases, finding 10 of `tasks/160-dashboard-ui-command/code-review-2.md`, the two servers, the clocks, the two frozen files and what they call in the harness. The concept has no statement on a time limit of an answer; the rule is T4.

No P0, P1 or P2 finding is open. Four P3 findings follow. None needs another design pass: where one touches a text for the board, the corrected text is in “Rows for the board”, and the main session copies from there and not from section 12 of the specification.

In short, for the main session:

- The cause is proved by runs, mine as well as the designer’s, and the numbers leave no room for a second one.
- The product meets T4. No product change, no P1. A1 stays a question for the person; if the person rules for the letter, that is a backlog task (P3), not a fault of this task.
- The change of the two frozen cases stands exactly as `frozen-change.diff` has it.
- The process of section 10 is sound: no developer; the acceptance test author applies the diff and runs `scripts/check.sh` before code review.
- The port failures of section 8.4 are not a fault of `pero ui` and need no task: they came only after the system’s table of closed connections was full, and the same error then met a plain listener of the test itself, with no line of Pero in the call. Case 03 of `api_server` is a flaky test of its own (NEW-1).

## Findings

1. **P3. The cause that the specification gives for the port failures is not the cause, and the entry for the person about a fault of the product is answered: it is none.** Specification 8.4 (way 3 and “What follows”), 12 (R5), and `docs/open-questions.md`, “For the person, perhaps a fault of the product”; `CLAUDE.md`, “Tests” (a failure that comes from merged code gets a top-priority fix task) and “Source of truth” (what is not known is recorded, not invented). The specification says that Linux can give the same port to two sockets that ask at the same moment, that a person who starts two `pero ui` at once may meet it, and that a single run of the target may fail in the ways 2 to 4. My runs (point 5) show otherwise for the ways 1 to 3: 800 000 listeners on port 0, opened by 8 threads at once, had no failure; all 38 failures of other cases in a series of 1 200 runs came after the system’s table of closed connections had overflowed, none in the first 320 runs of that series and none in 40 runs one at a time; and in three of the 38 the error `Address already in use` met the case’s own listener of the standard library on port 0, before any line of Pero ran. The specification marks its causes as read and not proven, so this is no flaw of the design’s honesty; what resolves it is the note and the rows below, which replace R5, and no product task.
2. **P3. R1 names a form that a test of the assembled binary cannot use.** Specification 12 (R1); N6 of 150; `CLAUDE.md`, the design rule on settings. R1 tells 300 to use “a server with a limit of one open connection”, with case 51 as the form. The daemon has no setting for that limit: neither `crates/pero` nor `crates/pero-config` names `max_connections`, so a real daemon serves with the default of 64. The corrected text is below.
3. **P3. “A pass ends after 128 writes at the latest” is given as what bounds the product after the time has passed; it bounds calls, not bytes, and the budget never came into play.** Specification 3.2, 3.5 (first reason) and 13 (A1), and A1 in `docs/open-questions.md`; T4 of 150; `CLAUDE.md`, “Async runtime”. Counted in a scratch copy of `pero ui` on macOS, in 300 rounds of the order of main: the 124 connections that carried 3 000 000 bytes or more made 1 to 7 write calls each, and one call carried up to 16 777 585 bytes, the whole answer, while its client read. For case 51 on macOS the most that `x` read in the order of main was 32 768 bytes in 2 000 rounds, far below 128 × 8 192. The conclusion of A1 stands, with a better reason: a pass writes on only for as long as the client takes the bytes as fast as the server writes them; at the first write that has to wait the sleep is looked at. The text of the row for 300 below uses that reason. No change of the specification is needed for the approval.
4. **P3. Test case 12 points to “9.2, row 5”; the check of the pull request is row 6.** `test-cases.md`, case 12; specification 9.2; `CLAUDE.md`, “Tests” (the check on Linux is the required one). A slip of a number; the publish session reads row 6.

## Ruling on the change of the frozen tests

Ruling: the change stands

The lines that stand are those of `tasks/174-api-answer-cut-flaky/frozen-change.diff` at commit `cbf9c61`, and no other line under `tests/acceptance/`. `git apply --numstat` counts 17 added and 3 removed in `tests/acceptance/tests/api_server/time_limits.rs` and 12 added and 5 removed in `tests/acceptance/tests/dashboard_ui/time_limits.rs`. Word for word:

```diff
--- a/tests/acceptance/tests/api_server/time_limits.rs
+++ b/tests/acceptance/tests/api_server/time_limits.rs
@@ -77,24 +77,38 @@ fn case_47_an_idle_server_and_a_running_command_hold_no_sleep() {
 #[test]
 fn case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
     let limits = Limits {
+        max_connections: 1,
         answer_timeout: secs(20),
         ..Limits::default()
     };
     let (sb, clock, script, _served) = serve_with(limits);
     let mut x = Raw::connect(sb.socket());
     x.send(&status_request(b"big"));
-    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20).
+    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20). The case
+    // rests on one fact of the system: a Unix socket whose peer reads nothing takes less than
+    // the 4 MiB of the answer. Where that does not hold, the connection ends: this wait does
+    // not end, or the whole answer is read below, and the case fails; it cannot pass. The
+    // fact was measured on macOS and on Linux (174-api-answer-cut-flaky, section 4).
     wait_for("the sleep of the answer, until T(20)", || {
         (clock.next_deadline() == Some(t(20))).then_some(())
     });
+    // The answer is ready, so the call of the script has returned.
+    let finished = script.finished();
 
     clock.advance(secs(20));
+    // Still nothing is read of `x`: a test that reads here lets the server write on before
+    // it has looked at its clock, and the whole answer can arrive (174-api-answer-cut-flaky,
+    // section 3). The limit is one open connection, so the request of `g` is accepted only
+    // when the connection of `x` is no longer open (N6): the answer of `g` shows that the
+    // server has closed the connection of `x`, and what `x` then reads is what the socket
+    // took while nobody read.
+    let g = get(&sb, b"{}");
     let bytes = x.rest();
 
+    assert_eq!(finished, 1);
+    assert_ok_empty(&g);
     // The answer was cut: its body alone has `BIG_BYTES` bytes.
     assert!(bytes.len() < BIG_BYTES, "{} bytes", bytes.len());
-    assert_eq!(script.finished(), 1);
-    assert_ok_empty(&get(&sb, b"{}"));
 }
 
 #[test]
--- a/tests/acceptance/tests/dashboard_ui/time_limits.rs
+++ b/tests/acceptance/tests/dashboard_ui/time_limits.rs
@@ -90,6 +90,7 @@ fn case_40_a_forward_holds_no_sleep_and_has_no_time_limit() {
 #[test]
 fn case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
     let limits = UiLimits {
+        max_connections: 1,
         answer_timeout: secs(20),
         ..UiLimits::default()
     };
@@ -105,21 +106,27 @@ fn case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time(
     // Nothing is read. The answer is ready at `t0()`, so its client has until T(20); the
     // sleep of the request, until T(30), is gone by then. The case rests on one fact of the
     // system: a loopback connection without a reader takes less than the 16 MiB of the
-    // answer. Where that does not hold, the connection ends, this wait does not end and the
-    // case fails; it cannot pass. On Linux the fact is unverified until the first run there
-    // (case 87 of the test cases).
+    // answer. Where that does not hold, the connection ends: this wait does not end, or the
+    // whole answer is read below, and the case fails; it cannot pass. The fact was measured
+    // on macOS and on Linux (174-api-answer-cut-flaky, section 4).
     wait_for("the sleep of the answer, until T(20)", || {
         (ui.clock.next_deadline() == Some(t(20))).then_some(())
     });
 
     ui.clock.advance(secs(20));
-    let bytes = x.rest();
+    // Still nothing is read of `x`: a test that reads here lets the server write on before
+    // it has looked at its clock, and the whole answer can arrive (174-api-answer-cut-flaky,
+    // section 3). The limit is one open connection, so `g` is accepted only when the
+    // connection of `x` has ended (N4): the answer of `g` shows that the server has closed
+    // the connection of `x`, and what `x` then reads is what the connection took while
+    // nobody read.
     let g = ui.get(&ui.at(""));
+    let bytes = x.rest();
 
+    assert_eq!(g.status, 200, "{}", described(&g));
     // The answer was cut: its body alone has `BIG16_BYTES` bytes.
     assert!(bytes.len() < BIG16_BYTES, "{} bytes", bytes.len());
     assert_eq!(script.finished(), 1);
-    assert_eq!(g.status, 200, "{}", described(&g));
 }
 
 #[test]
```

The author applies the file with `git apply`; the block above is a copy for the record, and if the two ever differ, the file at `cbf9c61` is what stands. A further line under `tests/acceptance/` needs a ruling of its own in a `test-change-N.md`.

### `tests/acceptance/tests/api_server/time_limits.rs`, case 51

**Does the changed case hold everything the old one held?** Yes.

| The old case held | Where the changed case holds it |
| --- | --- |
| The sleep of the answer has the deadline T(20) | The same wait, unchanged |
| The call of the script has finished, once | `finished` is read when the sleep of the answer is seen and asserted to be 1. The count is raised when `dispatch` returns, which is before the sleep exists, and nothing can change it before `g`. After `g` it would be 2, so the old place cannot be kept |
| `x` gets fewer bytes than the body has | The same assertion with the same bound |
| The server serves a further request | `g`, asserted as before; it is now also the sign |

The one thing the old case held and the changed one does not is that a read begun in the statement after the move of the clock sees a cut answer. That is the race itself. T4 does not promise it (point 2), so nothing is weakened beyond what the cause requires. The limit of one connection makes one statement stronger: the further request is answered only if the slot of `x` was freed.

**Does `max_connections: 1` with a second request prove that the server looked at its limit before the test reads?** Yes, by N6 and by the code. The connection of `x` can end in three ways only: its answer is written whole, its task ends with an error, or the sleep closes it; `x` never closes. In both servers the stream is dropped before the slot is freed (the served connection is a local of the task, the slot is dropped after it), so when `g` is accepted nothing can be written to `x` any more. Until then nobody reads `x`, so every pass ends at a write that waits. What `x` then reads is what the socket took while nobody read. The runs agree: in the changed order `x` read exactly 219 264 bytes in each of 4 000 rounds on Linux, where the order of main read the whole answer in 159 of 4 000.

**Can the changed case pass against a server that never cuts, or cuts late?** No.

- Never cuts (F1): run. The case failed after 60.02 seconds at `tests/acceptance/src/http.rs:42`, `the request POST /v1/daemon_status on the socket … failed: cannot read the header of the answer`.
- A deadline one second late (F5): run, for the first time by anybody. The case failed after 60.02 seconds at `tests/acceptance/src/wait.rs:26`, `the watchdog of 60 seconds has passed while waiting for the sleep of the answer, until T(20)`.
- A server that frees the slot and keeps the connection of `x`, or that does not hold N6 and never cuts: reasoned, not run. `g` is answered, `x.rest()` then reads the whole answer or ends at its read limit of 60 seconds, and the case fails. N6 has cases of its own (53, and 35 and 36 of `daemon_limits.rs`).
- A server that closes some time after the clock has moved, but closes: the case passes, and rightly. With a manual clock T4 says nothing about real time, and `CLAUDE.md`, “Tests and time”, forbids a test to depend on it.

**Can it hang or flake in a new way?** I found none. `g` waits in the queue of the socket, as the frozen cases 35 and 36 of `daemon_limits.rs` and 53 do; every read of the harness has the limit of 60 seconds, so a failing case ends with a message. After `g` the clock is not moved again: `g` has its request time until T(50) and its answer time until T(40). No case shares the server or the clock. 1 201 runs of the whole target on Linux, 1 200 of them four at once, and 4 000 rounds in loops had no failure of the case.

### `tests/acceptance/tests/dashboard_ui/time_limits.rs`, case 41

**Does the changed case hold everything the old one held?** Yes. The three assertions are the three of main; only `g` and its assertion move in front. `script.finished()` stays where it was, and rightly: `g` asks for a page, which `pero ui` answers itself. The comment keeps the fact P and loses the sentence that Linux is unverified, which is true now: 2 634 240 bytes in every round on Linux, in my runs too.

**Does the limit of one connection prove it?** Yes, by N4 and the same code. On a loopback connection the system still delivers what the server had written before it closed, and no more: that is P, measured at less than a quarter of the body on both systems and, by the settings of the two systems, at most half of it (section 4 of the specification).

**Never cuts, cuts late?** Run, both. F2: failed after 60.06 seconds at `tests/acceptance/src/ui.rs:366`, `the connection of GET /<key>/ on 127.0.0.1:<port> was kept open after 0 bytes`. F5: failed after 60.02 seconds at `tests/acceptance/src/wait.rs:26` with the watchdog message.

**New hang or flake?** None found. The `warn` record `the limit of 1 open connections is reached, further connections wait` is new in the log of the test process; no case forbids or counts it (case 47 looks only for its own texts, case 42 for the record of the limit of 2, and the cases 35 and 43 log the same record today). 1 241 runs of the whole target on Linux, 1 200 of them four at once, and 300 rounds each on macOS and Linux had no failure of the case, in a series in which the order of main failed 71 times and other cases failed 38 times for the state of the ports (point 5).

## The eight points

### 1. The cause

Proved by runs, not only reasoned. The designer’s counters tell the two ways apart; my runs repeat the result on both systems and add a count of the write calls.

| System | Case | Order | Rounds or runs | Whole answers |
| --- | --- | --- | --- | --- |
| macOS | 41 | main | 300 rounds beside 24 threads, twice | 79 and 91, each 16 777 585 bytes |
| macOS | 41 | branch | 300 rounds beside 24 threads | 0; 538 956 to 2 503 372 bytes |
| macOS | 51 | main | 2 000 rounds beside 24 threads | 0; at most 32 768 bytes |
| Linux | 51 | main | 2 000 rounds alone, 2 000 beside 12 threads | 84 and 75, each 4 194 399 bytes |
| Linux | 51 | branch | 2 000 and 2 000 | 0; exactly 219 264 bytes in every round |
| Linux | 41 | main | 300 rounds beside 12 threads | 35 |
| Linux | 41 | branch | 300 rounds beside 12 threads | 0; exactly 2 634 240 bytes in every round |
| Linux | 51 | both, in the same 1 200 runs of the whole target, four at once | 1 200 | main 4, each `4194399 bytes`; branch 0 |
| Linux | 41 | both, in the same 1 200 runs of the whole target, four at once | 1 200 | main 71, `16777585 bytes` in every log that I opened; branch 0 |

The two numbers of bytes are those of the board. The write counts on macOS show the mechanism itself: in 87 of the 91 whole answers a write call that began when the clock had already reached the deadline carried the rest, and 4 were written wholly by calls that began before it, which no look at the clock could have stopped. My counts do not tell M1 from M2 exactly, because a pass that is under way can begin a further write call after the move; the designer’s counters do that, and the two agree in what they show: most whole answers are written after the move, a few before it.

**Room for a second cause: none that the numbers leave.** A cause that did not depend on who reads first would show in the order of the branch. There `x` read the same number of bytes in every round on Linux, 219 264 and 2 634 240, so not one byte was written after the clock moved in 4 300 rounds. That also rules out the amount a socket takes, a sleep that is armed late and a connection that outlives its limit, as section 3.4 says.

**What stays reasoned.** Why case 51 does not fail on macOS: 0 of 2 800 rounds by now, 800 of the designer and 2 000 of mine; it was not forced, and the 128 operations of Tokio are not what bounds it (finding 3). Linux on x86-64. The internals of `hyper` and Tokio beyond my count of write calls.

### 2. A1 and T4

T4, in its own words, the same in 150 and 160: “When the answer of a connection is ready, […] the server reads the clock once: `r`. Until the connection has ended, it holds one sleep, `sleep_until(r + limits.answer_timeout)`. When the sleep completes first, the connection is closed, whatever part of the answer was written.” The head of that section of 150: “Every time is read from `clock`, and every wait is one sleep of `clock`.” R4 of 150: “The server does not limit the size of an answer. T4 limits how long a client may take to read it.”

**Ruling: the product meets T4. It does not break the rule, no product change is asked, and there is no P1.**

- T4 prescribes a mechanism: one read of the clock, one sleep, and which of two events comes first. The product is that mechanism. T4 does not say in which order a task looks at the two within one pass, and it takes away the only other way to know the time, a second read of the clock.
- The project defines when a sleep completes at a poll: “A sleep completes at the first poll at which that time has reached the deadline” (`crates/pero-platform/src/clock.rs`, the clock of the system). Read so, the connection of M2 ended before its sleep completed, and T4 is met to the letter. The letter is broken only when “completes” is read as the instant at which the clock reaches the deadline. Both readings are possible, so A1 is rightly a question for the person, and it is recorded as the concept rule asks.
- **How much the product may write after the time has passed.** In bytes there is no bound: up to the whole rest of the answer, in one pass. Measured on macOS, one write call carried the whole answer of 16 777 585 bytes, whether it began before the clock reached the deadline or after. In time there is a bound: the pass goes on only while the client takes the bytes as fast as the server writes them. A client that does not read gets nothing more, which the order of the branch shows in every round.
- **Does a client ever get a whole answer that the rule says it must not get?** With the manual clock of a test, yes, and that was the flakiness. With a real clock, only a client that begins to read in the very pass in which the time passes and then takes everything without a pause. It holds its connection and its slot for that one pass. It is the caller that asked, it gets the answer it asked for, nothing is lost and no slot is held longer. The purpose that 150 states, that T4 “bounds how long a slow reader holds a connection”, is met.
- **The designer’s “P3 by the letter”: confirmed.** If the person takes the strict reading, the difference is at most one pass and is a backlog task (NEW-2), not a finding against 150, 160 or this task.
- **A change of the product would not have closed the cases.** Run, in scratch copies: a server that looks at its sleep before it polls the connection still let 4 of 300 whole answers through on macOS and 3 of 300 on Linux for case 41. A server that looks at its clock before every write still let 5 of 300 through on macOS, because one write that is under way carries the rest; on Linux it let none through in 2 000 rounds of case 51 and 300 of case 41. So the third reason of section 3.5 holds by a run on macOS: the cases had to change under either reading.

The approved rows 51 of 150 and 41 of 160 expected more than T4 says, a cut answer for a read in the statement after the move. Section 6 takes their place (A4), which is sound.

### 3. The change of the frozen tests

See “Ruling on the change of the frozen tests”. The change stands, file by file, as it is.

### 4. The process of section 10

Sound, and it is the route that 027 went with approved reviews. Plainly:

1. **Step 2a, the acceptance test author.** Updates the branch with main first. Main is at `e30dee5` now; it does not touch the two files, the harness, `pero-api` or `pero-dashboard`, but both sides append a section to `docs/open-questions.md`, and both sections are kept. Runs case 67 alone, applies `frozen-change.diff` with `git apply` and writes no other line under `tests/acceptance/`, and runs the test cases 4 (first half), 5, 6, 7, 8 and 10. **So the author is the one who runs `scripts/check.sh` before code review.** Lists the two tests and the results in `notes.md` and commits.
2. **The main session** records the freeze: the head commit and the two files.
3. **No step 3.** There is no product code and no unit test.
4. **Step 4, the code reviewer** reviews `git diff main...HEAD`: under `tests/acceptance/` exactly the two files, equal to the diff (cases 4 and 9), and nothing under `crates/` or `scripts/`. Seeds the faults of 9.3 in a scratch copy (cases 13 to 18), reads the cases 23 to 26, and runs case 67, the two targets and `scripts/check.sh` itself.
5. **A finding** goes to the author and counts toward the five iterations. A finding that needs another line under `tests/acceptance/` comes to the design reviewer as a `test-change-N.md`.
6. **Step 5, publish and merge** as in `CLAUDE.md`. The publish session is a developer session that changes no file.

### 5. The seven other cases and the failure on port 0

**Ways 1 to 3 of section 8.4 (`dashboard_ui`: cases 44, 45, 3, and cannot listen on port 0): one cause, and it is neither the cause of this task, nor a fault of single tests, nor a fault of the product. It is the load itself.** They need no task. A note for the briefs is below.

What my run on Linux shows (kernel 7.0.12, loopback ports 32 768 to 60 999, which is 28 232 ports, a table of 65 536 closed connections):

- One run of `dashboard_ui` leaves 265 closed connections on 55 ports, and the system keeps them for 60 seconds. After 40 runs one at a time: 10 477 on 2 079 ports.
- 1 200 runs four at once, with my probes in them, took 68 seconds. The table held 63 266 closed connections after 200 runs and was full at 300 runs, with 24 126 more that the system could no longer keep; by the end it had turned away 233 264. The closed connections in the table were on about 13 000 different ports from then on.
- In the first 320 runs of that series and in the 40 runs one at a time no case but the probe of the old order failed. In the 880 runs that followed, 38 failures of other cases, all after the table was full. I opened the log of every one and count them by their message, not by the name of the case:

  | Message | Where | Failures | Cases |
  | --- | --- | --- | --- |
  | `the port <n> still serves the pages of a stopped ui`, with an answer 200 (way 1) | `stop_and_log.rs:32` and `:64` | 17 | 44 nine times, 45 eight times |
  | `the held listener has a connection or failed: Ok(…)` (way 2) | `start.rs:122` | 11 | 3 |
  | `ui of case <n> returned at its start: Err("cannot listen on 127.0.0.1:0: Address already in use (os error 98)")` (way 3) | `support.rs:130` | 6 | 1 twice; 15, 20, 23 and 45 once each |
  | `Os { code: 98, kind: AddrInUse, message: "Address already in use" }` | `start.rs:103`, the case’s own `TcpListener::bind` of the standard library on port 0, its first use of a port | 3 | 3 |
  | One sleep where an idle server holds none | `time_limits.rs:25` | 1 | 38 |

  The first three messages are those of the specification. The last two the specification does not have. The fourth is the error of way 3 in a call that holds no line of Pero.
- In that state one thread that asked for port 0 2 000 times got 32 different ports; on the system at rest the listeners of the next probe were spread over 7 058. So the system hands the same few ports out again at once. That is how a port that a `pero ui` has just given up is another listener’s a moment later, which is what the ways 1 and 2 need and, as I read it, how a connection of another copy reached the server of case 38.
- Against the cause of the specification for way 3: 800 000 listeners on port 0, opened and closed by 8 threads at once with nothing else on the ports, had no failure. At the rate for each listener that the designer saw, 4 in about 340 000, some nine were to be expected, and mine were far closer together.
- The error itself, without a line of Pero and on a system at rest: 40 000 listeners of the standard library on port 0, opened by 8 threads, each serving one connection that its own side closes first. They used all 28 232 ports; 6 593 binds then failed with `Address already in use (os error 98)` and 5 176 connections with `Cannot assign requested address (os error 99)`. Afterwards 28 231 ports held a closed connection, and one thread that asked 2 000 times got one port. So this system gives no port to a listener on port 0 while a closed connection is kept on that port.

**What is shown, and what is not.** Shown: the failures of the ways 1 to 3 need the state that the load makes; none came without it in 360 runs of mine and 160 of the designer; the error of way 3 meets a plain listener as well as `pero ui`. Not shown: which socket held the port at the moment of each of the nine failures with `Address already in use`. The range was not used up as a whole in my series, so the plain lack of ports of the last probe is not the whole answer. My reading, from the rules of Linux as I remember them and not from its source: a listener that asks for port 0 is never given a port that another socket holds, but a socket that asks for a port by its number may share it with one that has bound and does not listen yet, and of the two the second to listen fails. Case 2 of `start.rs` is the one that asks by number: it lets go of a port and starts a `pero ui` on it, and repeats with a new port when it loses, so it never fails itself. When only a few ports go round, the port that it let go is another listener’s in between. That reading fits every number above; no run proves it. The full table would also explain what the specification left open, that a later series of a container had more of these failures: a series that starts within 60 seconds of the last one starts with the table full.

**Is `pero ui` at fault? No.** It asks the system for a port, the system answers with an error, and the command ends with a message that names the address and the error, as the plain listener of the test does in the same state. A person who starts two at once does not meet it: the 800 000 listeners show that. No task, and nothing of top priority.

**Can a single run of the target, as the check makes it, fail in these ways? Not by this evidence.** The state needs some 250 runs within 60 seconds, 65 536 closed connections at 265 a run; my series had it sooner because of its probes. Way 1 needs a second copy in any case, as the specification says. The ways 2 and 3 are possible in one process by their form, as the specification says, when another thread is given the very port that a case has just let go; on a system at rest that is one port among 7 058, and a closed connection, where the port has one, keeps it back for 60 seconds, so it is far rarer than any of these runs could show. If one of these cases ever fails in a single run of the check, the rule for a flaky test in `CLAUDE.md` applies then, and the numbers above are where its design starts.

**Way 4, case 03 of `api_server`: a flaky test of its own, not a fault of the product.** Seen again: 1 of my 1 200 runs four at once, with the message of the specification; with the designer’s, 3 of 4 800, and none of 500 one at a time. The daemon prints `another process is listening on it` only when its connection to the socket file was accepted (`crates/pero-api/src/server/socket.rs`, step 3), and every sandbox has a path of its own, so something still held the listener that the case had just dropped. The product is right; the start state of the case is not certain. The cause in detail, a child of another thread that holds a copy of the listener until it has replaced its program, is read and not proven. It gets a task: NEW-1, a flaky test.

### 6. R3 and the other row texts

- **R1 (300):** sound in what it records, wrong in the form it asks for (finding 2). Corrected below.
- **R2 (301):** sound. It stands as written.
- **R3:** sound, and it is the one lesson of this task that reaches beyond it. It goes into the briefs of designers, design reviewers, acceptance test authors and code reviewers, and onto the rows of the tasks whose acceptance tests were frozen and not merged at `bffecbd`; the designer names 303 and 168, and the main session knows the rest. One target was merged since, `scheduler_limits`: I searched it and did not read it line by line. It starts no thread and no process and opens no socket, so it runs the product on the thread of the test and cannot have the fault.
- **R3 in `CLAUDE.md`: the person’s decision. I would advise it**, as one or two sentences in “Tests and time”. The rule is of the kind that section holds; the fault passed two design reviews and two code reviews in 150 and 160, and a brief lives only as long as a session. Until the person decides, it is a brief and a row, and nothing in `CLAUDE.md` is treated as decided.
- **R4:** sound as a row that exists only if the person rules against A1. It is NEW-2 below, with the measurements added.
- **R5:** replaced. The note is rewritten by the evidence of point 5. The backlog row is dropped: it asked a design to find what a single run can meet and whether the product is at fault, and both are answered.
- **R6:** sound. It is NEW-1 below, with my run added.

### 7. How the fix is shown

The plan of section 9 is enough to say that the flakiness from this cause is gone. No number of runs can show a rate of zero; what shows it here is the construction and one signature, and the runs check both.

- **What a count of clean runs gives.** After n runs without a failure the rate is below 3/n with 95 percent confidence, and below 4.6/n with 99. The rate of case 51 in the order of main, in runs of the whole target four at once on Linux, was 14 of 3 000 (the designer’s 10 of 1 800 and my 4 of 1 200). The changed case has 0 of 3 000: were the rate unchanged, that would happen less than once in a million times, and the rate is below 1 in 1 000. The 1 600 runs of row 5 alone would reject the old rate at 1 in 1 800 and bound the new one at 1 in 530.
- **What no count can give.** In the check itself the old failure came perhaps once in some hundred runs. To show by whole checks that it is ten times rarer would take thousands of them. So the whole-target runs are a control, not the proof.
- **The proof** is the loop under the condition that forces the old failure, row 2 and the cases 17 and 18. The order of main gave whole answers in about 4 to 30 percent of the rounds of my loops; the order of the branch gave none in 12 000 rounds of case 51 and 1 500 of case 41 on Linux and 1 300 of case 41 on macOS, the designer’s and mine together. And on Linux `x` read the same number of bytes in every round: the race has no effect left, it is not merely rarer.
- **Row 3, the runs four at once on macOS,** is a smoke run: 24 runs would pass nine times in ten with the old cases too. It stays, and nobody reads more into it.
- **What the check on x86-64 adds.** One run of each changed case on the kernel and the processor of GitHub. It shows that P holds there, because the cases cannot pass where it does not. It shows nothing about the race, which one run never could. If a changed case fails there at its first wait or with a whole answer, that is P, and it comes back to design; it is not a flaky test.
- **One caution for whoever makes the runs:** no more than 100 runs of `dashboard_ui` within a minute on one system (point 5). The rows of 9.2 stay within it.

### 8. Rows

See “Rows for the board”.

## What I ran, and what I only read

Everything ran in a scratch copy of the head under `target/dr1-174/` with a build folder of its own, `--locked --offline`: the export of `cbf9c61` with `frozen-change.diff` applied; later also ignored probes in the two targets and faults in the two servers that an environment variable switches on. Nothing in the worktree was changed. Case 67 ran alone and first on each system, 1 passed. No `pero` binary was started by hand.

What else ran on the machine: another session’s whole check, in the worktree of another task, during my last loops on macOS and during the container run; at the start, one wrapper process of that task.

**macOS 27.3, arm64, 12 processors.**

| What | Result |
| --- | --- |
| `git apply --check` and `--numstat` of the diff, on the worktree (check only) | Applies; 17 and 3, 12 and 5 |
| The two targets, alone, once each | 48 passed; 49 passed |
| `cargo fmt --all -- --check` | Passes |
| F1 and F2, the changed cases by name | Both failed as stated, after 60.02 and 60.06 seconds |
| F5, the changed cases by name | Both failed at the first wait, after 60.02 seconds |
| Case 41, order of main, 300 rounds beside 24 threads, twice | 79 and 91 whole |
| Case 41, order of the branch, 300 rounds beside 24 threads | 0 whole |
| Case 41, order of main, against a server that looks at its sleep first | 4 whole of 300 |
| Case 41, order of main, against a server that looks at its clock before every write | 5 whole of 300 |
| Case 51, order of main, 2 000 rounds beside 24 threads | 0 whole; 8 192 (1 512), 16 384 (484), 24 576 (3), 32 768 (1) |

**Linux in a container:** ubuntu 26.04, kernel 7.0.12-linuxkit, aarch64, 12 processors, rustc 1.101.0, cargo as the user 1001, one container run.

| What | Result |
| --- | --- |
| The two targets, alone, once each | 48 passed; 49 passed |
| `api_server`, 300 rounds of four at once, the probes included | Order of main: 4 failures, `4194399 bytes`. Changed case 51: 0. Case 03: 1 |
| Case 51 in loops of 2 000 rounds: main alone, main beside 12 threads, branch alone, branch beside 12 threads | 84, 75, 0, 0 |
| Case 51, order of main, 2 000 rounds, against the server that looks first, and against the one that looks before every write | 0 and 0; at most 1 315 584 and 438 528 bytes |
| Case 41 in loops of 300 rounds beside 12 threads: main, branch, main against the server that looks first, main against the one that looks before every write | 35, 0, 3, 0 |
| 800 000 listeners on port 0, opened and closed by 8 threads at once, on the system at rest | No failure; 7 058 different ports |
| `dashboard_ui`, 40 runs one at a time | All passed |
| `dashboard_ui`, 300 rounds of four at once, the probes included | Order of main: 71 failures, `16777585 bytes`. Changed case 41: 0. Other cases: 38 failures (point 5) |
| 2 000 listeners on port 0 by one thread, right after that series | No failure; 32 different ports |
| 40 000 listeners of the standard library on port 0 by 8 threads, after a pause of 75 seconds, each with one connection that its own side closes first | All 28 232 ports used; 6 593 binds failed with `Address already in use`, 5 176 connections with `Cannot assign requested address` |

**Only read:** the designer’s logs of its third and fourth container run, as evidence, and nothing else of its scratch. Section 8 by sample: the cases of the two `time_limits.rs` files, the cases 33 to 36 of `daemon_limits.rs`, the cases 44 and 45 of `stop_and_log.rs`, the cases 2 and 3 of `start.rs` and case 03 of `socket_file.rs`; the verdicts hold for them. The new target `scheduler_limits` of main was searched for threads, processes and sockets, not read. Every use of `logged` in `dashboard_ui` (case 27). No text of section 12 has the character that divides cells or a straight quotation mark (case 28). The rules by which Linux gives out ports are from memory, not from its source.

## What nobody has verified

- **Linux on x86-64**, which GitHub runs. The first run there is the check of the pull request.
- **`scripts/check.sh` as a whole:** not run by the designer and not by me. Nor did I run clippy; the designer ran it on macOS. The author runs both in step 2a.
- **F4**, a system that takes the whole answer: the designer ran it on macOS; I did not, and nobody ran it on Linux.
- **That case 51 cannot fail on macOS** in the order of main: 0 of 2 800 rounds; not forced.
- **P on the macOS runner of GitHub**, which the night job uses. The old case 41 rested on P as well, so the change adds no risk there.
- **Which socket held the port** in each failure on port 0, and the cause of case 03 in detail. Both are reasoned.
- **A client that is not the harness**, a browser or `curl`, in front of either server.
- **The rest of section 8** beyond my sample is by the designer’s reading.

## Rows for the board

Each text is between typographic quotation marks and has neither the character that divides the cells of a row nor a straight quotation mark. The new tasks get their ids from the main session.

**The row of 174-api-answer-cut-flaky, added:**

“Design review 1 approved the design and ruled that the change of the two frozen cases stands as tasks/174-api-answer-cut-flaky/frozen-change.diff has it. The cause is in the two cases: each moved the manual clock and read its connection in the next statement, and the server wrote into the room that the reading made before it looked at its sleep. No product change and no step 3: the acceptance test author updates the branch with main, applies the diff and no other line, and runs scripts/check.sh; then code review, integration and publish. After step 2a the freeze of tests/acceptance/tests/api_server/time_limits.rs and tests/acceptance/tests/dashboard_ui/time_limits.rs is recorded for this task. For the person: A1 of 174, what T4 promises at the moment the answer time passes, and whether the rule for tests that move a clock goes into CLAUDE.md. The entry of 174 in docs/open-questions.md about a fault of pero ui on port 0 is answered by design review 1: it is not a fault of the product.”

**The row of 300-assembly, added (R1, corrected):**

“From 174: the answer time limit of the API server and of pero ui (T4 of 150 and of 160) is read as A1 of 174 records it: the connection is closed at the first look of its task at the sleep after the time has passed, and a pass that is under way, or that the completed sleep has just woken, may first write what its client takes at that moment, up to the rest of the answer. A test of the assembled binary that moves the clock of a real daemon reads nothing from a connection whose fate the move decides until it has seen a sign that the daemon has acted. The daemon has no setting for the limit of open connections, so the form of case 51 of api_server, a limit of one and a second request that is answered only when the first connection is closed, is not available with a real daemon. The cut of an answer is held by case 51 of api_server and case 41 of dashboard_ui, and 300 does not repeat it. If the person rules for the letter of T4, the change of the product is a task of its own and 300 changes nothing for it.”

**The row of 301-failure-and-budget-tests, added (R2, as the specification has it):**

“From 174: a failure test that moves the clock of a real daemon, or stops it, reads no connection, log or pipe whose fate that step decides before it has seen a sign that the daemon acted: an answer that can only come afterwards, a state that it polls for, the end of a process. A test that rests on how much a socket or a pipe takes while nobody reads says so, names the measured number and fails where it does not hold. Measured by 174 without a reader: a Unix stream socket takes 8 192 bytes on macOS and 219 264 on Linux (aarch64, wmem_default 212 992); a loopback TCP connection takes 0.3 to 3.7 MiB on macOS and 2 634 240 bytes on Linux (tcp_wmem up to 4 194 304).”

**The rows of the tasks whose acceptance tests were frozen and not merged at bffecbd (303 and 168 among them), added, and the briefs of designers, design reviewers, acceptance test authors and code reviewers (R3, as the specification has it):**

“From 174, for every test that runs the product on another thread or in another process: after the test has moved the clock, or given any other signal that the product acts on, it reads nothing from and writes nothing to the connection, the pipe or the file whose fate that signal decides, until it has seen a sign that the product has acted. Moving a manual clock only wakes the product; it does not wait for it. A sign is an answer that can only come afterwards, a state that the test polls for, or the end of a process. The design names the sign for each such case and the design review checks it. The sweep of 174 for this fault covered main at bffecbd only; a target that was frozen later is read for it by its own code review.”

**A note for the briefs of code reviewers and integration testers, and of whoever repeats a target for load (in the place of the note of R5; no row):**

“From 174: on Linux one run of the target dashboard_ui leaves 265 closed loopback connections on 55 ports, and the system keeps them for 60 seconds. More than about 250 runs within a minute, at once or in a row, fill the system’s table of closed connections; from then on ports that were just given up are handed out again at once, and cases of the target fail: cases 44 and 45 of stop_and_log (the port still serves the pages of a stopped ui), case 3 of start (the held listener has a connection, or address already in use at the listener of the case itself), any case with cannot listen on 127.0.0.1:0, address already in use, and case 38 of time_limits (a sleep that is not its own). Measured in design review 1 of 174: none of these in the first 320 runs of a series of 1 200 four at once and none in 40 runs one at a time; 38 in the 880 runs that followed, all after the table was full. Such a failure is not a finding against the task under review and not a fault of pero ui: a plain listener of the standard library fails in the same way in that state. Keep to at most 100 runs of this target within a minute on one system, and name the case and the message of every failure. Code review 2 of 160 met the like on macOS as os error 49.”

**NEW-1, a new row, a flaky test (R6, with the run of this review):**

“NEW-1, proposed name api-stale-socket-flaky. Part: Assembly (acceptance harness, crate pero-acceptance). Depends on: 150 (merged). Priority: 2, proposed; the main session sets it, because the failure was seen only with four copies of the target at once. Flaky test, recorded from 174. Case 03 of api_server (socket_file::case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts) failed in 3 of 4 800 runs of the whole target with four copies at once on Linux, 2 of 3 600 in the design of 174 and 1 of 1 200 in its design review 1, and in none of 500 runs one at a time, at tests/acceptance/src/daemon.rs:67: the daemon has ended before it answered a request, with the exit code 1, and its line says that it cannot listen on the socket because another process is listening on it. The daemon says so only when its connection to the socket file was accepted, so something still held the listener that the case had just dropped: the product is right, and the start state of the case is not certain. The cause is read and not proven: a child that another thread of the test process starts between the bind and the drop holds a copy of the listener until it has replaced its program. Every copy has a sandbox of its own, so a single run can fail this way too. The design reproduces it first. One form of a fix: the case waits until a connection to the socket is refused before it starts the daemon. A change of the frozen case of 150 goes through specification review.”

**NEW-2, a new row only if the person rules against A1 of 174; otherwise no row (R4, with the measurements):**

“NEW-2, proposed name api-limit-before-poll. Part: API and Dashboard (crates pero-api and pero-dashboard). Depends on: 174. Priority: backlog. Only if the person rules for the letter of T4. The task of a connection looks at the sleep of its time limit before it polls the connection, and again after it as now, so that a limit that has passed closes the connection before another byte is read or written in a pass that begins after the time. It cannot stop a write that is under way when the time passes. Measured by 174 in scratch copies: with this change the old order of the two cases still got 3 to 6 whole answers where it got 35 to 144 without it, and a server that looked at its clock before every write still let 5 of 300 through on macOS, where one write carried up to the whole answer while its client read. One unit test in each crate holds it, on one thread with a manual clock: a peer that has read what was there, the clock moved past the answer time, and the peer gets no further byte. The changed cases of 174 pass with it and without it. Not in work at the same time as another task of pero-api.”

**No row** for the ways 1 to 3 of section 8.4 of the specification (the second text of R5): point 5 answers what that row asked.
