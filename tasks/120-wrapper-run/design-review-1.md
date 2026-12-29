Verdict: changes requested

# 120-wrapper-run: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 120-wrapper-run` of `docs/open-questions.md` at commit 3651be2, against `docs/concept.md`, `CLAUDE.md`, 014 (`pero-platform`), 012 (step result and step state), 011 (`grace`) and 020 (the wrapper, the engine stub, the harness and its frozen tests).

One P1 and three P2 findings are open. No way to signal a foreign process was found in the design (point 1 below); the P2 finding F4 is about a test that would do it if the code under test were wired wrongly.

What was run for this review, all of it without a signal: a scratch program that asks Tokio for a signal listener on runtimes built in three ways (F3); `/bin/sh`, `/bin/dash` and `/bin/bash` with `sleep 1` and with `cd . && sleep 1`, each looked at with `ps` (F1); thirty rounds of the GATE loop, timed (F7). The prototype of the designer was read and not run.

## Findings

### F1 (P1). The wait after the termination signal is not given to the processes of the step

- **Specification:** D4, S6, S10 (list 1), K-L1, A4, section 10.2; `docs/open-questions.md`, A4.
- **Concept and rules:** concept, “Reliability”, Stopping: “a step first gets a termination signal and time to finish its work: 1 minute by default, configurable per step. If the step has not exited, the whole process group is killed”; concept, “Resources and concurrency”, Process group per step; `CLAUDE.md`, design rule “Stopping sends a termination signal, waits 1 minute by default, then kills the whole group”; 011, `Step::grace`: “How long the step has to finish after the termination signal, before its process group is killed”.
- **What is wrong.** By S6 a process of the step that still runs when the shell has died of the signal gets the termination signal and, at once, the kill. For that process there is no wait. The design reads “the step” as the whole group when the signal is sent and as the shell alone when the end is waited for. Which command keeps a shell is decided by the shell of the system and not by the workflow: tried here, `/bin/sh -c 'cd . && sleep 1'` keeps the shell on macOS, and `/bin/dash` with the same text replaces itself with `sleep`; a pipeline, or a script whose long command is not the last one, keeps the shell everywhere. So one workflow stops with a wait on one supported system and without one on the other, and a task that saves its work on the termination signal loses it. That is not “the simplest decision that does not contradict the concept”; A4 contradicts it.
- **What resolves it.**
  1. A4 is not a question for the person any more: the concept answers it. The two tasks of section 10.2 are **not optional**. A platform function that tells which processes are in a process group, and a wrapper task that waits until the group is empty or the grace has passed, are first-version work that the assembly depends on. Section 10.2 says so without the condition, and the main session puts both on the board. The proposed id `015-platform-group-members` is taken: `tasks/015-contracts-log/` exists.
  2. The specification says that 120 delivers an interim behaviour: D4, S6 and K-L1 are marked as such, with the list of what the follow-up changes (S6, S10 list 1, acceptance case 14, unit cases 32 and 37), so that the change of a frozen test is planned and not a surprise.
  3. K-L1 drops “a single command” as a rule, or names the shell: it holds for the `sh` of macOS and is wider under `dash`.
  4. If the designer sees another way to give the whole step its wait with what exists, for example through the output pipes of 121, the specification names it and says which processes it does not cover. The decision is needed before 121 is designed, because 121 must decide the same for a pipe that a process left behind still holds.

  This review does not ask for the wait for the whole group inside 120: the platform crate cannot serve it today, and 120 does not own that crate.

### F2 (P2). Every launcher case waits for the wrapper without a watchdog

