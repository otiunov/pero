Verdict: approved

# 122-wrapper-grace-group: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 122-wrapper-grace-group` of `docs/open-questions.md` at commit 892fdca, against `docs/concept.md` (Reliability: “Process group per step”, “Stopping”, the restart and the liveness check), `CLAUDE.md`, the specifications, design reviews and test cases of 120, the specification and design review 2 of 017, the specification and code review 1 of 121, the merged code of `crates/pero-wrapper` (`sequence.rs`, `shell.rs`, `command.rs`, `capture.rs`, `signals.rs`, the unit tests), of `pero_platform::{send_signal, process_start, process_group_has_members}` and of the file clock, the frozen targets `wrapper_run` and `wrapper_logs`, the harness, and the process code of Tokio 1.55.1 as the lock file pins it.

No P0, P1 or P2 finding is open. Eight P3 findings follow (F1 to F8). Two of them, F1 and F2, hold a ruling that the developer and the code reviewer need; neither asks for a change of the specification before development.

What was run for this review, all of it without a signal:

- Reading only: `git`, `grep`, `sed`, `ls`.
- The three new test commands (LINGER, FINISH, LINGERLOG), byte for byte as `test-cases.md` has them (compared with `diff`), each to its own end under `/bin/sh` and `/bin/dash` with `PATH=/usr/bin:/bin` and nothing else in the environment, six at once, with `ping1.txt` and `ping.txt` written after two seconds. Each ended by itself with the code 0 after 23.2 to 23.4 seconds (load average 3.5), with the files the cases expect (`pong1.txt`, `survived.txt`, `saved.txt`, no `term.txt`; LINGERLOG wrote `before`, `alive`, `survived`). Nothing was stopped and nothing was signalled.
- The look for leftovers, `pgrep -fl 'dr1-122|design1-122|pero wrapper'`, before and after: no line.

Not run: the designer’s prototype (read whole, with its output `target/design1-122/run-2.txt`; not rebuilt), any `cargo` command, anything on Linux. No signal was sent by any means.

## Findings

### F1 (P3). GE4 asks for a log line where GW8 allows nothing

GE4: “when it goes on by GW6, before it sends: that the grace of the step has passed and its process group is killed”. GW8 and review case 43: between the look that decided the last kill and that signal there is “no other look, no wait, no read of the clock”. On the path GW6 with an ended shell the line of GE4 stands exactly there, and the one logger of the binary reads the clock for every line and writes to standard error (`CLAUDE.md`, “Output and log”); a standard error that does not take the line would hold the kill of the concept back.

Either order is safe for the invariant (the shell is held in both). What resolves it: GE4 says “after it has sent”. **Ruling for the developer and the code reviewer until the text is corrected: on both branches of GW6 the signals are sent first and the line is written after them; on the branch with an ended shell that is after the last kill.** That satisfies review cases 43 and 48 as they stand.

### F2 (P3). Three branches of the wait have no case

References: GW7 (third point), GW12, GW4; cases 23 to 26 and 30; the checklist of this role (every behaviour statement has a case, failures included).

The scripted shell of the unit tests ends inside the call that signals it, so in cases 23, 24 and 26 the `try_wait` of GW7 always finds a status. Not driven by any case:

- (a) GW7, *cannot tell*, and `try_wait` says “not ended”: the wrapper waits for the next notification. On a real system this is the usual order, because a kill is not instant, and it is the path of a step on macOS whose shell became a process of another user (F3 (c)).
- (b) GW7, *cannot tell*, and `try_wait` fails: the shell counts as collected (120 E6) and nothing more is sent.
- (c) GW12 with GW4: the look at the shell cannot tell and later says “not ended”, so `wake` goes from the poll back to `grace_end`.

None needs a new statement; the expected values follow from the text. Recommended to the developer as four more unit tests (two for (a), one each for (b) and (c)), in the form of the table of `test-cases.md`:

