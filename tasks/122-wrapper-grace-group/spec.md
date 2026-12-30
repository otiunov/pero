# 122-wrapper-grace-group: the wait after the termination signal covers the whole group

Design iteration 1. Crate: `pero-wrapper`. Depends on 120-wrapper-run, 121-wrapper-logs and 017-platform-group-members, all merged. 300-assembly depends on this task; 123-wrapper-log-cap follows it in the crate.

**Read section 6 first if you are going to run anything of this task.** This task changes the code that sends the termination signal and the kill to a process group. Section 6 of the 120 specification (X1 to X11) and section 7 of the 121 specification (XL1 to XL11) bind every session of this task, and section 6 below adds what is new here.

Words. “The shell” is the `/bin/sh` process of the step, with the process id P; “held” and “collected” are as in 120, section 5. “The group” is the process group P. “A member” is a member as 017 defines it (017 M1 to M8): a process whose group is P and that has not ended; the ended shell that the wrapper holds is no member (017 M3). “The group is empty” means: the shell has ended, and a look at the group found no member. `T→G`, `K→G` and `K→P` stand for `Signal::Terminate` to `SignalTarget::Group(P)`, `Signal::Kill` to `SignalTarget::Group(P)` and `Signal::Kill` to `SignalTarget::Process(P)`.

## 1. Scope

The board line: “Required by design review 1 of 120, finding F1: the wait after the termination signal covers every process of the step’s group, not only the shell, as the concept says. It replaces the interim behaviour of 120.”

Task 120 left a stop sequence that waits for the shell alone and kills whatever is left in the group the moment the shell has ended (its decision D4, marked **Interim**). Task 017 added the question that was missing: `pero_platform::process_group_has_members`. This task changes the stop sequence in place.

In scope:

- The wait after the termination signal: it ends when the group is empty or when the grace has passed.
- How the wrapper learns that the group is empty: when it asks, the poll on the clock, and what it does when the system cannot tell.
- The kill at the end of the grace for a group whose shell has already ended, and the last kill before the collection.
- What the step result says after such a stop, with the fields it has.
- The removal of every **Interim** mark of 120 from the code and from the unit tests of the crate.

Out of scope:

- **The normal end of a command.** A command that ends by itself is not signalled and its group is not looked at, also when it leaves processes behind (120 D5, S12, A5; frozen case 16 of 120). GD10.
- **The stop request, the stop handle, liveness, the document, the log capture.** Sections 5.4, 5.7 and 5.8 of 120 and the whole of 121 hold as they are. No line of `capture.rs` changes (GC4).
- **The contracts.** `StepResult` keeps its fields (GD12).
- **200 to 203, the run engine:** cancelling a step, turning the result into the step state. Section 11 holds what they must know.
- **212, recovery:** a wrapper that was killed while it waited (GL7).
- **123-wrapper-log-cap:** the size cap of a log. It does not touch the stop sequence.

## 2. Decisions

Each decision names what it follows from. A decision the concept does not cover is also an assumption (section 13) and is recorded in `docs/open-questions.md`.

- **GD1. The wait belongs to the group.** After the termination signal the wrapper waits until the group is empty or the grace has passed, whichever comes first. The concept: “a step first gets a termination signal and time to finish its work: 1 minute by default, configurable per step. If the step has not exited, the whole process group is killed” (Reliability, Stopping); a step is its process group (“Process group per step”); CLAUDE.md: “Stopping sends a termination signal, waits 1 minute by default, then kills the whole group”. This ends the interim of 120 D4 and closes finding F1 of its design review 1.
- **GD2. The wrapper asks; nothing tells it.** The system reports to the wrapper only the end of its own child, the shell. For every other process of the group the wrapper has to ask, with the function of 017. It asks at a *look*, and a look is made at three kinds of moment only: right after the termination signal, after a notification of an ended child, and when a wait on the clock that the previous look set has passed. There is no subscription of any kind and no loop that spins (CLAUDE.md: “No file system event subscriptions. The operating system reports a finished child”).
- **GD3. The group is asked only once the shell has been seen as ended.** While the shell runs the group has a member, the shell itself, so the answer is known without a call, and the event that ends that state is the one the system reports. The poll on the clock therefore exists only in one state: the shell has ended, or cannot be described, and the group is not known to be empty. A step that is one process, and a step whose shell waits for its children, never comes into that state with a member left, so it never polls, and its stop is as fast as in 120. Reasons: the cost of a look on Linux (017 C2, N8) and the lightness budget.
- **GD4. The poll is one second, fixed: `GROUP_POLL`.** Reasons. (1) A look on Linux is one pass over `/proc`, about 10 microseconds for each process of the machine (017 C2, an estimate): at one look a second, a wrapper in that state costs about 1 % of a core on a machine with a thousand processes, and it pays that for at most the grace. (2) The price of a long period is that a stop ends up to one period after the last member has ended; one second is small against a grace of a minute and is the granularity of every duration of Pero (`pero_contracts::Duration` is whole seconds). (3) 120 and 017 both proposed it (120, section 10.2; 017 N8). (4) It is no setting: nothing in the concept asks for one, and a setting would have to travel through the workflow format or the daemon configuration. It is a public constant so that the acceptance tests move the clock by it without repeating the number. Assumption GA4.
- **GD5. “Cannot tell” is never an answer.** When the system cannot say whether the shell has ended, or whether the group has a member, the wrapper has learned nothing: it goes on waiting, asks again at its next look, and the grace bounds the wait. It never takes an error for “the group is empty” (017 A3: “an error never means no”), and it does not collect the shell to find out, because after the collection nothing may be sent (120 D2) and the kill at the end of the grace would be lost. So on a system that cannot answer at all, every stop lasts the whole grace and ends with the kill of the group. This replaces S9 of 120, which gave up the look for good and with it the kill of what outlives the shell. The reason for the choice: a stop that is slower than it could be harms nobody, and a process that is killed while it finishes its work is the fault this task removes. Assumption GA1, for the person.
- **GD6. Every stop ends with a kill of the group, sent while the shell is held, immediately before the collection: “the last kill”.** This is the proposal of 017 (its section 10, part 1), taken on both systems as one rule. The concept ends the sequence with “then kills the whole group”, and this is that step at the last moment at which it may be sent. What it does depends on the path. After a look that found the group empty it reaches nothing on macOS, where that answer is exact (017 N5; measured here: the system answers “no such process” 100 times of 100), and on Linux it reaches the process of the one narrow case in which “empty” can be wrong (017 N6), and a process that joined the group since the look (017 N10). After a grace that has passed it is the kill of the concept. The sweep of 120 S6 was the same signal at the wrong moment; it stays, moved behind the wait. Assumption GA5.
- **GD7. After the kill at the end of the grace the wrapper does not look at the group and does not wait on the clock.** 017 proposed a second part: look again after that kill and repeat it while the look says “yes”, to close limit K-L10 of 120 on macOS. It is not taken, for three reasons. (1) A look right after a kill cannot tell a process that the kill missed from one that is dying: measured here, a look directly after the kill of a group with a live member still answered “yes” in 12 of 100 runs under `/bin/sh` and 49 of 100 under `/bin/dash`, and the group was empty only up to 117 milliseconds later. (2) Telling the two apart needs a wait on the clock after the kill, and then every stop that ends with a kill would wait one more period, and a wrapper on a test clock that stands would never end: the frozen cases 11, 12, 13 and 19 of 120 and 65 of 121 move the clock to the end of the grace and no further. (3) Repeating the kill without a wait, some microseconds apart, narrows the gap by chance and closes nothing. So K-L10 stays on macOS, on the paths that kill at the end of the grace (GL1). Assumption GA2, for the person.
- **GD8. When the grace has passed and the shell has ended, only the group is killed.** `K→P` exists for a shell that has left its own group (120 S4). A shell that has ended needs none, so the path sends the last kill and nothing else. 120 left this to this task (its section 10.2, row S4).
- **GD9. The wrapper asks and signals only while it holds the shell.** The invariant of 120 D2 covers the question too: while the wrapper holds the shell as a child it has not collected, the id P can name no other process and no other group, so a signal for the group P and a look at the group P reach what the wrapper started and nothing else (017 N9). The order at the end is fixed: the last look, the last kill, the collection, and after the collection neither a signal nor a look. The one type that holds the shell refuses both for a collected shell (GK2).
- **GD10. A normal end stays as it is.** A shell that the wrapper finds ended before a stop sequence has begun ended by itself: no signal, no look at the group, no wait, `stop` absent, whatever is left in the group and whatever else is true at that look (120 D5, S1 (a), S12, A5, A8). The concept speaks of the group on a timeout and on a cancel only, so it forces no change, and frozen case 16 of 120 and cases 67 and 68 of 121 rest on it. “The group is empty” is a notion of the stop sequence alone.
- **GD11. A stop request during the wait changes nothing.** 120 R7 and A9 hold through the whole wait, the wait for the group included: a second request sends no signal, shortens no wait and causes no look. Assumption GA6.
- **GD12. The result keeps its fields.** `exit` is the collected status of the shell, `stop` is the cause, `ended_at` is read after the collection, as in 120. What the fields do not say, whether the group had to be killed and whether a look could not tell, goes to the log of the wrapper (GE4). No contract changes; section 11.3 names the field that a later contracts task could add if the person wants it. Assumption GA3, for the person.
- **GD13. The look runs in place.** The crate starts no thread and no task (121 Y1), and 017 says that in place is enough (its section 10). A look blocks the one thread of the wrapper for its duration, which 017 bounds (G6: at most 16 lists).
- **GD14. No frozen test changes.** Every acceptance test of 120 and 121 passes as it is; section 7.5 gives the argument case by case. The new cases are a new target.
- **GD15. Nothing new is built in.** No dependency, no feature, no manifest and no lock file change (section 10).

