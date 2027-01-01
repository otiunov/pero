Verdict: changes requested

# 203-engine-rerun-attention: design review 1

Reviewed: `spec.md`, `test-cases.md` and `notes.md` of the design commit `3fd3343`, and the section `## 203-engine-rerun-attention` of `docs/open-questions.md`; against `docs/concept.md` (“Process tracking”, the statuses, “Resources and concurrency”), `CLAUDE.md`, the merged engine, the two clocks, the wrapper, the file store, the contract types, and the specifications and reviews of 200, 201 and 202.

The design is careful and most of it stands. The split is right, the departure from the row on RC1 is right, and the interface compiles against every frozen stand-in (shown by a probe, ruling 5). Three P2 findings are open. Two are about the one decision with the highest cost if wrong, when the daemon may start a command a second time by itself. The third is a procedure of the test fixture that contradicts the numbers of seven rows. Each is closed by a few sentences; nothing of the structure has to move.

## Findings

### P2

**F1. A loss by the time rule counts as certain, so the daemon can start a safe step again while its first command runs.** `spec.md` LS1 (“or because the time is up”), A4, K3; against D8 of the same file (“Certain means that the wrapper is known to be gone”) and the concept, “Process tracking”: “No file and the process is dead: the step is lost”, which is the only loss the concept lets the daemon retry by itself.

- D8 and LS1 disagree. When the time is up, nothing is known about the wrapper: the rule infers its end from a clock.
- K3 already names two ways in which the inference is wrong (a system clock set back before the first blind look; a wrapper that is held). There is a third that the specification does not name: WA4 says that a look that finds the process alive does not set the count back, so a wrapper that was seen alive at one look and cannot be asked at the next is lost at once when the count has passed (case 25, third row). With a safe step that is a restart two seconds after the wrapper was seen alive.
- None of this can be shown by a test (U6).
- What the other choice costs is small. An attempt is blind only when a daemon died between the two `running` writes of a start (200 A5, A6), when the platform could not name the process, or when the liveness call fails; such a step then needs a person once.

Resolve: a loss by the time rule is never certain. That is the choice (b) that A4 already words: one clause of LS1, D8 left as it is, K3 reworded (what remains of it is a `lost` record that can be early, not a second command), A4 in `spec.md` and in `docs/open-questions.md` with (b) as the default and (a) as the choice the person can take, and the third form of case 22 turned into `a lost`, `run needs_attention`. WA4 can stay as it is once its loss cannot lead to a restart. Ruling 3 has the reasons in full.

**F2. A look that answers a storage error ends the watch as “a result is there”, and the loss counts as certain.** `spec.md` WA1 (“Every answer but `Ok(None)` ends the watch: a result is there, whether or not it reads”), WA7, LS1 (“because a result is there that does not read”); `crates/pero-state/src/file.rs`, `read_document`; `crates/pero-state/src/error.rs`, `ReadStateError`.

`RunStore::step_result` has three kinds of error. `Document` and `Misplaced` say that the file is there. `Storage` says that the storage refused the read: too many open files, an input or output error, a path that cannot be opened. It says nothing about a result. Under WA1 one such refusal, at any of the looks of a watch that can last for hours, ends the watch of an attempt whose wrapper lives; WA7 reads once more, a moment later, and most likely gets the same refusal; the attempt is written `lost`; LS1 calls the loss certain; a safe step is started again at once, beside its first command, with no clock involved. For a step that is not safe it is a run that needs attention for no reason, and the result that the wrapper writes later is never read (200 T3). In 200 the same read comes after the wrapper has ended, so there it is harmless; in a watch it is not.

Resolve: a look that answers `ReadStateError::Storage` is a look without a result. The liveness and the time rule decide as WA2 to WA5 say, and the refusal is logged once for an attempt, as WA12 does for an unknown liveness. Only `Ok(Some)`, `Document` and `Misplaced` end a watch as “a result is there”. A storage error at the read of WA7, after the watch has ended, stays what 200 E4 says. One case: the path of the result is a directory (a refusal that root gets as well), the process is alive, some waits pass and nothing is written; the directory is removed, the result is written, and the attempt ends with it.