| Script | Steps and expected values |
| --- | --- |
| The look at the shell: always cannot tell. The shell ends only when the test says so. | T0 + 60 s: sleeps, next T0 + 61 s; records `[T→G]`. T0 + 70 s: the sequence has not ended; records `[T→G, K→G, K→P]`; `pending_sleeps() == 0`. The shell ends with the signal 9: ends; records still `[T→G, K→G, K→P]`; `exit` signaled 9; `ended_at` T0 + 70 s; the group was asked zero times. |
| As the row above, and the look tells from the moment the shell has ended. | As above until the shell ends with the signal 9: ends; records `[T→G, K→G, K→P, K→G]`. |
| The look at the shell: always cannot tell. The shell dies of `K→P` only. | T0 + 60 s: sleeps, next T0 + 61 s. From now on the collection fails. T0 + 70 s: the sequence ends with `WrapperError::Wait`; records `[T→G, K→G, K→P]`. |
| The look at the shell: cannot tell while the clock reads less than T0 + 61 s, then it tells. The shell ends only when the test says so. | T0 + 60 s: sleeps, next T0 + 61 s. T0 + 61 s: sleeps, next T0 + 70 s; records `[T→G]`; the group was asked zero times. |

### F3 (P3). Three limits are not said in full

- (a) GD6 and GL1 say that on Linux the last kill “reaches” and “covers” the process of 017 N6. They do not say what that means for it: a process that a look missed is killed at once, without the rest of its grace. The same holds for a process that joined since the look, which GL6 does say. It is the narrow case of 017 (a lower process id and a window of one pass over `/proc`), and it is the right side to err on, because nothing may be sent after the collection; the limit belongs in section 12 in these words.
- (b) Section 9.1 says of K-L8 of 120 “Gone for the wait”. One corner stays: a program whose first thread has ended and that has also left the group P is seen as an ended shell with an empty group, gets no `K→P` (GW6), and GW9 then waits for it without a limit, as 120 did.
- (c) GL3 names only systems on which Pero cannot run at all. One ordinary case exists: on macOS `process_start` answers `NotPermitted` for every process of another user (014 PS6), so a step whose shell replaced itself with such a program (`exec sudo …`) polls once a second through the whole grace (GW12, second point) and then waits for the end of a program it cannot kill (120 K-L3). Nothing is wrong with that; it should be named.

### F4 (P3). XG7: the leftover has no bound, and the text should say so in one sentence

References: XG7, XG9, GL8, TR2; 120, section 10.1; `CLAUDE.md`, “Tests and time”.

The answer to “does such a wrapper end by itself when the processes of its step have ended” is no, and XG7 says it only by implication. Nothing wakes it: the members are not its children, so no notification comes when they end (when the shell ended the system gave them another parent, which is not the wrapper); the end of the pipes makes no look (GC3; `capture.rs`, lines 192 to 196, only awaits the sequence); and the file clock keeps its last time when the file stands or is gone. So the bound of XG5, 30 seconds, holds for the processes of the step and not for the wrapper. What is left is one process that reads a file a hundred times a second until a person ends it, and it keeps the standard error of the test run open (120, design review 2, F20), which is why XG9 (output to files, never through a pipe) matters more than before.

`checked` is enough for every failure that unwinds: an assertion, and the watchdog of `wait_for`, which panics in the test thread. It cannot help when the test process is ended from outside (a kill, an alarm, a time limit on `cargo`, a cancelled job). For frozen case 14 of 120 the hazard is new with this design; its window is the few milliseconds between `shell.wait_ended()` and the second move of the clock, and between its two moves only an outside kill can stop it, because the shell of LEFTOVER ends by itself after 25 seconds. For cases 1, 3 and 4 of this task the window is some tenths of a second.

This is a limit of tests under an outside kill, it is written down, and the rules that follow from it are in XG7 and XG8; the product on the system clock is not affected. For the backlog: when a second target needs `checked`, it moves into the harness (section 11.1 says so), and the acceptance test author of that task can then propose it for case 14 through specification review.