- **Specification:** `test-cases.md`, conventions (“The wrapper ends with 0” is `started.wait().await`), case 20 (`status = started.wait().await` right after the request); `spec.md` X10 (“waits only with `wait_for`”), section 7.3.
- **Rules:** `CLAUDE.md`, “Tests and time”: a test may wait for an event of a real process “with a watchdog that only ends a failing test”; 020 H1 and the note of its section 10 for all tasks that use the harness (“wait only through `wait_for`”).
- **What is wrong.** `StartedStep::wait` has no limit. A wrapper that does not end, which is the fault these tests exist to find, hangs the test binary for good: in case 20 at its first wait, in every other launcher case after the result was read. The conventions also contradict X10 and review case 78, so the acceptance test author cannot keep both.
- **What resolves it.** Before `started.wait().await` the test waits with `wait_for` until `pero_platform::process_is_alive` says `Ok(false)` for the id and the start of `started.process()`; that covers a process that has ended and is not collected, so the `await` that follows returns at once. The message of that wait names the process id of the wrapper, which is what X9 asks to be reported.

### F3 (P2). R4 has no test that can pass: Tokio panics where case 68 expects an error

- **Specification:** R4, E3 (second half), U5; `test-cases.md`, case 68.
- **Rule:** `CLAUDE.md`, “Check at least”: the test cases cover every behaviour statement, including failures; code rule “outside tests there is no panic”.
- **What is wrong.** Tried in `target/review-120/`: on a runtime built without the I/O driver, `tokio::signal::unix::signal` does not return an error. It panics with “A Tokio 1.x context was found, but IO is disabled”, on a current-thread runtime and on a local one alike; with the driver it returns `Ok`. So case 68 ends in a panic inside `run_wrapper` for a correct implementation, and R4 is left without a test.
- **What resolves it.** The installation of the listeners is taken as a value, like the sender of K1, and a unit test outside `real` hands in one that fails; the expected result stays that of R4 and E3. Case 68 leaves `real`, and U5 is closed. The documentation of `run_wrapper` says that it needs a runtime with the I/O driver, which the binary has.

### F4 (P2). The ids of the recorder tests are not fixed, so a wrongly wired code under test would signal a real number

- **Specification:** X1, X4, K1, K6; `test-cases.md`, “P is the scripted id” (cases 30 to 48) and “a valid id” (cases 59 to 61).
- **Rule:** section 6 itself (“A breach is a P0 finding”); the task prompt of the main session, safety of every test.
- **What is wrong.** X4 holds only while K1 holds. If a path under test names the system sender and not the recorder, which is the mistake the recorder is there to find, case 61 sends `Terminate` to the process with whatever number the test chose, and every scripted stop sends `Kill` to the group with the number P. The specification leaves both numbers open, and review case 70 comes after the tests have run.
- **What resolves it.** One sentence: the id of cases 59 to 61 and the scripted P are 2147483647, the largest `Pid`, which neither system gives to a process (the ids of Linux end near 4 million and those of macOS near 100 000), as the tests of 014 already do. Then the system answers “no such process” whatever the code does. Cases 53 to 56 are safe as they are: their id is a child that the test holds. Cases 57 and 58 need nothing: 0 is no `Pid`, the platform refuses 1, and the own id is the test itself.

### F5 (P3). A wrapper under test that hangs is never ended, and 7.3 says the opposite

- **Specification:** section 7.3 (“it has no handle that could kill it, and needs none, because every command ends by itself”), X5, X9, section 10.1 (the acceptance harness), U1.
- **Rules:** 020, section 10, note for all tasks that use the harness (a task that needs a step that runs long “designs how its test ends that step, and says so in its specification”); 020 H9, H11 point 2.
- **What is wrong.** The sentence is true for a wrapper that works. A wrapper whose wait is broken, for example the fault that U1 itself names, waits on a test clock that stands still, and after the test has failed its clock file is gone, so it waits for good and reads a missing file a hundred times a second. Before P1 the group kill of H9 ended the wrappers of a failing daemon test; now nothing does, for daemon tests and launcher tests alike.
- **What resolves it.** Say so in 7.3 and in section 11, and add to X9: after a run in which a case failed on the watchdog, look for wrappers before the next run, so that they do not pile up over the ten runs of case 93.