**F3. The fixture's “a wait of the watch passes” leaves the engine's look unmade, and seven rows count on it.** `test-cases.md`, “The fixture of `engine_adopt`”, the entry “A wait of the watch passes”; `spec.md` TA6; `crates/pero-contracts/src/clock.rs`, `ManualClock::wait_for_pending` and `pending_sleeps`.

One wait is “await `wait_for_pending(k)`, then `advance(WATCH_POLL)`”. After the last `advance` the run task has not run yet: the look of that moment is made only when the test awaits again. A row that then changes the script of a process, or writes a result, and lets “one wait pass” therefore gives the engine the change one look early. The engine ends the watch at that look, no sleep is pending any more, and the `wait_for_pending` of the last wait ends in the watchdog. Read as written, these rows fail for a correct engine, and their numbers do not fit:

- Case 25, second row: the look at T0 + 110 s already sees “gone”, so `ended_at` is T0 + 110 s and not T0 + 112 s.
- Case 25, fourth row: the first blind look is the one after the 70th wait, so `ended_at` is T0 + 366 s and not T0 + 368 s.
- Case 35, first row: the questions of P1 are 4 and not 5.
- Case 36, second row: `notify_failed.0 lost` is written before the last wait.
- Case 22, second form: the result is found at the look after the tenth wait.
- Case 17, fourth row, and case 18, third form: the result is on disk before the first look, so no sleep is ever pending.

The numbers show which order is meant, but the acceptance test author writes these tests before there is an engine to run them against, and they are frozen. The fixture has the remedy for one situation only (“Where a case then says that nothing was written”), which covers case 13 and the third row of case 25. Resolve: one sentence in the fixture, for example “before a test changes the script of a process or writes a result for an attempt that is watched, it awaits `wait_for_pending(k)` once more, so that the engine has made the look of that moment”, or the same in each of the seven rows.

### P3, for the backlog

They do not block. Most are one sentence, and iteration 2 can close them on the way.

**F4. A known limit is missing: a wrapper that was killed leaves its command running.** `spec.md` section 14, D8; concept, “Process tracking”. “The wrapper is gone” is what the concept asks for, and it is not “the command is gone”: the command runs in its own process group, and when the wrapper dies without ending it (a kill signal, memory pressure), the group goes on. The daemon then restarts a safe step beside it. The group of the command is recorded nowhere, so 203 cannot see it. Add it to section 14 and to the entries for the person; closing it is a contracts and wrapper task.

**F5. After a wait that failed, the result is not read again after the answer “gone”.** `spec.md` LS1 (“the engine asks `is_alive` once, after 200 E2”) against WA8. A result that the wrapper writes between the read of E2 and the question is not seen: the attempt is recorded as lost although it ended, and a safe step runs a second time. One more read after `Ok(false)`, as WA8 does for a watch, makes the two paths the same.

**F6. WA6 names another expression for the timeout of a default command than the start does.** `spec.md` WA6 (`Hook::timeout`) against 202 CE5 (`workflow.hook_timeout(hook)` for every entry). They are equal as long as every loaded space gives a timeout (131 K6). The time rule should use the expression that gave the wrapper its timeout.

**F7. K4 understates its window.** `spec.md` K4, A6; concept, “Resources and concurrency”, “Global limit on concurrent steps per daemon”. The first state of a notification entry is written after its permit (202 CE2, CE4), so under a gate that counts, the “one request to the gate” can wait as long as the limit is reached. The entry for the person should say so.