## 3. The stop sequence at a glance

```
the stop begins            t = clock.now();  T→G;  grace_end = t + grace              GW1

look (GW2)                 (a) has the shell ended?        process_start(P)
                           (b) only if (a) said yes:
                               has the group a member?     process_group_has_members(P)
                           (c) now = clock.now()

  shell ended, no member        →  the last kill (K→G), collect                        GW3, GW8, GW9
  otherwise now >= grace_end    →  the grace has passed                                GW6
  otherwise                     →  wait for a child notification or for `wake`, look again   GW4

      wake = grace_end                            when (a) said "not ended"
      wake = min(now + GROUP_POLL, grace_end)     in every other case

the grace has passed (GW6)
  the shell was seen as ended   →  the last kill (K→G), collect
  otherwise                     →  K→G, K→P;  then wait for the shell without a limit,
                                   no clock and no look at the group;  when it is seen
                                   as ended: the last kill (K→G), collect               GW7
```

The signals of one stop are one of three lists (GW10): `[T→G, K→G]`; `[T→G, K→G, K→P, K→G]`; and, when the system cannot describe the shell after the kill, `[T→G, K→G, K→P]`.

## 4. Interface

### 4.1 The one new public item

```rust
/// How long the wrapper waits between two looks at the process group of a step that it is
/// stopping, while the shell of the step has ended and the group may still have a member.
pub const GROUP_POLL: pero_contracts::Duration = pero_contracts::Duration::from_secs(1);
```

It is reached as `pero_wrapper::GROUP_POLL`, exported at the crate root next to `LOG_DRAIN`.

### 4.2 What does not change

Every other public item of the crate keeps its name, its signature and its behaviour: `StepStart` with its builder functions, `Launcher`, `StartedStep`, `Stopper`, `StopRequest`, `request_stop`, `wrapper_is_alive`, `run_wrapper`, `WrapperArgs`, `WrapperError`, `StartError`, `WaitError`, `StopError`, `ProcessRefError`, `LOG_DRAIN`, `Mask`, `MaskStream`, `MASK_TEXT`, `LogEncoder`, `LogFile`, `LogFileError`. No error type gains a variant. The command `pero wrapper`, its exit codes, the private document between the two ends and the format of the result file (120, sections 4.5 to 4.7) are unchanged.

### 4.3 What the crate uses of the platform

One more function and its error type: `pero_platform::process_group_has_members(group: Pid) -> Result<bool, ProcessGroupError>` (017, section 3). Nothing else of the platform crate is new to this crate.

### 4.4 Private parts that the tests of the crate see

The names are the developer’s; what must exist is fixed by GK1 to GK4. The private interface of 120 K6, which today has three abilities, gains a fourth: “look whether the group of the shell has a member”, with the three answers *a member*, *no member* and *cannot tell*. A scripted shell of the unit tests answers it from its script.

## 5. Behaviour

Sections 5.1 to 5.4, 5.7, 5.8 and 5.10 of 120 hold unchanged. Of its section 5.5, S1, S2, S7, S8, S11, S12 and S13 hold unchanged; S3, S4, S5, S6, S9 and S10 are replaced by the statements below, and section 9 maps each of them. The whole of 121 holds unchanged.

### 5.1 The wait and the kill

- GW1. **The termination signal** (120 S2, unchanged). The stop sequence begins with: read `t = clock.now()`, then send `T→G`. The end of the grace is `grace_end = t.saturating_add(grace)`.
- GW2. **A look.** A look does these in this order, and each at most once:
  - (a) It asks whether the shell has ended, as 120 S7 says: `pero_platform::process_start(P)`, where `Ok(None)` is *ended*, `Ok(Some(_))` is *not ended* and an error is *cannot tell*. It does not collect.
  - (b) Only when (a) said *ended*: it asks whether the group has a member, `pero_platform::process_group_has_members(P)`, where `Ok(false)` is *no member*, `Ok(true)` is *a member* and an error is *cannot tell*. When (a) said anything else, the group is not asked.
  - (c) It reads `now = clock.now()`.
- GW3. **The wait ends** at the first look at which one of these holds, tried in this order:
  1. (a) said *ended* and (b) said *no member*: the group is empty. The wrapper goes on with GW8.
  2. `now >= grace_end`: the grace has passed. The wrapper goes on with GW6. A time equal to the end of the grace is enough.