### F6 (P3). Two comments of the frozen harness go out of date; the specification names one

- **Specification:** section 10.1 (the acceptance harness), section 9.
- **Rule:** `CLAUDE.md`, “Tests”: a change to frozen tests goes through specification review.
- **What is wrong.** No frozen code has to change: H15 and cases 44 to 46 hold as they are, and case 46 still records exactly `(Group(pid), Kill)`. Out of date after P1 and X10 are `tests/acceptance/src/daemon.rs` line 119 (“The group of a held daemon is the daemon and the wrappers it started, never a step”) and `tests/acceptance/src/lib.rs` line 13 (“Start `pero` only through [`Sandbox`], and wait only through [`wait_for`]”). In 020 itself, H11 point 2 names the wrappers as members of the group of the daemon.
- **What resolves it.** Section 9 lets the acceptance test author of this task correct these two comment lines in step 2a, comments only, so the freeze records them; and section 5 names H11 point 2 next to A14 as replaced by P1.

### F7 (P3). GATE runs longer than the 30 seconds of X5

- **Specification:** X5; `test-cases.md`, the table of commands, case 94.
- **What is wrong.** Thirty rounds of the loop took 3.36 seconds here, so three hundred take about 34: each round also starts a `sleep`. Case 94 waits “the 30 seconds of X5” and can then still find the wrapper of a GATE.
- **What resolves it.** 250 rounds, or a bound of 35 seconds in X5 and in case 94.

### F8 (P3). “The second kill closes the gap” says more than is true

- **Specification:** D6, S10, A6, section 11.
- **Concept:** “Resources and concurrency”: a timeout kills the whole group.
- **What is wrong.** In list 1 of S10, the usual one, the group is killed once, so the gap of 014 SG4 on macOS is open there. In list 2 a process created in the gap of the first kill is missed again if it is creating a child at the second. After the collection nothing may be sent, so such a process stays, with no timeout. Section 11 names the process that left the group (K-L2) and not this one.
- **What resolves it.** A limit in section 11, and “narrows” in D6. The function of F1 that lists a group would let the follow-up look before it collects and close this too.

### F9 (P3). X7 does not name the commands, and unfinished code is a mutant too

- **Specification:** X6, X7; `test-cases.md`, the last line of “Commands of the integration tester”.
- **What is wrong.** “Only the unit tests outside `real`” depends on a filter that the rule does not give, and the two habitual commands, `scripts/check.sh` and `cargo test --workspace`, run `real::` and build the binary of the acceptance tests from the tree. The rule speaks of a mutation run only; a hand-made mutant of a reviewer and the first draft of the developer change the same conditions.
- **What resolves it.** X7 gives the command (`cargo test -p pero-wrapper --lib -- --skip real::`), forbids the other two on a tree that holds a mutant, and says that the tests outside `real` are green before `real::` and the acceptance tests are run for the first time and after every change to the code of sections 5.5, 5.7 and 5.8.

### F10 (P3). C3 promises the default action “for every signal”

- **Specification:** C3; cases 9, 66, 67.
- **What is wrong.** The start of a program resets the signals that the wrapper handles, and `std` resets SIGPIPE and the mask. A signal that the wrapper inherited as ignored, such as SIGHUP under `nohup`, stays ignored in the command, and nothing in the crate can change that without the platform crate.
- **What resolves it.** C3 names SIGTERM and SIGPIPE, which the cases test, and section 11 names the rest.

### F11 (P3). What D2 rests on is not written down