**F8. Statements without an acceptance case.**
- LS2 across a restart (K2): a run seeded with a safe step whose attempts are a lost one and an open one, the process gone; expected `a lost`, `run needs_attention`. Without it an engine that remembers the restart in memory passes case 38.
- TU6 for what LS3 writes: a step found `waiting_for_retry` whose last attempt has the reason `lost`.
- LS1, “a result is there that does not read”, for a safe step: case 12 has it for ONE only.
- LS5 in a broken run; `AdoptError::Take`; `Read` for the context, the copy and the step states; AD12 for the secrets of an adopted start.
- AD10, “each once”: the frozen store records no read, so the count is a reading case only (57).

**F9. Small points of wording.**
- D3 says that `adopt` writes nothing; AD5 writes once. AD10 has it right.
- AD8, last sentence: “takes no part in anything” does not say whether an open attempt of a step that the workflow does not have is watched. CT7 says it for an entry.
- AD3 comes before AD5, so a run that is found finished in a space that is not configured keeps its marker, although the write of AD5 needs no space. The check of the space could come after AD5.
- RG6 is a condition on the caller with no case. The documentation of `with_gate` and `with_history` should say that they are called before the first run: the engine they return has an empty list, so it would adopt a run that the first engine drives.
- Case 56 forbids a bound on an existing type parameter, and `Engine` has none on `G` today. The permit of a resting run is then held without its type, which `RunPermit: 'static` allows. A note for the developer, not a change.

**F10. A run that `adopt` refuses, for the rows of 212 and 204.** `spec.md` AD11, K8, section 8. Such a run keeps its marker and shows as active in every view, no gate counts it, nothing watches its attempts, and no command can end it. The design is right to leave this to others; the texts for the board below carry it.

**F11. The order of the gate calls at a recovery, for the rows of 211 and 212.** `spec.md` TU1, TU4, TU7, AD9. Every adopted run asks the gate as soon as its run task runs. A run found `queued`, or a step that is ready, can so ask `run` or `step` before a run or an attempt that already runs has asked `run_again` or `step_again`, and a gate that counts would admit one too many. 203 gives 211 what it needs to handle this; the texts below carry it.

## Rulings on the ten points

### 1. The split

**Right, and cut in the right place.**

- 212 needs `Engine::adopt` and nothing else of the row. 204 needs the list of held runs, the take-up and the watch (AC1 to AC6). Neither needs rerun or resume, and nothing that either needs sits in 207 or 208.
- 203 as cut is one concern, what a daemon finds after a restart and what it does with a lost step, in about 700 lines of product code. That is one pull request a reviewer reads in one session. With rerun and resume it would be four concerns.
- The critical path gets shorter. The wait of 304 does not get longer: the work on resume moves from before 204 to after it, and rerun moves beside 204. The reason for 208 after 204 is real: both drive a resting run again, and 208 has to say what a resume does with a cancel request.
- Nothing of this design makes 212 wait for 204. Before 204 is merged no run state holds a cancel request, so `AdoptError::CancelRequested` cannot occur. If the board has 212 behind 204 for another reason, that stands.
- 207 and 204 are both in `pero-engine`. If they run side by side, the second to merge updates from main.

The split does not depend on the open findings. The texts are under “For the board”.

### 2. The departure from the row on RC1

**The departure stands.** Read in `crates/pero-platform/src/clock.rs`, `crates/pero-contracts/src/clock.rs`, `crates/pero-wrapper/src/sequence.rs`, `command.rs` and `capture.rs`:

- The designer's reading of the clock is true. A sleep of `SystemClock` completes at the first poll at which the wall clock has reached its deadline, and its timer is set again at least every 30 seconds. `Clock::sleep(d)` is `sleep_until(now + d)`. Finding 1 of 200 design review 2 rested on sleeps that do not follow the wall clock; the merged clock is not that.
- So one sleep for the sum is ended within 30 seconds by a clock that is set forward. The wrapper's deadline is reached by the same jump, but the wrapper then still has its grace on that clock: after a jump of an hour the engine would give the attempt up about a minute before the command is killed.
- The count meets the aim. A forward jump, or a suspend (the timers do not run while the machine sleeps, and the wall clock is past every deadline when it wakes), completes at most the one wait that is pending: at most two seconds lost for each jump, while the wrapper's own time only gets shorter. A step backwards during a wait lengthens that wait by the step.
- Under `ManualClock` a sleep fixes its deadline when it is created, so one `advance` of any length completes one wait; I worked case 24 by hand, and T0 + 3824 s is right. Under `PERO_TEST_CLOCK` a wait completes when the file has moved by two seconds, so a test with a real daemon steps the file until the state it polls for appears.
- What the count does not close is in K3, honestly: a second jump within one watch eats into `LOST_ROOM`, and a clock set back before the first blind look is not seen. One sleep for the sum has both limits as well.

With F1 resolved, what remains of K3 leads to a `lost` record that can be early, and never to a second command.

### 3. The safety of a restart after a loss

A safe step is started again by the daemon when all of these hold (LS1, LS2): `safe_to_restart` is true; the attempt before the lost one was not lost; and the loss is “certain”: the wait of this engine answered `Ok` and there is no usable result, or the wait failed and `is_alive` answers `Ok(false)`, or a watch ended by the answer “gone”, by a result that does not read, or by the time rule.

**Two commands of one step can run at the same time**, in four ways:

1. The time rule with a system clock that was set back, or with a wrapper that is held (K3).
2. The time rule after the wrapper was seen alive (WA4; F1).
3. A storage error at a look (F2).
4. A wrapper that was killed while its command goes on (F4). This one follows from the concept's own rule.

**My ruling on A4: the default is (b), a loss by the time rule never leads to a restart by the daemon.** The reasons are in F1: it is what D8 says, it stays inside the concept's “the process is dead”, what it costs is one resume for a rare attempt, what (a) risks is the one failure that `safe_to_restart` does not promise to survive, and no test can show (a) to be safe. It stays a question for the person, with (b) as the default. (a) becomes reasonable when the wrapper's timeout no longer follows the wall clock, which is the choice (c) of A4.

With F1 and F2 resolved, 1 to 3 are closed, and 4 is a recorded limit for the person.

### 4. Writers and files

**The rule holds.** The watch reads the result through the store and asks the system about a process; it writes nothing itself. Every write is a run state or a step state, by the daemon, through the store.

The orders of events decide rightly, with the one exception of F2:

- A result that appears between the look and the answer “gone” is found by the read of WA7 (WA8, case 16).
- One that appears after the answer “alive” is found at the next look, up to two seconds later (K7).
- A wrapper that dies after it wrote: the look finds the result, and the process is not asked (case 12).
- A process id that was given to another process has another start time, so `wrapper_is_alive` answers `Ok(false)`, and the read of WA7 then decides. A process that has ended and is not collected is not alive.
- A wrapper that lives and never writes is watched for as long as it lives; nothing is lost and nothing is started.

`adopt` reads nothing beyond its run: `take_run`, the run state, the context, the workflow copy of the run, which lies with the run and is checked against the hash of the context, and the step states. It reads no workflow record (AD10; cases 6, 8 and 9 count `record_reads`) and no history. The run task reads the history only in a close, with the bounded look-back of 202, and never for a run that was found at rest (CT5, case 32).

### 5. The three trait methods with a body

**They compile, under the lints of the workspace. Shown by a probe**, which also closes U2 and U3 of the specification.

In a scratch copy of the design commit I added the three methods, word for word as 4.2 and 4.3 have them, to `crates/pero-engine/src/launch.rs` (and `ProcessRefError` to its imports) and to `crates/pero-engine/src/gate.rs`: 27 lines added and 1 removed, nothing else touched. Then, on macOS:

- `cargo clippy --offline --locked -p pero-engine --all-targets -- -D warnings`: finished, no warning. This covers the stand-ins of the unit bench (`TestLauncher`, `TestGate`), `Unlimited` and `pero_wrapper::Launcher`.
- `cargo clippy --offline --locked -p pero-acceptance --test engine_core --test engine_core_real --test engine_retries --test engine_retries_real --test engine_hooks --test engine_hooks_real -- -D warnings`: finished, no warning. This covers `RecLauncher`, `RecGate`, `EndLauncher` and the launcher of the harness, in the six frozen targets.

No test was run: nothing calls the new methods, so no behaviour can change, and the question was whether it compiles. Nothing was run on Linux: the probe touches no code that differs by system.

Two more claims of the specification, checked by reading:

- `pero_wrapper::wrapper_is_alive` answers `ProcessRefError::Pid` for the process id 0 without asking the system (`crates/pero-platform/src/process.rs`, `Pid::new`), so TA5 has its error value on both systems.
- No frozen case compares the run permit of a run that needs attention. `drop run` is awaited in six cases of the three gate files, and each of them ends `success` or `failed`; the two cases that end in needs attention (200 case 58, 201 case 19) compare nothing about the run permit.

### 6. What 203 leaves open on purpose

- **`AdoptError::CancelRequested` until 204: acceptable.** No code writes a cancel request into a run state before 204; the API stub keeps its requests in memory. It is on the row of 204 (section 8; the text below).
- **A run of a space that is not configured keeps its marker: acceptable as a limit (K8, A17).** Who reports it: 212, in the log, at every start. Does the marker ever go: only when the space is configured again and the daemon starts again. Nothing in the first version removes it otherwise, and the API cannot show the run, because the space is unknown to it. It is on the row of 212 and among the entries for the person.
- **An attempt of an entry with a number above 1 passes to 208: acceptable.** 203 cannot reach it (CT1: an entry with an attempt is never started again). It was not on a row; the text for 208 below names it.

### 7. The questions for the person

The design works whichever way each is answered; every answer changes one or two statements and the cases that hold them, as the specification claims. Each default is the simplest that does not contradict the concept, except A4, where this review turns the default (F1).

**No answer is needed before development.** Two are worth one early:

- A2, before 211 is designed: it decides whether a run that waits for a person blocks its workflow.
- A4, before the first release.

The defaults are frozen into acceptance tests at step 2a, so a different answer later is a change of frozen tests through specification review. The entries are under “For the person”.

### 8. The test cases

- **From the specification alone:** yes for all 68, with the exception of F3, where the fixture's procedure and the numbers of seven rows disagree. I worked the numbers of the cases 13, 15, 19, 22, 23, 24, 25, 35, 36 and 45 by hand; apart from F3 they are right.
- **The kit can be built:** the fixture's fields are public, `engine_hooks/kit.rs` already stands a launcher around the recording one in the same way, `RecStore::fail_write` fails one write and then passes on, and a second `FileStore` over the same root owns nothing, so `take_run` answers `Taken` (TA3).
- **The three real cases are bounded.** Every command ends by itself: `echo a`; a loop of at most 600 turns of 0.1 second that waits for a file; `true`; `echo again > …`. No case relies on a timeout, which a stopped test clock would never reach (TA12). Every wait for a process goes through `wait_wrapper`, under the watchdog.
- **No case waits for real time**, and none can only hang: every await of an acceptance case goes through `within`, which fails the test after the watchdog. No unit case waits on the bench (case 61); case 66 runs the unit tests under a time limit.
- **Statements without a case:** F8. After F1 and F2, case 22 changes and one case is added.

### 9. The watchdog of the unit bench

**It is a task of its own, small, and no part of 203.** 203 adds no unit test that waits, and case 66 puts a time limit on the run.

**It needs the person only in one of its forms.** The “Clock” rule of `CLAUDE.md` names three places where real time is allowed. A bench that takes its bound from one of them keeps the rule, and needs nobody. For example: the watchdog of the acceptance harness (`pero_acceptance::within`) through a dev-dependency; the harness library does not depend on the engine, but whether Cargo accepts the pair I did not try. Only a fourth place for real time changes a technical decision. That is a contracts task by the process of `CLAUDE.md`, and its change is shown to the person. The row text is below.