- GW4. **Otherwise the wrapper waits** for the first of two events and then looks again: a notification of an ended child, or the clock reaching `wake`, with `clock.sleep_until(wake)`.
  - When (a) said *not ended*: `wake = grace_end`.
  - In every other case, which is *ended* with *a member*, *ended* with *cannot tell*, and *cannot tell* for the shell: `wake = min(now.saturating_add(GROUP_POLL), grace_end)`, with the `now` of this look.
- GW5. **When a look is made.** The first look follows GW1 at once, without a wait. Every later look follows one wait of GW4. Nothing else makes the wrapper look: not a stop request (GR1), not a read of an output pipe (GC3), not the deadline of the step. The wrapper never counts notifications (120, section 5.5): one notification can stand for several events or come late, and a look after a notification that finds nothing new simply waits again.
- GW6. **The grace has passed.**
  - When (a) of this look said *ended*: the wrapper goes on with GW8. It sends no `K→P`.
  - Otherwise, the shell has not ended or cannot be described: the wrapper sends `K→G` and then `K→P`, once (120 S4), and goes on with GW7.
- GW7. **After the kill of GW6.** The wrapper waits for the end of the shell without a limit. It asks (a), at once and again after every notification of an ended child; it reads no clock, waits on no clock and never asks (b).
  - *ended*: it goes on with GW8.
  - *not ended*: it waits for the next notification.
  - *cannot tell*: it calls `try_wait` on the shell at this look. A status or an error collects the shell (120 E6), and nothing more is sent; “not ended” waits for the next notification.
- GW8. **The last kill.** Whenever the wrapper goes on to collect a shell that a look of the stop sequence has seen as ended, it first sends `K→G`, once. Nothing stands between the look that decided it and this signal, and nothing between this signal and the first `try_wait` of GW9: no other look, no wait, no read of the clock.
- GW9. **Collecting** (120 S8, unchanged). The wrapper collects the shell with `try_wait`. When `try_wait` says that the shell has not ended yet, which happens on macOS for a moment after the system already reports the process as ended, the wrapper waits for the next notification of an ended child and tries again. From the moment the shell is collected the wrapper sends no signal and asks nothing about the group.
- GW10. **The signals of one stop, in order.** Exactly one of these three lists is sent, and nothing else:
  1. `[T→G, K→G]`: the shell was seen as ended at a look of GW2. The second signal is the last kill; it is sent when the group was found empty, or when the grace had passed.
  2. `[T→G, K→G, K→P, K→G]`: the grace passed while the shell had not ended or could not be described, and the shell was then seen as ended (GW7).
  3. `[T→G, K→G, K→P]`: as list 2, but after the kill the system could not describe the shell, and its end was learned from `try_wait`.

  The list `[T→G]` alone, list 3 of 120 S10, no longer occurs.
- GW11. **With a grace of `0s`** `grace_end` is `t`, so the first look ends the wait: by GW3 (1) or by GW6, and when the shell has not ended yet, which is the usual case, with `K→G` and `K→P` at once (120 S5).
- GW12. **Cannot tell.** An error of (a) or of (b) changes no state of the sequence: the same question is asked again at the next look that reaches it. The first error of (a) in one stop is logged at the level `warn` with the step key and the error; so is the first error of (b). Later errors of the same question in the same stop are not logged. So:
  - A system that cannot say whether the group has a member, at every look: the wait lasts until the grace has passed, and the stop ends by GW6 with list 1.
  - A system that cannot describe the shell, at every look: the wait lasts until the grace has passed, and the stop ends by GW6 and GW7 with list 3. The group is never asked.
  - An error that passes, such as `ProcessGroupError::Unsettled` (017 N12): the next look gets its answer.
- GW13. **A shell without a usable id** (120 K3, unchanged). Nothing can be sent and nothing can be asked for it. At every look the wrapper then calls `try_wait` in the place of (a), which collects a shell that has ended, and it never asks (b). Before the kill, `wake` is `grace_end`; at `grace_end` the two signals of GW6 are dropped as 120 S11 says; after it the wrapper waits for notifications. The sequence comes down to waiting for the shell.
- GW14. **Outcomes and failures of signals** (120 S11, unchanged). Nothing is decided from `Sent` or `NoSuchProcess`, and a signal that the system refuses is logged at `warn` and passed over. In particular the wait does not end because a signal for the group was answered “no such process”: on Linux a group whose leader has ended and is held always answers `Sent` (014 SG4), so that answer says nothing on one of the two systems.
- GW15. **The wrapper waits for a moment only with `clock.sleep_until`** (120 T6, 121 H7): for the deadline of the step, for the end of the grace, for `wake` of GW4, and for the bound of 121 H3. It uses no other timer and reads no other time.

### 5.2 The result

- GE1. E1 to E6 of 120 hold. `stop` is present exactly when GW1 was carried out, with the cause the sequence began with, and `exit` is what the collected status of the shell says, whatever it is. A shell that died of the termination signal gives `signaled 15` also when the rest of its group had to be killed at the end of the grace.
- GE2. `ended_at` is the time of the clock read after the shell has been collected (120 T5, unchanged). For a stopped step the collection follows the look that ended the wait, so `ended_at` is not earlier than the `now` of that look, and with a clock that stands between the moves of a test it is equal to it.
- GE3. The table of 120 E7, for a stopped step:

| What happened | `exit` | `stop` | `ended_at` |
| --- | --- | --- | --- |
| The shell died of the termination signal, and the group was found empty within the grace | `signaled 15` | the cause | the look that found the group empty |
| The shell handled the signal and exited with `c`, and the group was found empty within the grace | `exited c` | the cause | the look that found the group empty |
| The shell ended within the grace, a member was left or the system could not tell, and the grace passed | `signaled 15` or `exited c` | the cause | at or after the end of the grace |
| The grace passed while the shell ran | `signaled 9` | the cause | at or after the end of the grace |

- GE4. **What the result does not say, the log says.** The wrapper writes these lines with `log::warn!`, each at most once in one stop, each with the step key and none with the command or a value of the environment (120 S13):
  - when it goes on by GW6, before it sends: that the grace of the step has passed and its process group is killed;
  - the first error of (a) (as 120 S9 did);
  - the first error of (b), with the `Display` text of the `ProcessGroupError` and of its source.

  The result has no field for any of them (GD12).
- GE5. A stop that began while the command was ending by itself (120 K-L9) is a stop: `stop` is present, and what the command left in its group has received the termination signal, is waited for, and is killed when the grace has passed.

### 5.3 Requests and the normal path

- GR1. From GW1 on a stop request changes nothing, through every state of 5.1 (120 R7): it sends no signal, causes no look, changes neither `wake` nor `grace_end`, and the cause stays. A repeated request never becomes a kill (120 Q5).
- GR2. The daemon’s end is unchanged. `Stopper::request_stop` on a held step whose wrapper waits for its group answers `Ok(StopRequest::Sent)`, any number of times, also while `StartedStep::wait` is pending (120 Q3, Q5, Q6).
- GR3. The deadline of the step plays no part once a stop sequence has begun (120 T3).
- GR4. A shell that the wrapper finds ended by 120 S1 (a) ended by itself: the wrapper asks nothing about its group, waits for nothing, sends nothing, and `stop` is absent (120 S12, E1). That holds when a stop request or a passed deadline is found at the same look, and whatever is left in the group.

### 5.4 The capture