### F5 (P3). The cost of the poll on Linux is an estimate that nobody has measured

References: GD4, GN5, GU4; `CLAUDE.md`, lightness budget; 017 C2, N8.

At 10 microseconds for each process, a machine with 10 000 processes pays about a tenth of a core for each wrapper in the state of GN4, for as long as the grace of the step, which a workflow may set to hours; a run whose parallel steps are cancelled together pays it for each. The budget rule is about the idle daemon and is not touched (GN1 holds: the daemon never asks). For the backlog: one measurement on Linux, which only the pull request check can give, because no session of the loop runs there (for example a test that writes the time of one look to its output as information); and if it is high, a poll that grows with the wait is the remedy, in a task of its own.

### F6 (P3). K-L10 of 120 stays on macOS (GA2)

References: GD7, GL1; the concept, “the whole process group is killed”; 014 SG4.

On the two paths that kill at the end of the grace, a process that a member is creating at that instant can be missed on macOS and outlive the stop. The limit is the one 120 was approved with, and this design does not widen it: the number of kills on each path is that of 120. It is not closed either. Point 4 below says why I do not level it higher; it goes to the person.

### F7 (P3). The poll under an output that never pauses rests on a line that no test holds

References: GC3, GC4, GW4; 121, code review 1, F2 (`capture.rs`, line 184, the turn of the runtime between two reads).

While a member writes without a pause, the sleep of GW4 becomes ready only because the capture gives the runtime a turn after every read. 121 left that line covered by reading only, and it now carries the poll of the wait as well as the deadline and the grace. Unit case 35 checks the opposite direction (reads cause no look). Not changing `capture.rs` is compatible with F1 and F2 of that review: neither line is touched, and review case 46 proves it. For the backlog of 121’s open finding: a unit test in which the source is readable at every read, the clock is moved to `wake`, and the sequence must have looked within a bounded number of turns.

### F8 (P3). Small inaccuracies

- GW10, “Exactly one of these three lists is sent, and nothing else”, leaves out the shell without a usable id, for which nothing is sent (GW13, case 31).
- Section 9.4 says of unit case 25 of 120 “Nothing”. Its script answers the look with `LookError::System` (`look_fails: true`, `src/tests/sequence.rs`, line 857, under the comment “As the shell of the product answers without an id”), while the product answers `LookError::NoUsableId` (`shell.rs`, line 178). In the new sequence the two answers lead to GW12 and to GW13, so the script changes as case 31 of this task says; the values stay.
- XG5, “Each of them writes less than 20 bytes to a pipe”: LINGERLOG that runs to its own end writes 22.
- Command case 61 filters with `case_1`. The frozen targets name their tests `case_09_…`; a filter that matches no test is green with 0 tests. See the note for the acceptance test author.
- GE3 has no row for list 3: there `exit` is whatever `try_wait` gave, `signaled 15` in case 23 and `signaled 9` in case 24.

## The ten points

**1. The safety invariant: safe on every path.**

The shell is collected only by `HeldShell::try_collect`, the one call of `try_wait` in the crate (`shell.rs`, line 189), which marks the gate collected on anything but “not ended”. Every signal of the design against that:

| Signal | Why the shell is held when it is sent |
| --- | --- |
| `T→G` (GW1) | It follows a `try_collect` of 120 S1 (a) that answered “not ended”. A shell that ends between the two stays an uncollected child (120 K-L9, GE5). |
| `K→G`, `K→P` (GW6) | Between GW1 and here the wrapper only looks with `process_start` and `process_group_has_members`, which read. No path calls `try_wait` before this kill for a shell with a usable id (review case 44). An error of a look changes no state (GW12). |
| The last kill (GW8), from GW3 or GW6 | It follows a look whose (a) said *ended* by `process_start`, and precedes the first `try_wait` of GW9. |
| The last kill after GW7 | The wait “with no clock and no look at the group” asks (a) only. On *ended* the kill goes out before the first `try_wait`. On *cannot tell* the wrapper calls `try_wait`: a status or an error ends the signals for good (list 3), and “not ended” has collected nothing. |
| Nothing after GW9 | While `try_wait` says “not ended” the wrapper waits and tries again and sends nothing (case 27: the last kill once); after the collection the gate refuses, and GK2 puts the look at the group behind the same decision. |