- **Specification:** D2, R2, R4, K2, section 7.3; 020 H11 point 5.
- **What is wrong.** The system keeps an ended child only while its parent neither ignores SIGCHLD nor waits for “any child”. The design is sound here, because R2 installs a handler before the shell is started and R4 starts nothing without it, but D2 does not say that it depends on this, and K2 and review case 71 do not forbid it. In the acceptance tests, the launcher cases make Tokio install its SIGCHLD handler in the test process, where 020 H11 point 5 says that tests install none; a handler does not make the system collect a child, so H15 holds, and 7.3 should say that.
- **What resolves it.** One sentence in D2, one item in K2 and in case 71 (no ignoring of SIGCHLD, no wait for any child, the Tokio `Child` of the shell is not dropped before it is collected), one sentence in 7.3.

### F12 (P3). S1 (a) does not say how the end of the shell is learned outside a stop

- **Specification:** S1, S7, K6, K-L8.
- **What is wrong.** K6 offers “look” and “collect” for every path. If the running state used the look of S7, the program of K-L8 on Linux would look ended and never be collectable, and the wrapper would wait for a notification while the deadline and a stop request went unseen. The prototype uses `try_wait` there, which is right.
- **What resolves it.** S1 (a) says that it is `try_wait`, and that the look of S7 belongs to the stop sequence only.

### F13 (P3). The stop handle: one thread, and two paths without a case

- **Specification:** Q2, Q4, K3, K-L6 (“`Stopper` has no such window”), U3; cases 53 to 55.
- **Rule:** `CLAUDE.md`, “Async runtime”.
- **What is wrong.** The claim holds on one thread, where the look at the held state and the send are not separated by a wait, and where the collection and the clearing of the state happen in one poll. `StartedStep` stays `Send`, so the shared state will be `Send` too, and nothing says that a `Stopper` is not used from another thread. Q2 does not say that the state is cleared in `Drop` before the Tokio `Child` is dropped, which matters because Tokio collects a dropped child later by itself. Q4 (“the spawn gave no id”) and K3 (“`Pid::new` refuses that id”) have no unit case.
- **What resolves it.** Say that a `Stopper` is not `Send`, or that the look and the send, and the collection and the clearing, are each one step that cannot be divided; add the order of `Drop` to Q2; add the two cases with a scripted id, or mark them as checked by review case 72.

### F14 (P3). A wrapper that writes to a terminal from a background group

- **Specification:** D1, N2, S9, S11.
- **What is wrong.** After P1 the wrapper of a daemon started by hand in a terminal is in a background process group. With `stty tostop` a log line of the wrapper stops it (SIGTTOU), and its step runs on unwatched. N2 covers a write that fails, not this.
- **What resolves it.** A limit in section 11.

## The points the main session asked about

**1. Safety of the design itself. No way to signal a foreign process was found.**

| Where | Target | Where the id comes from | Why it cannot be another process |
| --- | --- | --- | --- |
| S2, S4, S6 | Group P, process P | `Child::id()` of the shell, read once at its start (K3) | Sent only while the shell is not collected (D2, K4, S8, E6) |
| Q3 | Process W | The id that the spawn of the wrapper gave | Sent only while the `StartedStep` is held (Q2, Q4) |
| L3 | Process of a `ProcessRef` | A step state file | Checks 1 to 4 of L3, then one termination signal for one process |

- **0, 1, negative.** `Pid::new` refuses 0 and what is above the largest id; `send_signal` refuses 1 for both targets and repeats the refusal next to the call (014 SG3, `kill_argument`); the negation is made in one place of the platform crate, from an id of at least 2. L3 refuses 1 and the own id before anything else is read.
- **The group of the daemon, the group of the wrapper.** Nothing builds `SignalTarget::Group` from W or from the id of a daemon (K5). The group P exists when the spawn returns, on both paths of `std`, as 020 H11 point 3 argues.
- **A reused id between the end of the shell and the second group kill.** Closed on both systems, by reading. An ended child that its parent has not collected keeps its process id: Linux frees the id only when the task is released by the wait, and macOS skips, when it looks for a free id, every id of a process, ended ones included, and every id that is in use as a process group. This is the premise that 020 H11 point 2 already rests on; it was not tried here. The sweep of S6 is sent between “seen as ended” and `try_wait`, so the shell is held; after the collection, and after an error of `try_wait`, nothing is sent. The only ways to lose a held child without a wait are an ignored SIGCHLD and a wait for any child; the design does neither (F11 asks to write that down).
- **A process that moved itself into the group P.** Possible only for a process of the same session that asks for it, which is a step of this daemon. Not a foreign process.
- **`request_stop(&ProcessRef)`.** The window of K-L6 is real and stated: one termination signal for one process, if the system gives out the very same id within microseconds. A wrong state file would be believed: the function cannot know that a process is a wrapper, only that it is the recorded one. That is trust in the data root, which only the daemon writes.