- GC1. The capture of 121 reads through the whole wait, in every state of 5.1, as 121 O3 says: what a member of the group writes while the wrapper waits for it reaches the log, with the time of its read.
- GC2. `ended_at` is GE2, and the bound of 121 H3 is `ended_at.saturating_add(LOG_DRAIN)` as before; both now follow the wait for the group. After a stop the pipes can still be held only by a process that left the group, one of another user, or one that a kill missed (GL1); everything else has ended or was killed, so the capture usually ends with its pipes and not with its bound.
- GC3. The capture makes no look. A pipe that can be read, however often, does not make the wrapper ask (a) or (b): the wait of GW4 ends only by a notification or by the clock.
- GC4. The source file `crates/pero-wrapper/src/capture.rs` is not changed by this task, not in a single line. Code review 1 of 121 (F1, F2) recorded that two of its lines have no test that fails without them; this task has no need to touch either.
- GC5. A look blocks the thread, so nothing is read from the pipes while it runs (GN5). The command is not harmed: a pipe holds what it holds, and a writer that fills it waits (121 O8).

### 5.5 Cost, and who asks

- GN1. `pero_platform::process_group_has_members` is called by the wrapper process only, in the stop sequence only. Nothing that runs in the daemon calls it: not `Launcher`, not `StartedStep`, not `Stopper`, not `request_stop`, not `wrapper_is_alive`. The idle daemon pays nothing for this task, and the lightness budget is untouched (017 C4).
- GN2. A wrapper that is not stopping its step makes no look and has no poll. Its waits are those of 120 and 121.
- GN3. In a stop, while the shell runs, the group is not asked and nothing polls: the only wait on the clock is for the end of the grace.
- GN4. In the state “the shell has ended or cannot be described, and the group is not known to be empty” the wrapper makes at most one look for each `GROUP_POLL` that passes and one for each notification of an ended child, and it leaves that state when the grace has passed at the latest.
- GN5. One look costs one `process_start` and at most one `process_group_has_members`. On macOS 017 measured 21 to 42 microseconds for the look at the group on a quiet machine (its C1). In the prototype of this design, on a machine under load, the longest of 100 such looks at a group with a member and its ended leader took 105 microseconds in one series and 6.4 milliseconds in the other, and the longest look at a group whose only process is the ended leader took 1.9 and 24.6 milliseconds. On Linux by 017 C2: about 10 microseconds for each process of the machine, not measured. When many steps are stopped at the same moment, each wrapper pays for itself (017 N8).

### 5.6 The discipline in the code

K1 to K7 of 120 and Y1 to Y9 of 121 hold. In addition, checked by review and by unit tests:

- GK1. Exactly one function of the crate names `pero_platform::process_group_has_members`. It is a function of the private type that holds the shell (120 K4), and it passes the `Pid` of 120 K3, the one built once from the id that the `Child` value of the shell gave, and no other value.
- GK2. That type answers the look at the group with *cannot tell*, without calling the system, when the shell is collected or has no usable id. The decision is the one of 120 K4, “it has a usable id and it is not collected”, in the same place, and a unit test can ask it over a given id without starting a process.
- GK3. The stop sequence is written against the private interface of 120 K6, which now has four abilities: look whether the shell has ended, look whether its group has a member, collect it, send a signal. Unit tests drive every path of 5.1 with a scripted shell, a recorder and a `ManualClock`: they start no process, send no signal and call no function of the platform that looks at a group.
- GK4. In the code of the stop sequence no look at the group follows a `Signal::Kill`: (b) is asked only in the wait of GW2 to GW4, which ends before any kill is sent.
- GK5. Outside its tests the crate still starts no thread and no task (121 Y1): the look is a plain call.
- GK6. The interim is gone from the crate: no comment and no test of `crates/pero-wrapper` holds the word “Interim” for 122 any more, and the head comment of the module of the stop sequence describes the wait as it is.
- GK7. The crate documentation in `lib.rs` says in one sentence that the wait after the termination signal covers every process of the group and that `GROUP_POLL` is its poll.

## 6. Process safety

Section 6 of the 120 specification (X1 to X11) and section 7 of the 121 specification (XL1 to XL11) bind every session of this task as they stand: the acceptance test author, the developer, the code reviewer, the integration tester, and anyone who experiments with the code. A breach is a P0 finding. What this task adds or restates:

- XG1. **Which ids may be signalled** is 120 X1, unchanged. This task adds no kind of signal and no target: the product still sends `T→G`, `K→G` and `K→P` for a shell that its wrapper started and holds, and nothing else. The new call, the look at the group, only reads (017 G5), and the product makes it for the held shell’s id only (GK1).
- XG2. **A test sends no signal itself** (120 X2). No test of this task, unit or acceptance, calls `pero_platform::send_signal`, and none runs `kill`, `pkill`, `killall` or a script that contains them; the commands of the test steps contain none either. What a test may ask the product to signal is 120 X3: (a) it lets a wrapper stop a step that the test started itself; (b) it calls `Stopper::request_stop` on a `Stopper` of a `StartedStep` that it started and still holds. Case 3 of this task does (b) twice. No test of this task calls the public `pero_wrapper::request_stop`.
- XG3. **The fixed id.** Every scripted shell, every recorder and every gate of a unit test of this task is built over the id 2147483647 and over no other (120 X11). The cases of a shell without a usable id use no id at all, or the numbers 0 and 2147483648, from which no `Pid` can be built. No unit test of this task hands a real process id to anything.
- XG4. **The real sender and the real look stay in `real`** (120 X6). A unit test outside `real` gives every path a recorder and a scripted shell, so it can reach neither `send_signal` nor `process_group_has_members`. This task adds no test to `real`, and no unit test stops a real step: the look of the product over a real group is run by the acceptance tests alone, where a watchdog ends a test whose wrapper hangs.
- XG5. **Everything a test starts ends by itself within 30 seconds** (120 X5, 121 XL3), whatever the wrapper does. The three new commands, LINGER, FINISH and LINGERLOG, give up after 200 rounds of a tenth of a second: 23 seconds as measured here under `/bin/sh` and `/bin/dash` (22.8 to 23.0), like GATE of 120. No command holds a `sleep` longer than 25 and none has a loop without a bound. The process that each of them leaves when its shell dies of the termination signal is that same loop, so it ends with the same bound. Each of them writes less than 20 bytes to a pipe.
- XG6. **Mutants and unfinished code** (120 X7 with the widening of 121 XL2). On a tree that holds a mutant, a condition changed by hand or code that its developer has not finished, exactly these two commands may be run:

  ```
  cargo test -p pero-wrapper --lib -- --skip real::
  cargo test -p pero-acceptance --test wrapper_logs_pure
  ```

  The developer of this task changes the stop sequence itself. So the first command is green before `real::`, any other acceptance target, `cargo test --workspace` or `scripts/check.sh` is run for the first time, and again after every change to the module of the stop sequence or to the type that holds the shell.