A second stop request sends nothing and makes no look (GR1; the listener is no longer read). A timeout and a request that arrive together begin one sequence (120 R6). A shell without a usable id gets nothing (GW13).

Nothing else can collect the shell. Tokio collects a child in three places only, `Child::try_wait`, the future of `Child::wait`, and after the drop of a `Child`, and its queue of dropped children calls `try_wait` for each of them by id; `src/process` of the pinned version has no wait for any child. The crate never awaits `Child::wait` on the shell and never sets `kill_on_drop` (120 K1, review case 49); the `Child` is dropped with the type that holds the gate, after which nothing can signal. The capture holds the two pipes and never the `Child`. The wrapper installs its handler for the child signal before the start of the shell and never ignores that signal, so the system collects nothing by itself (120 D2). The crate has one thread (GK5).

One residue, which is not a gap of safety: F3 (b).

**2. Against the concept and F1 of 120: it holds on every path, as far as one signal for a group can reach.**

- A shell that ends at once while a child goes on: the child is a member, the wrapper waits (GW3, GW4) and kills at the end of the grace (GW6, GW8). Cases 1, 3, 4, 13.
- A child that ignores the termination signal: the same path; LINGER is that child.
- A child that left the group: neither waited for nor killed (GL5). 120 decided it (K-L2) and 017 defines a member by the group (M4); the concept kills “the whole process group” and nothing beyond it. No new decision.
- A group that empties a second after the signal: the stop ends at the next look, at most `GROUP_POLL` after the last member (GL2); case 2 and unit cases 12 and 20.
- “then kills the whole group” holds in the letter too: every stop ends with a kill of the group while the shell is held (GD6), except list 3, where the kill at the end of the grace was the last thing that could be sent.

GA1 is right. Of the three possible readings of “cannot tell”, only this one never contradicts the concept: “empty” would kill a process that is finishing its work, which is F1 of 120 again, and giving up would leave survivors. Its price is time alone. So it is an assumption and not a choice for the person; it is listed below for information. How likely the error is: on Linux `Read` and `Foreign` need a `/proc` that is missing or belongs to another process namespace, `Malformed` a kernel that changed a format, and `Unsettled` sixteen lists in a row that each lose a process, which 017 N12 bounds; `process_start` is refused only where `/proc` hides the processes of other users (014 PS6). On macOS `Os` needs a sandbox that forbids the description of processes (017 K7, unverified), and `process_start` is refused for a process of another user (014 PS6; F3 (c)). On an ordinary installation neither system gives the error at every look for a step that runs as the user of the daemon.

**3. The poll of one second: justified.**

It is not a subscription, and it is not the idle daemon: the wrapper polls, for one stopping step, only while the shell has ended and the group is not known empty, for at most the grace (GN1 to GN4; review case 40 keeps the daemon out). The concept itself checks “every one or two seconds” after a restart. On macOS a look is tens of microseconds; on Linux it is an estimate (F5). `GROUP_POLL` is rightly public, as `LOG_DRAIN` is: the tests of this task and of the engine move the clock by it. The wait is `clock.sleep_until(wake)` and nothing else (GW4, GW15; review case 45). Under `PERO_TEST_CLOCK` the sleep of the file clock reads the file again every 10 milliseconds and ends when the file holds a time at or after `wake`; the design says this by reference (7.1, XG7, GU3, 014), which is enough, and I read it in `pero-platform`. So a test moves the file by `GROUP_POLL` and the wrapper looks within some milliseconds; no test waits for time.

**4. GA2: with part 1 alone nothing survives a stop on Linux.**

