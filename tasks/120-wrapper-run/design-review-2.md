Verdict: approved

# 120-wrapper-run: design review 2

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 120-wrapper-run` of `docs/open-questions.md` at commit f84abb2, as the difference to 69a3af6, against `docs/concept.md`, `CLAUDE.md`, design review 1, 014 (`pero-platform`), 020 (the wrapper, the harness and its frozen tests) and the code that 020 merged.

All fourteen findings of review 1 are closed. No P0, P1 or P2 finding is open. Seven new P3 findings follow (F15 to F21); none of them touches an acceptance case in what it asserts.

What was run for this review, all of it without a signal:

- The command LEFTOVER with `sleep 2` in place of `sleep 25`, under `/bin/sh` and `/bin/dash`, looked at with `ps`: `shell.txt` holds the shell, `child.txt` holds the subshell, the `sleep` is a child of the subshell, in both shells.
- A scratch program, `target/review2-120/`, that names no function that signals. With Tokio 1.55.1 on macOS: (1) a child of `tokio::process` that nobody awaits stays an ended, uncollected child after `process_is_alive` says `Ok(false)`, 20 of 20, and `wait` then returns within a millisecond; (2) it stays so while the runtime runs and collects another child, 20 of 20; (3) with the lock of Q6 taken inside each poll, a request made while a `wait` is pending is recorded as sent, and one made after the `wait` is not.
- A comparison of the statement numbers and case numbers of the two iterations.

The prototype of the designer was read and not run.

## The findings of review 1

| Finding | Level | State | Where it was checked |
| --- | --- | --- | --- |
| F1. The wait is not given to the processes of the step | P1 | Closed, by the way out that review 1 named | The interim is marked in the head of the specification, D4, S3, S6, S10 list 1, the note under E7, K-L1 and K-L8. A4 is answered by the concept in section 12 and in `docs/open-questions.md`. 10.2 names 017 and 122 without a condition. K-L1 names the shells. D4 says why the pipes of 121 are not a way. No acceptance case asserts the interim: point 2 below. Leftovers: F16, F17 |
| F2. Launcher cases wait without a watchdog | P2 | Closed | WH2, WH3, X10, the conventions, case 20, review case 78. Tried in the scratch program: point 3 below |
| F3. R4 has no test that can pass | P2 | Closed | K7, R2, R4 with the exact text, E3, 4.5, case 68 outside `real`, review case 82, the last example of section 8 |
| F4. The ids of the recorder tests are not fixed | P2 | Closed | X11, X4, cases 23, 30 to 48, 59 to 62, review case 83. Every case was gone through: point 3 below |
| F5. A hung wrapper under test is never ended | P3 | Closed | 7.3 “When a launcher test fails”, K-L13, X9, cases 93 and 94. Leftover: F20 |
| F6. Two comments of the frozen harness go out of date | P3 | Closed, in another way than review 1 proposed, by the decision of the main session | The comments stay. Section 9 says so; 10.1 quotes both with file and line (`daemon.rs` line 119 and `lib.rs` line 13, both checked) and passes them to the next task that changes the harness. 10.1 lists every replaced text of 020, H11 point 2 included |
| F7. GATE runs longer than X5 allows | P3 | Closed | 200 rounds, `sleep 25` everywhere, X5 states the longest |
| F8. “Closes the gap” | P3 | Closed | D6 “narrows”, K-L10, A6 |
| F9. X7 names no commands | P3 | Closed | X7, case 95, the last line of `test-cases.md` |
| F10. C3 promises every signal | P3 | Closed | C3, R8, K-L11, A3 in `docs/open-questions.md` |
| F11. What D2 rests on | P3 | Closed | D2, K2, review case 71, 7.3 “Tokio in the test process” |
| F12. How the end is learned while running | P3 | Closed | S1 (a), case 39 |
| F13. The stop handle | P3 | Closed | Q6, Q2, 4.2, K3, cases 23, 24, 25, 54, 55, 69, review case 81. Leftover: F15 |
| F14. A wrapper in a background group of a terminal | P3 | Closed | K-L12 |

In each of them the statements, the examples and the cases agree, with the small exceptions of F17 and F21.

## New findings

### F15 (P3). No case makes a stop request while `StartedStep::wait` is pending

- **Specification:** Q2, Q3, Q6; unit cases 53 and 56; acceptance cases 17, 19 and 20; review case 81.
- **Rules:** `CLAUDE.md`, “Async runtime” (everything on one thread); the check that the test cases cover every behaviour statement.
- **What is wrong.** By Q2 a step is held until `wait` returns, so a request that is made while a `wait` has been polled and is pending must be sent. That is how the engine will use the two: one task awaits the end of the step, another task of the same thread stops it. Every case makes its request before `wait` is polled for the first time. A `wait` that keeps the lock of Q6 across its await, and does not take it inside each poll as Q6 says, passes every unit and acceptance case and then blocks the one thread of the daemon at the first stop of a step that is waited for. Only the reading of review case 81 would find it.
- **What resolves it.** One unit case outside `real`, with a recorder: a stand-in that ends only when the test lets it, by a file and a bounded loop as GATE has it; poll `wait` once, which is pending; `request_stop()` returns `Ok(Sent)` and leaves one record; let the stand-in end; `wait` returns its code. Unit tests are not frozen, so the developer can add the case without a new design iteration.

### F16 (P3). The notes for other tasks do not say that no frozen test may assert the interim

- **Specification:** section 10.1, the notes for 121, for 200 to 203 and for all tasks that use the harness; D4; 10.2.
- **Rules:** `CLAUDE.md`, “Tests” (a frozen test changes only through specification review); concept, “Reliability”, Stopping.
- **What is wrong.** This task keeps its own frozen cases free of the interim. 122 depends on 121 and 017, so 121 and the engine tasks may freeze their acceptance tests before 122 is built. A case of theirs that stops a command whose process outlives its shell, and asserts when that process is killed or what `ended_at` is, would freeze the interim, and 122 could then not be built without a change to a frozen test.
- **What resolves it.** One sentence in those notes: until 122 is merged, a test that stops a step uses a command that is one process, or one whose shell waits for its children, or lets the grace pass while the shell runs, or asserts only what both designs give, as case 14 does. The main session can pass this on now, with the notes as they are.

### F17 (P3). The marks and the table of the interim are not complete

- **Specification:** the head (“Every statement that carries it is marked”), D4, S4, S8, T6, D6, the first two examples of section 8, the note for 121 in 10.1, the table of 10.2; unit cases 33, 35 and 40.
- **What is wrong.** The seven places that the designer names are marked. Not marked, and touched by 122 all the same: the condition of S4, which the table of 10.2 names; S8 (“after the sweep”); D6 and A6 (“once when the wrapper sees that the shell has ended”); the two examples, which show the kill at once. The table leaves out T6, which gets a third moment to wait for when 122 polls on the clock, and the scripted cases that read the pending sleep during the grace (33, 35 and 40). In the note for 121, “When the shell is collected, the group has been killed (S4, S6)” does not hold on the paths of S9 (list 3) and of K3, where no kill is sent. No acceptance case sees any of this.
- **What resolves it.** Mark or list them; in the note for 121 add K-L4 to the processes that can still hold a pipe.

### F18 (P3). What 017 is asked for has two gaps

- **Specification:** section 10.2, 017.
- **What is wrong.** (a) The tests that are asked for do not name the one state that 122 exists for: a group whose leader has ended and is held while another member runs, where the answer must be “yes”. (b) Nothing asks 017 to say whether one look can miss a process that a member is creating at that moment. On Linux a pass over `/proc` is not one moment. 122 collects the shell on a “no”, so such a miss would leave K-L10 open where 10.2 says that 122 can close it.
- **What resolves it.** Two sentences in 10.2.

### F19 (P3). The unit tests of `real` change the signals of the test process, and X9 does not find a hung unit test

- **Specification:** 7.2, X6, X9, R2 (“The listeners stay for the life of the process”), case 94.
- **Rules:** `CLAUDE.md`, “Cleanup”.
- **What is wrong.** A test of `real` calls `run_wrapper` inside the unit test process. By R2 that installs handlers for SIGTERM and SIGCHLD there, and Tokio keeps them for the life of the process, so from then on a termination signal does not end that test binary. 7.2 says that such a test can wait without an end when the wait of the wrapper is broken. The two patterns of X9 and of case 94 do not match a unit test binary, so a session that ends its command by a time limit leaves it behind unseen.
- **What resolves it.** Say so in 7.2, and add the test binary of the crate (`pero_wrapper-`) to the look of X9 and of case 94.

### F20 (P3). A wrapper that is left keeps the standard error of the test run open

- **Specification:** 7.3 (“one line on the standard error it inherited from the test”), X9, K-L13; 020 W1.
- **What is wrong.** A wrapper started through `launcher` inherits the standard error of the test process. When a session pipes the output of the test run into another program, that pipe does not end before the wrapper does: up to 25 seconds after a failed run, and never with a wrapper that hangs. The command then looks hung although the tests have ended, which is the moment X9 is written for.
- **What resolves it.** One sentence in X9: the output of the runs of case 93 goes to a file and not into a pipe, or the symptom is named there.

### F21 (P3). Small inaccuracies

- **Specification:** `test-cases.md`, the paragraph under the commands, case 14, the table of statements; `spec.md`, section 9, X5.
- **What is wrong.**
  - “every other command ends in a builtin”: WHO ends in `ps`. Nothing depends on it: its four files come out the same whether the shell runs that last `ps` as a child or becomes it. 7.4 of the specification has it right.
  - Case 14 names S4 under “Checks”, and the table of statements does not list it there. In this task case 14 never carries out S4.
  - Section 9 moves into `real` “those that start a real process”; X6 and case 63 move all six tests of 020, which is the rule.
  - X5 bounds GATE in rounds, not in seconds: on a loaded machine 200 rounds can take more than the 23 seconds measured.
- **What resolves it.** Wording.

## The points the main session asked about

**1. The fourteen findings.** The table above.

**2. The interim (F1).**

- **The marks.** D4, S3, S6, S10 list 1, the note under E7, K-L1 and K-L8 each say “Interim”. What is not marked is in F17, and none of it reaches a frozen test.
- **10.2 for 017.** Exact enough to design from: the question and its three answers, that it only reads, who is a member (not an ended process that waits to be collected, not one that left the group), the process of another user, the cost on Linux, the program whose first thread has ended, the tests. Two gaps: F18.
- **10.2 for 122.** The table names D4 and A4, S3, S4, S6, S9, S10 list 1, the rows of E7, K-L1 and K-L8, and the unit cases. What it leaves out is in F17.
- **“No acceptance case asserts the interim” is true.** Every case that stops a step, read against the behaviour of the concept, in which the wait ends when no process of the group is left or the grace has passed:

  | Case | Command | With the behaviour of the concept |
  | --- | --- | --- |
  | 9, 15, 17, 18 | `exec sleep 25` | One process. When it has ended the group has no member, so nothing is waited for: the same exit and the same `ended_at` |
  | 20 | EARLY | One process, or a wrapper that started nothing: the same two outcomes |
  | 10 | TRAP | The trap waits for the `sleep` before the shell exits, also when the `sleep` has gone first. When the shell has ended the group is empty: `exited 7` at `T0 + 60 s` |
  | 11, 12, 13, 19 | STUBBORN | The shell runs until the grace has passed; the kill comes then in both designs: `signaled 9` at the same time |
  | 14 | LEFTOVER | The shell dies of the signal. The test moves the clock only after it has seen that, so the exit is `signaled 15` in both. This task: the child is killed at once, and `ended_at` is `T0 + 60 s`, or `T0 + 70 s` when the test was faster. The concept: the child is killed when the grace has passed, `T0 + 70 s`. Both are allowed, and `survived.txt` is absent in both |

  Case 14 needs its second move of the clock for the behaviour of the concept, and has it. It cannot tell the two designs apart, so 122 adds a case of its own and changes none.
- **Is a merged 120 with this one marked difference acceptable until 122? Yes.** Review 1 did not ask for the full wait inside 120, because the platform crate cannot serve it and 120 does not own that crate. The difference is written down as a difference and not as an assumption, the two tasks that end it are not optional, and no frozen test holds it. In main it cannot be reached through the product until the engine tasks pass a timeout or a stop request: the engine stub of 020 does neither, so only a termination signal from outside reaches the stop sequence. 020 set the precedent with its D7. Two conditions: 300-assembly depends on 122, which I take from the message of the main session and did not read on the board; and no other task freezes the interim meanwhile (F16).

**3. What is new.**

- **`wait_wrapper` (WH1 to WH4, X10).** It learns the end of the wrapper by looking: `process_is_alive` over the id and the start of `StartedStep::process()`. The wrapper is a child of the test process that nothing has collected, because Tokio collects a child only when its `wait` is polled or its `Child` is dropped; so the id cannot name another process, and `Ok(false)` means “ended”. The `wait` that follows finds an ended child. Both were tried on macOS (above). On Linux Tokio waits through a descriptor of the process; the first poll may be pending for one turn of the runtime and no longer, by reading. A test that fails leaves its wrapper and its step: a wrapper that works ends with its command, at most 25 seconds after the command started, with the code 1 when the sandbox is gone; a wrapper that hangs stays until a person ends it. That is what 7.3, K-L13 and X9 say. When a case fails on the watchdog of 60 seconds, every command has ended long before, so a wrapper that is still there is a hung one. The helper keeps the rules of section 10 of 020: a file of its own, two lines in `lib.rs` (which stay in order under `rustfmt`), one line in `Cargo.toml`, no signal, H15 untouched. `wait_wrapper` adds one wait of the kind that H1 of 020 already allows, a wait for a child that is known to have ended.
- **K7.** The product path is the tested one except for one small function, the one that names `tokio::signal::unix::signal`. Cases 52 and 68 run the code of R2 with an installation of their own; the tests of `real` and every acceptance case run it with the installation of the system. A wrong installation in the product cannot go unnoticed: without the listener for SIGCHLD no wrapper sees the end of its shell and every acceptance case fails on the watchdog; without the one for SIGTERM cases 17, 18 and 19 find no result.
- **X11.** 2147483647 is no process and no process group on either system: the ids of Linux end at 4 194 304 at most (the upper limit of `pid_max`), those of macOS at 99 999, and the negation fits the type. 014 already sends real signals to it in its frozen case 49. Every unit case follows the rule: 30 to 48 and 25 are scripted over the fixed id or over none; 23 and 59 to 61 use the fixed id; 24 uses none; 53 and 56 use a child that the test holds; 54 and 55 send nothing; 57 ends at `Pid::new`; 62 only reads; 63 to 66 stop nothing. One case can reach the real sender with another id, and only after two faults at once, a wrong wiring and a missing refusal: case 58 with the own id, which is the test process itself, as X11 says. In the acceptance tests every request is for a wrapper that the test holds (cases 17 to 20), and a wrapper signals only the group of the shell it holds.
- **Q6.** There is one lock, not two. The rule of one thread does not need it; keeping `StartedStep` `Send`, as section 4 promises, does, because a held state that is shared and `Send` needs a lock or atomics, and atomics cannot make the look and the send one step. A `Stopper` that is not `Send` would do too and would take `Send` from `StartedStep`, which nothing in the workspace needs today. The choice is the careful one and costs one uncontended lock per poll and per request. It contradicts nothing: `CLAUDE.md` says that shared state need not be `Send`, not that it must not be. It is sound: the wrapper process is collected only inside a poll of `wait` or after the drop, both under the lock or after the held state has ended. It is not held across an await when it is taken inside each poll, as Q6 says and as the prototype and the scratch program do. Nothing but review case 81 guards that: F15.
- **The commands.** Each ends by itself: 25 seconds for SLEEP, TRAP, STUBBORN, LEFTOVER and EARLY, 200 rounds for GATE. None depends on the shell replacing itself: SLEEP, EARLY and the child of STUBBORN say `exec`; TRAP, STUBBORN, LEFTOVER and GATE end in a builtin; WHO does not care (F21). By reading they behave alike under `bash` as `sh` and under `dash`: a trapped signal ends the `wait` builtin and the trap runs afterwards in both; the `wait` inside the trap of TRAP waits for the `sleep` or finds it gone; a subshell that ignores the signal hands that on to what it starts. The trap of every command is set before `ready.txt` is written.
- **Case 67.** What it checked, a stop at once with a timeout of `0s` and the exit `signaled 15`, is acceptance case 15 under the watchdog, and S2 and S6 are in the scripted cases. T4 has no unit case now, which is acceptable: it follows from T2 and T3.

**4. Nothing sound was lost.** No statement and no case changed its number; new are K7, Q6, X11, WH1 to WH4, K-L10 to K-L13, U7, U8 and the cases 23 to 25, 81 to 83 and 95; 67 is withdrawn and keeps its row. The counts are right: 22 acceptance, 42 unit, 14 review, 6 command. Every statement of sections 5 and 6 and of 7.3 has a case, X8 excepted, as stated, and every case names its statements. The old cases 54 and 55, which asked a stopper to send for an id that was free, are replaced by a look at the held state and by case 23 over the fixed id; together they check the same. About 2 050 lines in one crate and one test target: one pull request.

**5. The texts of 020 that are replaced.** No frozen test asserts any of them. The only assertion about a process group in the 43 tests of the skeleton target is case 16, the step against the daemon, which holds. Cases 33 and 34 look at the daemon alone. The harness cases 44 to 46 are untouched, because `daemon.rs` does not change. No frozen test looks at the dependencies of the acceptance crate or at the Tokio features of `pero-wrapper` beyond the ban on the multi-thread runtime. The six unit tests of 020 in the crate compare no fixed text of the document: they write it with the type and hand on what the launcher wrote, so the new member `grace` does not break them.

## For the person

- 120 is merged with one marked difference to the concept: until 122, a process of a step that outlives its shell is killed without the rest of the wait.
- A5 stays a question: leave what a command left behind after a normal end, or kill the group after every step. Acceptance case 16 freezes the first answer.
- The stop sequence runs on Linux for the first time in the pull request check; a red check there is possible.

## Unverified in this review

- Everything on Linux: the stop sequence, `wait_wrapper` with the way Tokio waits there, the `dash` of the runner.
- The board: that 017 and 122 are on it and that 300-assembly depends on 122 is taken from the message of the main session.
- The upper limits of the process ids are what is known of the two kernels (`PID_MAX_LIMIT` of Linux, `PID_MAX` of macOS); they were not looked up or measured here.
- What the commands do when they are signalled is from the notes of the designer; here only LEFTOVER was run, without a signal. The time of GATE was not measured again.
- The prototype of the designer was read, not run.

## Scratch and processes

- `target/review2-120/` in this worktree: the scratch program, a copy of the `Cargo.lock` of the prototype, its build output and the folder `scratch/`. It is under the ignored `target/`, in no commit, and `cargo clean` removes it together with `target/proto-120/` and `target/review-120/`.
- No process is left: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"`, `pgrep -fl "review2-120"`, `pgrep -fl "proto-120"` and `pgrep -fl "review-120"` found nothing.