- XG7. **What a failing test can leave behind, and for how long.**
  - *Commands.* By XG5 every process of a test step is gone 30 seconds after it was started.
  - *A wrapper that waits for its group, which is new with this task.* A correct wrapper whose step is in the state of GN4 learns that the group is empty only at a poll on the clock. On a test clock that stands, or whose file is gone because its test has failed, that poll never comes: such a wrapper waits without an end, although every process of its step is gone, reading the missing clock file a hundred times a second. In 120 a correct wrapper always ended with its command; this is no longer true for this one state under a test clock. A wrapper on the system clock is not affected: its poll passes every second.
  - *So every case of this task that brings a wrapper into that state lets it go when the case fails* (TR2): it moves the clock, which a test may do, and never signals.
  - *What is still left.* The wrapper of a test process that was killed outright while its step was in that state, which no code of the test can prevent; frozen case 14 of 120 passes through the same state between its two clock moves and has no such help. And a wrapper that hangs for a fault of its own (120 K-L13). Each stays until a person ends it.
  - *So a session never interrupts a running test binary* of `wrapper_grace_group`, `wrapper_run` or `wrapper_logs`. A time limit around a test command is long enough for every watchdog to end the tests by itself, ten minutes at least, and after a run that was cut off all the same the session looks for leftovers before anything else.
- XG8. **Leftovers** (120 X9, 121 XL7). After the tests, and after the 30 seconds of XG5, the session looks with `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-`, `pgrep -fl wrapper_grace_group-`, `pgrep -fl wrapper_run-` and `pgrep -fl wrapper_logs-`, and for every wrapper that the first look finds with `pgrep -P <id of that wrapper>`, which shows a shell that it holds. A process that is left is a finding: its id and its command line are written to `notes.md` or to the integration report, it is not signalled, and no run is repeated before the cause is found.
- XG9. **Output of test runs goes to files** (121 XL8), not through a pipe to another program.
- XG10. **Starting `pero` and waiting** (120 X10). An acceptance test of this task starts a `pero` process only through `pero_acceptance::launcher` and waits only with `wait_for` and `wait_wrapper`. It looks at the processes of its step only by reading: `pero_platform::process_start` and `process_is_alive` for the two ids that its own command wrote into files of its own folder, as frozen case 14 of 120 does. Such an id is looked up and never handed to anything that could signal.
- XG11. **Prototypes and experiments** (120 X8). Code that anyone runs while working on this task signals only a child that it started itself with `process_group(0)` and has not collected, through `pero_platform::send_signal`; its children end by themselves within seconds; its files go under `target/`. No session sends a signal from a shell.

## 7. How it is tested

### 7.1 Time

No test waits for time to pass (CLAUDE.md, “Tests and time”).

- **Unit tests** run the sequence on a `pero_contracts::ManualClock`. The wait of GW4 is a pending sleep of that clock: the test lets the sequence run until it sleeps, checks `pending_sleeps()` and `next_deadline()`, and moves the clock.
- **Acceptance tests** run a real `pero wrapper` on the clock file of the sandbox (`PERO_TEST_CLOCK`, through `pero_acceptance::launcher`). Between the moves of the test the clock stands, so a wrapper that waits for its group does not poll, and `ended_at` is a time the test set. A test learns what the processes of its step do from files that the command writes, never from how long something takes.
- **A real run** polls on the system clock, once a second.

### 7.2 The unit tests

They extend the scripted tests of 120 (`src/tests/sequence.rs`) and the capture tests of 121 that run the wait next to a capture. The script of a shell gains the answers of the group. Because the scripted shell ends inside the call that signals it, and its notification is then already waiting at the first look, a script gives its answers **by the time of the clock** and not by the number of the question: “a member while the clock reads less than T0 + 62 s”, “cannot tell at every look”. A test then asserts what does not depend on how many looks a moment took: the records of the recorder, `next_deadline()`, the result, whether the group was asked at all, and that every look at the group came before any kill (GK4). The one exact number that tests assert is zero: the group is not asked while the shell runs, after a kill, on the normal path, or for a shell that cannot be described.

A unit test has no watchdog, so none awaits something that only a correct sequence brings about: after everything a script does, the test lets the runtime turn and then asserts that the sequence has ended or that it sleeps, as the helpers `outcome` and `sleeps` of 120 do.

### 7.3 The acceptance tests

A new target, `tests/acceptance/tests/wrapper_grace_group/`, with its own `main.rs` and its own `support.rs`; it includes nothing of the targets `wrapper_run` and `wrapper_logs`. `tests/acceptance/Cargo.toml` and the harness under `tests/acceptance/src/` do not change: the target uses `pero_acceptance::{Sandbox, launcher, wait_for, wait_wrapper, t0, STEP_PATH}`, `pero-wrapper`, `pero-contracts`, `pero-platform` and Tokio, which the crate has. Its `support.rs` holds what the two other targets hold in theirs, written anew: the commands of `test-cases.md`, a case with a sandbox and the folders `work` and `attempt` below the apps root, the result file `attempt/attempt-1.result.json` and the log file `attempt/attempt-1.log`, the waits for a file, the lookup of a process whose id a command wrote to a file, the reading of a result and of a log, and the function of TR2.

- TR1. **Every case that starts a wrapper runs everything between `Launcher::start` and `wait_wrapper` inside one call of a function of `support.rs`**, here called `checked`, which takes the case, the `StartedStep` and the checks as a closure. The checks are synchronous: waits with `wait_for`, moves of the clock, reads of files.
- TR2. **When the checks panic, `checked` lets the wrapper go and then lets the panic go on.** It catches the panic with `std::panic::catch_unwind`. Then, inside a second `catch_unwind`, it calls `wait_for` with a look that first moves the clock of the sandbox forward by 3600 seconds and then answers whether `pero_platform::process_is_alive` of `StartedStep::process()` is `Ok(false)`. Then it resumes the first panic with `std::panic::resume_unwind`. A look repeats the move, so a wrapper that needed its deadline, then the end of its grace, then the bound of 121 H3, gets each of them. When this second wait fails on its watchdog too, the wrapper hangs for a fault of its own (120 K-L13): that panic is dropped, and the first one is the one reported.
- TR3. `checked` sends no signal and holds nothing that could: it moves the clock and reads the state of one process (XG2, XG10).
- TR4. After `checked` has returned, the case awaits `wait_wrapper` and asserts the exit code 0.

Why TR1 to TR3 exist is XG7: without them a case that fails while its step has a member left leaves a wrapper that never ends.

**What the cases prove**, in the words of the task: a step whose shell dies of the termination signal at once while a child in its group ignores the signal (LINGER) or goes on to finish its work (FINISH). The wrapper must wait for the child; a file that the child writes after the shell has ended, on the request of the test, shows that it is alive and that no result exists yet; then the grace passes and the group is killed (cases 1 and 3), or the child ends and the stop ends one poll later, long before the end of the grace (case 2). Case 4 shows that the output of such a child reaches the log while the wrapper waits.

### 7.4 Both systems

As in 120, section 7.4: `scripts/check.sh` runs on macOS locally and on Linux in the pull request check. No case of this task can run on one system only, so none needs the rule for such a case (to fail where it cannot run, and to say “did not run” on `std::io::stderr()` elsewhere). The commands use what `sh` of both systems has: `trap` with an empty action and with a command, `( … ) &`, `wait`, `$$`, `$PPID`, `sh -c`, `[`, `if`, `while`, `for`, `$(( ))`, `echo`, and `sleep 0.1` from `/usr/bin:/bin`, all of which the frozen commands of 120 and 121 already use. They were run under `/bin/sh` and `/bin/dash` of macOS (`notes.md`). No case depends on whether a shell replaces itself with its last command: in each command the shell ends in the builtin `wait`.