In the shape of N6 the look answers “no member” although a process lives. The last kill follows that look with nothing between (GW8) while the shell is held, and on Linux a signal for a group cannot miss a member that is being created (014 SG4, taken there from the source of the kernel and not measured), so the process is killed, and so is everything it started in the group. It does not survive; it loses the rest of its grace (F3 (a)). On macOS “no member” is exact (017 N5), so after an empty look there is nothing to miss.

What can survive is the process of K-L10 on macOS, on the paths that kill at the end of the grace (F6). I level it P3 and not P1 because it is the limit that the approved design of 120 carries, this design leaves the number of kills on each path as it was, and no change inside this task closes it: a look right after a kill cannot tell a missed process from a dying one (the designer’s numbers, 12 and 49 of 100), and a wait on the clock after the kill would hang frozen cases 11, 12, 13 and 19 of 120 and 65 of 121, which never move the clock past the end of the grace. Whether to pay that price is the person’s (below).

**5. A normal end is untouched.**

The last kill exists only in the stop sequence, after GW1. A shell that the look of 120 S1 (a) finds ended is collected there: no signal, no look at the group, `stop` absent, also when a request or a passed deadline is found at that same look (GR4, unit case 32), and what it left in the group is not touched, as frozen case 16 and cases 67 and 68 of 121 need. A request that arrives after the shell has ended and before the wrapper has looked is therefore a normal end. The one other order is K-L9 of 120: the shell ends between the look and `T→G`. Then the stop has begun: `stop` is present, `exit` is the status of the shell, and what it left gets the termination signal, the grace and then the kill (GE5). That is milder than 120, where it was killed at once, and it contradicts neither case 16 (no stop begins there) nor the concept.

**6. The replaced statements: no frozen case asserts an old one, and none passes by timing.**

I went through every frozen case that moves the clock or asks for a stop.

- One process (`exec sleep 25`, SLEEP, EARLY, SLEEPLOG): 120 cases 9, 15, 17, 18, 20; 121 cases 63, 66, 69. The group of an ended shell is empty at the first look, so `ended_at` is unchanged and no move of the clock is needed.
- TRAP and TRAPLOG: 120 case 10, 121 case 64. The action of the trap is `wait; …; exit 7`, so the shell has collected its `sleep` before it ends; empty at the first look.
- STUBBORN and STUBBORNLOG: 120 cases 11, 12, 13, 19; 121 case 65. The shell runs until the kill, the group is never asked, and nothing waits on the clock after the kill (GW7).
- Case 14 (LEFTOVER): the test moves the clock by 60 s, waits until the shell has ended, and moves it by 10 s. The child ignores the signal and holds a `sleep 25`, so a member exists at every look until the kill. A look before the second move sets `wake` to T0 + 61 s, and the next one finds the grace passed; a look after it finds a member and the grace passed at once. Both end with `K→G` at T0 + 70 s, the child is killed, `survived.txt` is not written, and the test ends. The case allows that value. With the shell-only wait of 120 it gave T0 + 60 s whenever the wrapper saw the end of the shell before the second move.
- 120 case 16, 121 cases 67 and 68: a normal end.
- No other frozen case stops a step; the unit tests of `real` stop nothing; the engine stub of the skeleton stops nothing.

No frozen command has the shape that would hang on a standing clock, a shell that dies together with children that are still dying (GL2).

Section 9.4 agrees with the merged unit tests (43 becomes 23, 44 becomes 24, 32 and 37 gain an assertion), with the one correction of F8. The “Interim” marks are where 9.3 says, in `sequence.rs` and in five comments of the unit tests, and nowhere else in the crate.

H7 of 121 and the capture: every pass of the capture polls the sequence first and then reads, so it reads through the whole wait, and what a member writes gets the time of its read (GC1; case 4, unit case 34). A read wakes the pass and not the sequence’s sleep, so it causes no look (GC3, unit case 35). At the kill the members end, the pipes end and the capture ends with them; the bound of H3 counts from the `ended_at` after the collection. See F7 for the one line this rests on.