### 10. The design rules and the lightness budget

- **Close to zero CPU for an idle daemon: yes.** A daemon with no run has no timer, no task and no thread (DC4), and a resting run costs one entry of a list. The watch exists only for attempts that a restart found open: one sleep, one read of a file that is not there and one question to the system, every two seconds, for each. A hundred of them are fifty cheap calls a second, for as long as those steps run. The concept asks for exactly this (“checks the file and the process every one or two seconds”).
- **It ends:** with the result, with the answer “gone”, or with the time rule. A wrapper that lives ends by its own timeout, which every step and every command has (K10). The one watch without an end is that of a wrapper that is held and never ends (K3, last point): two calls every two seconds.
- No new dependency, no contract change, nothing from the second or third wave. The watch is not the heartbeat of `docs/later.md`.
- The task stays inside `pero-engine`.

## For the board

Each text is one line. The rows 203, 207 and 208 can be written now; the additions to the other rows as well: none of them cites a statement that the findings change.

**Row 203, the new scope (in the place of the present one):**

“Engine side of the adoption of a run after a restart, lost steps with `safe_to_restart`, and the engine's list of held runs (the row was split by design review 1 of 203: rerun from a step is 207, resume is 208). `Engine::adopt` takes one run that has a marker and gives it a run task again from the documents of the run alone (the source root from the run's document, 032; the workflow record is not read): an open attempt is watched every `WATCH_POLL` by its result file and then by the liveness of its wrapper (`StepLauncher::is_alive`, so `wrapper_is_alive` decides before a lost attempt is started again, 200 design review 1, finding 10); an open attempt without process and result is lost by the rule RC1, counted in completed waits of the watch and not by one sleep for the sum (the departure stands: design review 1 of 203, ruling 2); a step found `waiting_for_retry` is taken up, and an open attempt whose result is found later ends with the retry decision in one write (201 design review 1); a close that was under way goes on (202 design review 1: F4 an entry without an attempt is due, F5 the time of an entry, F6 a list that has fired and a run found at rest are not decided again). A lost step that is safe to restart is started again by the daemon only after a loss that is certain, and once in a row; every other loss is needs attention. A run that rests in needs attention stays in the engine's private list with its run permit (200 design review 1, finding 4; a question for the person). `Gate::run_again` and `Gate::step_again` for 211. A run found with a cancel request is not adopted until 204. No contract, wrapper or store change.”

**Row 207, new:**

“`207-engine-rerun-reuse`, crate `pero-engine`. Rerun from a step with reused steps: a new run of the current accepted version from an earlier run, with its interval, `run_attempt` + 1 and the trigger `rerun`; which steps are reused and get `reused_from`; the output of a reused step reachable under `PERO_INPUTS_DIR` of the new run (200 design review 1, finding 12; 110 and 113, notes for 203: nothing is copied, and the cleanup does not look at `reused_from`); which run can be the base and which parameter values and source root the new run gets (013, 032). Input: section 9 of the 203 specification, the notes for the designers of 207 and 208; 203 already reads `reused` as a need that is met (TU8) and does not check the output of a reused step at an adoption (K9). Depends on 203. 304 depends on it.”

**Row 208, new:**

“`208-engine-resume`, crate `pero-engine`. Resume of a run that needs attention: the resume request in the run state; the lost steps started again as new attempts on the caller's responsibility, after `StepLauncher::is_alive` of the old process (a wrapper that still runs is a reason to refuse); the steps that wait for a retry or for a restart after a loss taken up (203 LS5, 201 HL1); the run taken from the engine's list of held runs with its run permit (203 RG3, RG4); the finish close of a resumed run, in which `on_failure` runs once more, so that an entry gets an attempt with a number above 1, the branch that 202 code review 1 (finding 4) found without a test; the notification of a resumed run (the reading “the state before is failing, without a look-back”, weighed against a later run that already recovered) and a resume that arrives while an attention close runs (202 design review 1, F7). Input: section 9 of the 203 specification. Depends on 203 and on 204, so that it can say what a resume does with a cancel request and builds on the way 204 drives a resting run again. 304 depends on it.”