### 7.5 The frozen tests of 120 and 121: none changes

**For the design reviewer.** This task changes no file under `tests/acceptance/` that exists today: not the targets `wrapper_run` (22 tests), `wrapper_logs` (25) and `wrapper_logs_pure`, and not the harness. Every frozen test must pass unchanged against the new sequence. The argument, case by case; the numbers are those of the 120 and 121 test cases, and “measured” means the prototype of this design on macOS, 100 runs under each of `/bin/sh` and `/bin/dash` (`notes.md`).

| Frozen cases | The step | Why they pass unchanged |
| --- | --- | --- |
| 120: 9, 15, 17, 18, 20. 121: 63, 66, 69 | One process: the shell is the command (`exec sleep 25`), or a shell that runs builtins only | When the shell has ended the group has no member: the first look after the end finds it empty and the stop ends without a move of the clock, with the same `ended_at`. Measured: the first look answered “no” 100 times of 100 in both shells |
| 120: 10. 121: 64 | TRAP, TRAPLOG: the trap of the shell waits for its child before it exits | The child has ended and is collected by the shell before the shell ends, so the group is empty at the first look. Measured: “no” 100 times of 100 in both shells, exit code 7 |
| 120: 11, 12, 13, 19. 121: 65 | STUBBORN, STUBBORNLOG: the shell and its child both outlive the termination signal | The shell runs until the kill, so the group is never asked (GD3), the only wait on the clock is for the end of the grace, as in 120, and after the kill nothing waits on the clock (GD7). Signals, `exit` and `ended_at` are those of 120 |
| 120: 14 | LEFTOVER: the shell dies of the termination signal and its child ignores it | The case moves the clock to the end of the grace after the shell has ended and accepts `ended_at` of T0 + 60 s or T0 + 70 s. With this task the wrapper waits for the child and kills the group at T0 + 70 s, which is the second value. Whether the wrapper looks before or after the second move, the look finds a member and then the grace passed, or both at once: T0 + 70 s either way. The child is killed, so `survived.txt` is not written |
| 120: 16. 121: 67, 68 | A command that ends by itself and leaves a process behind | The normal path is unchanged (GD10): no look, no signal, no wait |
| All others | Nothing is stopped | The stop sequence does not run |

Case 14 of 120 is not tightened. It could now assert T0 + 70 s alone; cases 1 and 3 of this task assert exactly that for the same shape of step, in a new target, so the frozen file is left as it is. Two comments in the frozen files of `wrapper_run` (`main.rs`, line 43, and `timeout.rs`, line 8) say that no case asserts the interim of 120 D4; both stay true and stay as they are.

One thing changes for frozen case 14 without a change of its text: what it can leave behind when its test process is killed between its two moves of the clock (XG7).

## 8. Examples

T0 is `2026-12-25T03:00:00.000Z`. The step has `timeout` `1m` and `grace` `10s`. The clock is the test clock and is moved as said.

**`exec sleep 25`; the clock is moved to T0 + 60 s.** Unchanged against 120 in its result.

```
T0        start of the shell                        started_at = T0
T0+60s    T→G                                       grace_end = T0+70s
          look: the shell has not ended             wake = T0+70s
          notification; look: ended, no member
          K→G (the last kill; it reaches nothing)
          the shell is collected                    ended_at = T0+60s
```

```json
{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"s","attempt":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:01:00.000Z","exit":{"kind":"signaled","signal":15},"stop":"timeout"}
```

**A command whose shell and child both ignore the termination signal (STUBBORN); the clock is moved to T0 + 60 s and then to T0 + 70 s.** Unchanged against 120.

```
T0+60s    T→G                                       grace_end = T0+70s
          look: the shell has not ended             wake = T0+70s
T0+70s    look: not ended, the grace has passed
          K→G, K→P
          notification; look: ended
          K→G (the last kill)
          the shell is collected                    ended_at = T0+70s      exit: signaled 9
```

**A shell that dies of the termination signal while its child ignores it (LINGER); the clock is moved to T0 + 60 s and then to T0 + 70 s.** New with this task: in 120 the child was killed at T0 + 60 s.

```
T0+60s    T→G                                       grace_end = T0+70s
          notification; look: ended, a member       wake = T0+61s
          (the clock stands: the child lives on and may finish its work)
T0+70s    look: ended, a member, the grace has passed
          K→G (the last kill, and the kill of the concept)
          the shell is collected                    ended_at = T0+70s
```

```json
{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"s","attempt":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:01:10.000Z","exit":{"kind":"signaled","signal":15},"stop":"timeout"}
```

**The same shell, and a child that ends after it has saved its work (FINISH), on the system clock; the child ends 3.4 seconds after the signal.**

```
T0+60.0s  T→G                                       grace_end = T0+70.0s
          notification; look: ended, a member       wake = T0+61.0s
T0+61.0s  look: ended, a member                     wake = T0+62.0s
T0+62.0s  look: ended, a member                     wake = T0+63.0s
T0+63.0s  look: ended, a member                     wake = T0+64.0s
T0+63.4s  the child ends; nothing tells the wrapper
T0+64.0s  look: ended, no member
          K→G (it reaches nothing), collected       ended_at = T0+64.0s    exit: signaled 15
```

**LINGER on a system that cannot say whether the group has a member.** As the LINGER example, with *cannot tell* in the place of *a member* at every look, one line in the log of the wrapper for the first of them, and the same signals and the same result. A step that is one process ends there at T0 + 70 s too, not at T0 + 60 s (GD5).

The run id in the examples is only an illustration of its form.

## 9. What changes in 120 and 121

The merged specifications of 120 and 121 are not edited; this section says which of their texts this design replaces. No frozen code and no frozen test is among them (7.5).

### 9.1 Statements of 120