**7. XG7.** See F4. In short: enough for every failure that unwinds; not for a test process that is ended from outside; what stays then is one wrapper without a bound in time, while the processes of the step are gone within 23 seconds (measured here: 23.2 to 23.4) or 25 for LEFTOVER, inside X5 of 120; the hazard of frozen case 14 is new.

The five acceptance cases are the right five. A child that ignores the termination signal is cases 1, 3 and 4 (LINGER), and a group that empties before the grace ends is case 2 (FINISH). Not held by a kind A case, each for a reason: “cannot tell” cannot be staged with a real system (unit cases 17, 18, 23 to 26); a member that is still dying at the first look is a matter of chance (unit case 12); a process that left the group (as in 120); the race of K-L9; and the poll on the system clock, which the rule on time forbids.

**8. GA3: no field fits, and none is needed now.**

`StepResult` has `exit` (the status of the shell) and `stop` (`timeout` or `requested`) and nothing else that could carry it. The contract’s own words for `stop`, “it sent the termination signal and, after the wait, killed the process group”, are true of every stop of this design. The engine turns `stop` into the failure reasons `timeout` and `stopped` whatever the kill did, and neither the notifications nor the run state of the concept tell a stop that worked from one that had to kill. The field is rightly an idea for the person and not a task on the board; section 11.1 tells 200 not to read more into `signaled 15` than it says.

**9. The branches.** My model: the shell is running, ended, not describable, or has no id; the group answers a member, no member or cannot tell; the grace has passed or not; a look is caused by the start, a notification or `wake`.

| Branch | Cases |
| --- | --- |
| Shell running, before the end of the grace: sleep to `grace_end`, group not asked | 19, 20, 21, 26, 29, 30 |
| Ended, no member: last kill, collect | 10, 11, 12, 17, 20, 25; A 2 |
| Ended, no member, at the end of the grace (GW3 order) | 21 |
| Ended, a member, before: poll, the smaller of the two | 12, 13, 16, 20, 22, 29 |
| Ended, a member, grace passed: `K→G` alone | 13, 14, 15, 16, 21, 22, 29; A 1, 3, 4 |
| Ended, group cannot tell, before and at the end | 17, 18 |
| Shell cannot tell, before: poll, group not asked | 23, 24, 25 |
| Shell cannot tell or running, grace passed: `K→G`, `K→P` | 19, 23, 24, 26, 30 |
| After that kill: ended (list 2); not ended, wait for a notification | 30, 19 |
| After that kill: cannot tell, `try_wait` gives a status (list 3) | 23, 24, 26 |
| After that kill: cannot tell, `try_wait` says “not ended”, or fails | none: F2 (a), (b) |
| Cannot tell, then ended; told, then cannot tell | 25; 26 |
| Cannot tell, then not ended | none: F2 (c) |
| Collection: “not ended” once; an error | 27; 28 |
| A grace of `0s` | 15, and 34 of 120 within 19 |
| A second request | 22; A 3 |
| A notification that finds nothing new | every case whose shell dies inside the signalling call (7.2) |
| Reads of a pipe | 35 |
| No usable id; a normal end; signals refused or unanswered | 31; 32; 29, 30 |
| The log lines of GE4 and GW12 | review case 48 only |

I worked every expected list of cases 10 to 35 from the statements; all of them follow.

**10. Linux.** Nothing ran there. What differs between the systems and what holds it in the pull request check:

| Assumption | Held by |
| --- | --- |
| `process_start` says *ended* for a child that has ended and is not collected | Every frozen stop case of 120 and 121, already green there |
| The group look says *no member* for a group whose only entry is that ended leader | Frozen cases 9, 10, 15, 17, 18, 20 of 120 and 63, 64, 66, 69 of 121: a wrong “member” makes them wait for a poll that never comes, and they fail on the watchdog |
| The group look says *a member* for a live child of an ended, held leader | Cases 1, 3, 4: a wrong “no member” kills the child before it answers the ping |
| And *no member* once that child has gone | Case 2 |
| `dash` lets the shell die of the termination signal while a subshell ignores or handles it | Frozen case 14, already green there; cases 1 to 4 |
| A shell that replaces itself | Not relied on: every new command ends in `wait` (7.4) |