**Row 204. Add:**

“From 203 design review 1: 204 builds on the engine's list of held runs (203 RG1 to RG5) and on the take-up, and adds no list of its own; 203 AC1 to AC6 bind it; it replaces 203 AD6 (`AdoptError::CancelRequested`), so that a run found with a cancel request is adopted and cancelled (200 C10); an attempt that an adoption watches has no stop handle and is stopped through `pero_wrapper::request_stop` with the process of its state, and one without a known process ends only by its timeout; a step that waits for its restart after a loss is a step that waits for its retry (201 CN1 to CN3). It also says what a cancel does for a run that `adopt` refuses with an error (documents that cannot be taken up, a space that is not configured), so that such a run does not keep its marker for ever.”

**Row 205. Add:** the line “205” of section 8 of the specification, as it stands.

**Row 206. Add:** the line “206” of section 8 of the specification, as it stands.

**Row 211. Add:**

“From 203 design review 1: 211 overrides `Gate::run_again` and `Gate::step_again` to count what a restart found running, without making it wait; a run that rests in needs attention keeps its run permit until a resume or a cancel (203 RG4; a question for the person, 200 A18); a restart after a loss asks `Gate::step` like every retry. The order at a recovery is 211's to settle: every adopted run asks the gate as soon as its run task runs, in the order of the `adopt` calls, so a run found `queued` or a step that is ready can ask `run` or `step` before a run or an attempt that already runs has asked `run_again` or `step_again`; 211 says how its counts stay right, for example by admitting nothing through `run` and `step` until 212 has said that every marker was adopted.”

**Row 212. Add:**

“From 203 design review 1: at the start of the daemon, after the engine is built and before the schedule starts a run, 212 calls `Engine::adopt` for every address of `RunStore::active_runs()` and reads no run folder itself; `Driven` needs nothing more, every other answer and every error is logged, and an error leaves the marker for the next start. 212 says what it does with a run whose adoption failed (no gate counts it, nothing watches its attempts and every view shows it as active until the next start; a run of a space that is not configured keeps its marker, 203 K8), and how it tells the gate of 211 that every marker was adopted. Nothing of 203 makes 212 wait for 204: before 204 no run state holds a cancel request.”

**Row 304. Add:** the line “304” of section 8 of the specification, as it stands, and: “304 depends on 207 for `run_rerun` and on 208 for `run_resume`, in the place of what it waited for from 203.”

**Row 300. Add:** the line “300” of section 8 of the specification, as it stands. Its dependencies do not change.

**A new row, with an id that the main session chooses:**

“Unit bench of `pero-engine`: a wait that gives up. `Events::seen_times` of `crates/pero-engine/src/tests/support.rs` waits without a bound, so a regression in a close makes a unit test wait for ever (202 code review 1, finding 5; 203 specification, 10.4). The task gives every waiting unit case a bound that only ends a failing test. It first looks for a form that keeps the “Clock” rule of `CLAUDE.md` as it is, for example the watchdog of the acceptance harness (`pero_acceptance::within`) through a dev-dependency, if the build accepts it. Only if its design shows that no such form works does it ask for a fourth place where real time is allowed: that is a contracts task, and its change to `CLAUDE.md` is shown to the person. Tests only, no product code. Depends on nothing, and nothing waits for it.”

## For the person

Each entry has the default that is built and what an answer would change. None blocks development.