| 120 | In 120 | With this task |
| --- | --- | --- |
| The head note “Interim”, D4, A4 | The wait is for the shell alone | GD1. The interim ends |
| D6, A6 | The kill of the group is sent at most twice: when the grace has passed, and when the shell is seen as ended | Still at most twice: by GW6 when the grace has passed and the shell has not ended, and the last kill (GW8). “When the shell is seen as ended” becomes “before the shell is collected” |
| S2 | The termination signal | Unchanged (GW1) |
| S3 | The wait ends when the shell has ended, or the grace has passed | GW2 to GW5: it ends when the group is empty, or the grace has passed |
| S4 | The kill when the grace has passed and the shell has not ended | GW6: also when the shell has ended and the group was not found empty; then `K→G` alone (GD8) |
| S5 | A grace of `0s` | GW11 |
| S6 | The sweep, at once when the shell is seen as ended | GW8: the last kill, after the wait |
| S7 | The look that does not collect, at once and after every notification | Unchanged, and also made when `wake` has passed (GW2 (a), GW4) |
| S8 | Collecting, after the sweep | GW9: after the last kill; otherwise unchanged |
| S9 | An error of the look is logged once, and from then on the end is learned from `try_wait`: no sweep | GW12: an error is no answer, and the question is asked again. `try_wait` stands in only after the kill (GW7) and for a shell without a usable id (GW13) |
| S10 | Four lists | GW10: three lists. List 1 has the same signals at a different moment; `[T→G]` alone is gone |
| S11, S12, S13 | Outcomes; the normal path; log lines | Unchanged (GW14, GR4, GE4) |
| T5 | `ended_at` after the collection | Unchanged in its words; the collection comes later (GE2) |
| T6 | The clock waits for the deadline and for the end of the grace | GW15: also for `wake` |
| E7, the rows of a stopped step and the note under the table | `ended_at` is the moment the shell had ended | GE3 |
| K3 | A shell without a usable id | Unchanged (GW13) |
| K4 | The one type that holds the shell, and its decision | Also decides and makes the look at the group (GK1, GK2) |
| K6 | A private interface with three abilities | Four (GK3) |
| K-L1 | A process that outlives the shell gets no grace | Gone |
| K-L4 | Without a description of the shell there is no sweep | GL3: the stop then lasts the whole grace and ends with the kill |
| K-L8 | On Linux a program whose first thread has ended is killed before the grace has passed | Gone for the wait: such a program is a member (017 M5) and gets its grace |
| K-L9 | A shell that ends by itself just before the signal: what it left is killed | GE5: what it left is terminated, waited for, and killed when the grace has passed |
| K-L10 | A process that is being created when the kill arrives, on macOS | GL1: it stays, on the paths that kill at the end of the grace |
| Section 8, the first two examples | “the sweep” | Section 8 of this file; the results are the same |
| Section 10.1, the note for 121, second point | “When the shell is collected, the group has been killed (S4, S6)” | It has been found empty or has been killed; who can still hold a pipe is unchanged (GC2) |
| Section 10.1, the note for all users of the harness | “A wrapper that works always ends with its command” | No longer true for one state under a test clock (XG7) |
| Section 10.2 | What 122 may change | Decided here |

### 9.2 Statements of 121

| 121 | With this task |
| --- | --- |
| H2, H3 | Unchanged in their words: `ended_at` and the bound follow the collection, which follows the wait for the group (GC2) |
| H7 | The wrapper also waits for `wake` (GW15) |
| O3, O7 | Unchanged; the wait for the group is one more state through which the capture reads (GC1), and the look at the group is one more look of the stop sequence |
| XL5, and “What 122 changes” of its test cases | Held: no acceptance case of 121 stops a step in which a process outlives the shell (7.5) |
| Section 10, the note for 200 to 203 on a clock that stands | It gains a second case (11.1) |

### 9.3 Code

- `crates/pero-wrapper/src/sequence.rs`: the function of the stop sequence is rewritten by section 5.1; every “Interim” comment goes (lines 9 to 11, 123, 151, 164, 175 to 178 and 181 of the merged file); `GROUP_POLL` is defined here or in a place the developer chooses.
- `crates/pero-wrapper/src/shell.rs`: the interface gains the fourth ability, and the type that holds the shell gains the one function of GK1 with the decision of GK2.
- `crates/pero-wrapper/src/lib.rs`: the export of `GROUP_POLL` and the sentence of GK7.
- `crates/pero-wrapper/src/command.rs`: no change is needed; the developer may touch it only for a signature that the two files above changed.
- Not changed: `capture.rs` (GC4), `launcher.rs`, `adopted.rs` (GN1), `signals.rs`, `document.rs`, `encoder.rs`, `mask.rs`, `logfile.rs`.

### 9.4 Unit tests of 120 and 121

The numbers are those of the 120 test cases; the tests are in `src/tests/sequence.rs`. None is frozen.

| Test | What changes |
| --- | --- |
| 30, 31, 36, 38, 39, 46, 47, 48, the two tests of code review 1 on the first look | Nothing |
| 32, 37 | The records stay `[T→G, K→G]`. The “Interim” note goes, and each also asserts that the group was asked before the kill (case 10 and 11 of this task) |
| 33, 34, 35, 40, 41 | Nothing in their values; each also asserts that the group was asked zero times (case 19) |
| 42, 45 | Nothing in their values; the “Interim” note goes |
| 43 | Replaced by case 23: the records were `[T→G]` at T0 + 60 s and are `[T→G, K→G, K→P]` at T0 + 70 s |
| 44 | Replaced by case 24: the records stay `[T→G, K→G, K→P]`; the wait before the kill now polls, so `next_deadline()` is T0 + 61 s and the look is asked more than once |
| 25 | Nothing (GW13) |
| “a shell that has ended when the grace has passed is not killed”, “a collection that fails after the sweep sends nothing more” | Nothing in their values; the word “sweep” in a name or a comment becomes “the last kill” |
| The tests of 121 that run the wait next to a capture | Nothing: a script that names no group answers *no member* |

## 10. Files and dependencies

The task owns the crate `pero-wrapper` and may touch:

- `crates/pero-wrapper/src/sequence.rs`, `shell.rs`, `lib.rs`, and `command.rs` within the limit of 9.3.
- `crates/pero-wrapper/src/tests/**`.
- `tasks/122-wrapper-grace-group/**`, and the section `## 122-wrapper-grace-group` of `docs/open-questions.md`.
- The acceptance test author only: the new folder `tests/acceptance/tests/wrapper_grace_group/**`.

It does not touch `crates/pero-wrapper/src/capture.rs`, any other source file of the crate, `crates/pero-wrapper/Cargo.toml`, any other crate, the contracts, the platform crate, the harness under `tests/acceptance/src/`, any existing test target, any manifest or `Cargo.lock`.

Dependencies: none is added and no feature is turned on. `pero-platform`, `pero-contracts`, `log` and Tokio with `macros` are in the manifest of the crate already, and the acceptance crate has everything the new target uses.

Size: about 150 changed lines of product code in two files, about 450 lines of unit tests and about 450 lines of acceptance tests. One pull request that a reviewer reads in one session; the part to read with most care is the one function of the stop sequence.

## 11. Notes for other tasks

The main session passes these on.

### 11.1 Notes

- **200 to 203, run engine.**
  - A cancel or a timeout of a step can now take up to the grace of the step also when its command’s shell ends at once, whenever a process of the step lives on: `stop` is present, and `ended_at` is the moment the group was found empty or the grace had passed. A repeated request does not shorten it (GR1). There is no way to ask a wrapper for an immediate kill; if the concept ever wants one, it is a new feature of this crate.
  - `exit` is the status of the shell. `signaled 15` with `stop` present does not say that every process ended in time: the rest of the group may have been killed at the end of the grace (GE1). Nothing in the step state should claim otherwise.
  - A stopped step whose command is several processes can end up to `GROUP_POLL` after its last process (GD4).
  - **Tests on a clock that stands.** A daemon test that stops a step in which a process outlives the shell gets its result only after the test has moved the clock: by `GROUP_POLL` once the process has ended, or to the end of the grace. A step that is one process (`exec …`), or whose shell waits for its children in a trap, needs no move, as in 120. And a test that fails while such a step waits leaves a wrapper that never ends, unless it moves the clock on its way out as TR2 does (XG7). If several targets need that, the function of TR2 belongs in the harness; the acceptance test author of that task moves it there.
  - When many steps are stopped at once on Linux, each wrapper in the state of GN4 passes over `/proc` once a second (GN5).