Not held by any case there: the cost of a look (F5), N6 (it cannot be staged), and a look that does not settle under load (GU5; it would show as a watchdog failure of case 2, and the remedy would be a change of that case through specification review).

## For the acceptance test author

The specification and the five cases stand as written; no finding changes a case.

- Name the test of case 1 so that the filter `case_1` of command case 61 selects it and no other, for example `case_1_…` and not `case_01_…`.
- The target cannot build before development, because `pero_wrapper::GROUP_POLL` does not exist yet. Do not put a stand-in for it anywhere, and say in `notes.md` that the target was written without a build.
- `checked` exactly as TR1 to TR4 and “What the support of the new target gives” say. What it needs exists: `wait_for(what, probe)` with a probe that returns an `Option`, `TestClock::advance` with a `pero_contracts::Duration`, `StartedStep::process()` and `StartedStep::stopper()`. `std::panic::catch_unwind` is not on the list of `clippy.toml`, and the workspace sets no `panic = "abort"`.
- No file that exists under `tests/acceptance/` changes, and no manifest: Cargo finds `tests/wrapper_grace_group/main.rs` by itself.
- Keep both values of case 2, step 8, and do not move the clock after step 8 of case 4.
- The tests send no signal and name neither `send_signal` nor the crate-root `request_stop`; case 3 calls `Stopper::request_stop` twice and nothing else (XG2, review case 52).
- List the tests in `notes.md` and say that none is skipped on either system.

## For the developer and the code reviewer

- F1: send, then log.
- F2: the four rows are recommended unit tests; they need no change of the specification.
- F8: the script of unit case 25 of 120 answers `LookError::NoUsableId`; and after command case 61, check that the run says “1 passed”.

## For the person

- **GA2, a real choice.** As designed: after the kill at the end of the grace the wrapper does not look again, so on macOS a process that is being created at that instant can outlive a stop (K-L10 of 120); Linux has no such gap; it costs nothing. The other way: look again after the kill and repeat it. That needs a wait on the clock after the kill, so every stop that ends with a kill lasts one poll longer, five frozen cases (11, 12, 13, 19 of 120; 65 of 121) change through specification review, and the gap becomes narrower without a proof that it is closed.
- **GA3, a real choice, small.** As designed: the result does not say that the group had to be killed; a line in the log of the wrapper does. The other way: a field of `StepResult`, which is a contracts task, a change of a state file and work for 200 and 152; `pero show` could then tell “stopped” from “stopped and killed”.
- **GA1, for information.** When the system cannot tell, every stop lasts the whole grace and then kills. No other reading agrees with the concept, so I do not count it as a choice.
- GA7 (a normal end leaves what the command left) repeats A5 of 120, which is with the person already.

## Unverified in this review

- Everything on Linux (point 10).
- A real `pero wrapper` with the new sequence: none exists yet. The traces of the frozen cases and of cases 1 to 4 are by reading.
- `checked` (TR2) was not run.
- The designer’s numbers for the looks and the kills are read from the output of the prototype, not reproduced.

## Scratch and processes

No process of this review is left: the last look printed nothing. Nothing was deleted. Under `target/`, not committed and left in place (this session deletes nothing; `cargo clean` in the worktree removes them together with the build output):

- `target/dr1-122/`: the three command texts, `run-commands.sh`, `run1.out` (empty) and `cmd/` with six folders of small files.
- `target/dr1-122-frozen-trace.txt`: a list of `grep` lines that I wrote one level too high by mistake.
- `target/design1-122/`: the designer’s, untouched.