1. **Does a run that needs attention keep the place of its workflow? (A2; 200 A18)** Default: yes, so with `max_runs: 1` the schedule of that workflow waits or skips until a person resumes or cancels. The other answer changes RG4 and TU1, the cases 32 and 43, and what 211 and 208 build on. Worth an answer before 211 is designed.
2. **How often does the daemon start a lost step again by itself? (A3)** Default: once in a row; a second loss in a row needs attention. Without a bound, or with a number of its own in the workflow (a contracts task), `restart_after_loss` and the cases 38 and 44 change.
3. **May the daemon start a step again when it only infers, from the time that has passed, that the first command has ended? (A4)** Default after this review: no; such a step needs attention. The designer's default was yes. “Yes” is one clause of LS1 and one form of case 22. I advise it only together with a wrapper whose timeout does not follow the wall clock.
4. **When is the restart, and do the retries of the step bound it? (A5)** Default: at once, not bounded by `retries.attempts`, and the lost attempt counts for the retries after it. Other answers change LS3 and LS6 and the cases 37 and 39.
5. **Is a person told again of a run that a daemon finds at rest in needs attention? (A6)** Default: no, so a notification is lost when a daemon dies between the moment it could be decided and the first state of its first command. Under the global limit on concurrent steps that window is as long as the command waits for a place (F7). The other answer needs a mark in a state file, which is a contracts task.
6. **What does `safe_to_restart` promise? (new; F4)** When a wrapper is killed and does not end by itself, its command can go on in its process group. The daemon sees that “the process is dead”, which is the concept's condition, and starts a safe step again: two commands of one step. Default: as the concept says, with the limit recorded. An answer could ask for a task in the contracts and the wrapper (record the group of the command, and start again only when it is empty), or define the field as “safe also beside a first command that may still run”.
7. **What becomes of the active runs of a space that is removed from the configuration? (A17, K8)** Default: they keep their markers, no command reaches them, nothing stops their steps, and the daemon logs them at every start until the space is configured again.
8. **The wrapper holds its timeout on the wall clock (K3).** A clock that is set forward, or a suspended machine, shortens the timeout of a step; a clock that is set back lengthens it. Default: left as it is; a task of `pero-wrapper` and `pero-platform` if the person wants it. With F1 resolved it is no condition for 203.
9. **The watchdog of the unit bench** needs the person only if its task asks for a fourth place where real time is allowed (ruling 9).

## What was checked, and what was not

Run:

- `ls -d ~/.pero` at the start and at the end: it does not exist.
- `git log`, `git status` and `git diff --stat main HEAD` in the worktree: the design commit changes `docs/open-questions.md` and adds the three files of the task folder; the tree is clean.
- `df -h /System/Volumes/Data` before the probe: 59 GiB free.
- The probe of ruling 5: the two `cargo clippy` runs, in a scratch copy with a build folder of its own, which was cleared with `cargo clean` afterwards (1669 files, 334 MiB).

Not run: no test of any crate, no container, nothing on Linux, no `pero` binary, no run of the whole acceptance crate.

Verified by reading only: the two clocks and the wrapper's timeout (ruling 2); the orders of events (ruling 4); the numbers of the test cases (ruling 8); `ReadStateError` and `read_document` (F2); `ManualClock::wait_for_pending` (F3).

Verified by nobody:

- What a real system clock that is set forward or back, or a suspended machine, does to the time rule (U6). Ruling 2 reasons it from the code and from how the timers of the two systems behave; nothing ran.
- The three real-wrapper cases (U4): read, not run.
- The sizes of section 9 (U5).
- That Cargo accepts a dev-dependency of `pero-engine` on `pero-acceptance` (ruling 9).

I did not read the board: it is on another branch. The texts above are additions to its rows and name every dependency in words.

## Left on disk

`target/dr1-203/` in the worktree of the task, which git ignores: the scratch copy of the design commit with the two edited files (`tree/`), its archive (`tree.tar`) and the two logs of the probe, about 60 MB. The build folder was cleared with `cargo clean`. The rest can only be removed with `rm`, so it stays for the person, or goes with the worktree.