**2. Section 6.** Complete enough to work by, and each rule but X7 and X8 has a review case or a command. Every refusal case is a unit test with a recorder outside `real`, and with the recorder the system is not called at all. Two gaps: F4 (the numbers), which is the one place where “fails before the system is called” depends on the code being wired right, and F9 (the commands and the order). **Mutants:** they need not be forbidden altogether. Under X7 a mutant runs only tests in which the product never holds the system sender, so it can change every condition and still send nothing; with F4 that stays true even for a mutant that breaks the wiring. A mutant must never meet `real::`, the acceptance tests, `scripts/check.sh` or `cargo test --workspace`.

**3. The groups.**

- **(a) The harness.** P1 touches the text of 020 W1, A14, A18, H11 point 2 and the note for 232, and the effect of H9: the group kill of a dropped `Daemon` now reaches the daemon alone. H15 and cases 44 to 46 are untouched, and no frozen code has to change; two comment lines go out of date (F6: `daemon.rs` line 119, `lib.rs` line 13). The 43 tests of 020 do not look at the group of the wrapper. **Yes, a failing or a killed test can now leave a wrapper and a step running**: before P1 the wrappers of a daemon test died with the group of the daemon and only the step lived on; now both live until the command ends. For 020’s commands that is at once. For this task’s commands it is at most about 30 seconds (34 for GATE, F7), not “within seconds”; after a passing test nothing outlives it by more than the second of BACKGROUND. A wrapper started through `launcher` was never in a group that the harness holds. A wrapper that works always ends with its command, also when its test was killed. A wrapper that hangs is ended by nothing (F5), and the test that waits for it hangs too (F2).
- **(b) The service.** Under systemd the process group plays no part: systemd kills by control group, `KillMode=process` is what keeps wrappers and steps alive, and leaving the group of the daemon neither helps nor harms. Under launchd the default clean-up is by the process group of the job, so P1 takes the wrappers out of its reach, as 020 already did for the steps; `AbandonProcessGroup` in the setup of 232 would do the same once more. So the design is compatible with the concept on both systems, by reading. The proof is the failure test of 232 and 301, as the concept places it; U6 stays unverified here and this task does not rest on it.

**4. The stop sequence.**

- **“At most twice”** is enough for what the wrapper can know: one kill of a group reaches every member at that moment, Linux has no gap, and a loop “until nobody is left” is impossible without listing the group and unsafe after the collection. What can survive: a process that left the group (stated, K-L2), a process of another user (stated, K-L3), and a process that is being created when the kill arrives on macOS, which is **not** stated and is less closed than D6 says (F8).
- **A4 contradicts the concept: P1, finding F1.** The two follow-up tasks are not optional.
- **A5 is allowed by the concept.** The concept kills the group “on cancel or timeout” only, and for a normal end says that the wrapper waits for the command and writes the result. Killing after every step would also break a step that starts a local job on purpose, which the start and poll steps of `docs/later.md` do. It is rightly kept as a question for the person, and 121 must decide what a pipe held by such a process means.