- **212, recovery.** A wrapper that is killed while it waits for its group leaves what 120 K-L5 says: no result, and the members that outlived the termination signal run on with nobody to kill them. The daemon sees a lost step by `wrapper_is_alive`. Nothing hunts the group: the daemon knows the wrapper’s process, not the group of the step, and once the wrapper is gone the id of the group may be given to anything.
- **123-wrapper-log-cap.** It does not touch the stop sequence, and it keeps GC3: a pipe never makes the wrapper look. One idea that this design did not take and that 123 need not take either: the end of both pipes as one more moment at which to look at the group. It would end some stops sooner; it is not needed for correctness, and it would make the capture and the sequence know of each other.
- **300-assembly.** `process_group_has_members` is never called from the daemon (GN1); the lightness budget tests need no change.
- **The documentation of workflows.** A step whose command starts a process in the background and does not wait for it: on a stop that process gets the termination signal and the grace, and is killed with the group when the grace has passed. On a normal end it is left alone, as before.
- **The next task whose acceptance test author changes the harness.** The two comments that 120 passed on (its section 10.1, the last point) are still out of date; this task does not touch the harness.

### 11.2 Split

None. The task is one pull request (section 10).

### 11.3 Proposed tasks in other crates

None is needed, and this task waits for none.

One is possible, and only the person can want it: a field of `pero_contracts::state::StepResult` that says that the kill at the end of the grace was sent, so that `pero show` could tell “stopped” from “stopped and killed” where the shell itself died of the termination signal. It would be a contracts task, a change of a state file format, and work for 200 and 152 after it. This design does not need it: the log line of GE4 carries the same fact. Assumption GA3.

## 12. Known limits

- GL1. **K-L10 of 120 stays on macOS.** There a signal for a group can miss a process that a member is creating at that moment (014 SG4). When the wait ended because the group was found empty, there is nothing to miss. On the two paths that kill at the end of the grace, such a process can survive: with a shell that had ended, the group is killed once; with a shell that ran, twice, as in 120. After the collection nothing may be sent. Linux has no such gap, and there the last kill also covers the narrow case of 017 N6. GD7 says why no look follows the kill.
- GL2. **A stop can end up to `GROUP_POLL` after the last process.** Nothing tells the wrapper that a process which is not its child has ended. Measured here: for a pipeline or a list of two commands, where every process dies of the termination signal, the first look after the end of the shell still found a dying member in 7 to 50 of 100 runs, depending on the command and the shell; such a stop then ends at the next poll.
- GL3. **A system that cannot answer** (120 K-L4). When `process_start` or `process_group_has_members` fails at every call, as without `/proc` or under a sandbox (017 K7), every stop lasts the whole grace and ends with the kill of the group, also for a step that ended at once (GD5). The daemon’s own liveness check needs the same answers, so Pero is not usable on such a system in any case.
- GL4. **The termination signal can miss a process on macOS too.** Measured here with `sleep 5 | sleep 5`, stopped right after the shell had started: in a third of the runs one `sleep` was being created when the signal arrived, missed it, and ran its 5 seconds. With this task the wrapper sees it as a member, waits, and kills it at the end of the grace if it is still there; in 120 the sweep killed it at once. The stop of such a step is slower than before, and correct.
- GL5. **A process that the wrapper does not see or does not reach.** One that left the group (120 K-L2) is neither waited for nor killed. One of another user that Linux hides is not waited for (017 M7); one that the system shows is waited for during the whole grace and cannot be killed (120 K-L3).
- GL6. **A process that joins the group from outside** (017 N10) is waited for like a member, and one that joins between the last look and the last kill is killed without a grace. No ordinary program does that.
- GL7. **A wrapper that is killed while it waits** (120 K-L5): no result, the members run on, and the shell it held is collected by the system. Recovery is 212.
- GL8. **A wrapper under a test clock that stands** can wait without an end although its step is gone (XG7). This is a limit of tests, not of the product.
- GL9. **A look blocks the wrapper’s thread** for its duration: on Linux milliseconds on a machine with thousands of processes, once a second while the state of GN4 lasts. During a look nothing is read from the output pipes.
- GL10. K-L2, K-L3, K-L5 to K-L7, K-L9 and K-L11 to K-L13 of 120 and the limits of 121 hold as they are.

## 13. Assumptions

Recorded in `docs/open-questions.md` under `## 122-wrapper-grace-group`. None of them has to be answered before development.

- GA1. **For the person.** When the system cannot tell whether the shell has ended or whether the group has a member, the wrapper waits the whole grace and then kills the group; it does not treat “cannot tell” as “empty” (GD5).
- GA2. **For the person.** After the kill at the end of the grace the wrapper does not look at the group again, so K-L10 of 120 stays on macOS (GD7, GL1).
- GA3. **For the person.** The step result does not record that the group had to be killed; a log line of the wrapper does. A field for it would be a contracts task (GD12, 11.3).
- GA4. The poll is one second and is not a setting (GD4).
- GA5. Every stop ends with one kill of the group right before the collection, also when the group was found empty (GD6).
- GA6. A repeated stop request does not shorten the wait for the group and never becomes a kill (GD11; 120 A9).
- GA7. A normal end is unchanged: the group of a command that ended by itself is not looked at, not waited for and not killed (GD10; 120 A5, which is with the person already).
- GA8. The group is asked only after the shell has been seen as ended, and never after a kill (GD3, GD7).
- GA9. A test case that fails lets its wrapper go by moving the clock (TR2).

## 14. Unverified

The design was tried with a throwaway program on macOS (`target/design1-122/`, not committed; `notes.md` says what it did and what it showed). It ran the looks, the signals and the collection of section 5.1 by hand over real `/bin/sh` and `/bin/dash` children through `pero_platform`, without a clock. Not verified:

- GU1. **Everything on Linux.** No Linux machine was used. That `process_group_has_members` answers *a member* for a live child of an ended, held shell and *no member* once the child is gone is 017’s to prove, and its tests passed in its pull request check; that this design works on top of it there is first run by the pull request check of this task. A fault would show as a watchdog failure of cases 1 to 4, or of the frozen cases of 120, in that check, so it cannot reach main unseen.
- GU2. **A real `pero wrapper` end to end.** The prototype was not a wrapper: no `sequence.rs`, no file clock, no capture. That a wrapper on the clock file behaves as section 8 says is first run by the acceptance tests. The developer runs case 1 before the rest.
- GU3. **The function of TR2.** That a look which moves the clock by an hour at every turn lets a waiting wrapper go was not run; it follows from GW3 (2) and from how the file clock reads its file (014).
- GU4. **The cost on Linux** (GN5) is the estimate of 017, measured by nobody.
- GU5. **`Unsettled` under load.** That a look settles within 16 lists while the acceptance tests of the workspace run in parallel on the Linux runner is expected from 017 N12 and not measured; a look that does not settle costs one more poll, which cases 1, 3 and 4 do not notice and case 2 would (it would fail on its watchdog).