**5. The stop request.** Sound. SIGTERM is the only thing that reaches a wrapper after a daemon restart, and it is private to the crate. With the order of R2 a wrapper that the signal ended has started nothing, and both outcomes of case 20 are right. `request_stop(&ProcessRef)` sends nothing unless the same call has just seen the same id with the same start; “unknown” is an error and sends nothing; another process with that id gives `NotSent`. The gap is K-L6. A SIGTERM from the system, or from `systemctl kill`, which signals the whole control group, is taken as a stop request too; the note for 200 to 203 says so.

**6. Time.** The deadline and the grace are on the one clock, the two-step moves with `term.txt` in between make cases 11, 13 and 19 exact, and case 13 does tell a grace counted from the deadline from one counted from the signal. No timed case waits for time to pass. Each depends on real time in one way that cannot be avoided: the command’s own end after 30 seconds must not come first, so a machine that stalls that long gives a failed assertion, not a hang. What ends the step if the wrapper never stops it: the step itself, by X5. What can hang: `started.wait().await` (F2).

**7. The result file.** One writer, written once through `write_atomic` after the shell is collected, `ended_at` read after the collection. Nothing is written when the wrapper is killed (the command then runs on, K-L5), when SIGTERM ends it before it listens (nothing was started), when its input is not a step, when `try_wait` fails, or when the write fails; `not_started` is written when the shell or the listeners cannot be started. The step travels on standard input, the only argument is `wrapper`, and the log holds neither the command nor the environment.

**8. Unverified points.**

| Point | By reading | The developer verifies first |
| --- | --- | --- |
| U1, Linux | Sound. Linux marks the child as ended before it notifies the parent, and 014’s case 40 ran on Linux. If the notification came first, a stop would still end at the end of the grace. The test commands end in a builtin or an explicit `exec`, so a shell that replaces itself with its last command, as `/bin/dash` does, runs them alike | Case 92 locally. The commands under `/bin/dash`, which macOS has. The first real Linux run is the pull request check: expect that a red check there is possible |
| U2, the clock file | Sound: the binary builds its runtime with the timer and the I/O driver, and the file clock polls | Acceptance cases 5, 6 and 9 with the real binary, before the rest |
| U3, `Stopper` | Sound on one thread (F13) | Unit cases 53 to 55, with the recorder, before any acceptance case that uses a stopper |
| U4, macOS orders | Sound: S8 rests on “the notification does not come before the child can be collected”, which Tokio’s own wait rests on too | Unit case 42, then case 93 |
| U5, the listener | **Not sound: it panics (F3)** | The new test of F3 |
| U6, launchd | Not needed by this task | Nothing; 232 and 301 |

**9. Test cases.** The counts are right: 22 acceptance, 40 unit, 11 review, 5 command. Every statement of section 5 has a case and every case names its statements; without a unit case are Q4 and K3 (F13), and R4 has one that cannot pass (F3). The acceptance cases can be written from the specification alone. The helper keeps the rules of section 10 of 020 (a file of its own, two lines in `lib.rs`, H11 and H15 untouched) except “wait only through `wait_for`” (F2); X10 widens “start `pero` only through `Sandbox`” on purpose.

**10. Size.** About 1 900 lines in one crate and one test target. It fits one pull request.

## For the person

- A4 is answered by the concept (F1); what is asked of the person is only to see the two new tasks on the board.
- A5 stays a question: leave processes that a command left behind after a normal end, or kill the group after every step.
- The stop sequence runs on Linux for the first time in the pull request check.

## Unverified in this review

- Everything on Linux; what is said about Linux, about launchd and about how the two kernels give out process ids is from reading.
- That the `dash` of the Linux runner replaces itself with the last command as the `/bin/dash` of this Mac does.
- The prototype was read, not run.

## Scratch and processes

- `target/review-120/` in this worktree: the scratch program of F3 with its build output. It is under the ignored `target/`, in no commit, and `cargo clean` removes it together with `target/proto-120/`.
- No process is left: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"`, `pgrep -fl "review-120"` and `pgrep -fl "proto-120"` found nothing.
