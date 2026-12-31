# 120-wrapper-run: the wrapper runs, times out and stops a step

Design iteration 2. Crate: `pero-wrapper`. Depends on 020-skeleton and 014-platform, both merged. What changed since iteration 1, and which finding of design review 1 caused it, is listed at the top of `notes.md`. No statement was renumbered: new ones have new numbers.

Task 124-wrapper-links changed how the step result is written: by a function of the wrapper itself, which does what `pero_platform::write_atomic` does and opens its temporary file as a new file, so that nothing is written through a link in the attempt folder. Changed: the first sentence of E5. The old and the new text stand in section 7.1 of `tasks/124-wrapper-links/spec.md`, and section 7.2 of that specification lists what else of this file the change touches. This file holds the new text, and it holds from the merge of 124.

**Read section 6 first if you are going to run anything of this task.** This task sends signals to process groups. Section 6 holds the rules for every session that writes, runs, tests or reviews its code.

**Interim.** One behaviour of this task is an interim: after the termination signal the wrapper waits for the shell of the step, and not yet for every process of the step, as the concept asks. Every statement that carries it is marked **Interim**. Decision D4 says why, and section 10.2 names the two tasks that finish it and what they change.

## 1. Scope

The board line: “Runs a command through sh in its own process group with an explicit environment, writes the result file, enforces the timeout with the termination signal, the wait and the group kill; process liveness by PID and start time.”

Task 020 left a wrapper that runs one command and writes the step result, with no timeout and no signal. This task extends that code in place.

In scope:

- The wrapper process leaves the process group of the daemon (decision D1).
- The timeout of a step and the wait after the termination signal (“the grace”), both given by the daemon when it starts the step.
- The stop sequence: the termination signal for the group of the step, the wait, the kill of the group, and what happens to processes that outlive the shell.
- A stop request from the daemon to a running wrapper: from the handle of a step the daemon started, and from a `ProcessRef` for a step that an earlier daemon started.
- Liveness of a wrapper process by PID and start time.
- The step result with `stop` and with the times of the one clock.
- The rules that keep every signal of this task on processes it started (sections 5.9 and 6).

Out of scope:

- **121-wrapper-logs:** capturing the output of the command into the log file of the attempt, timestamps and stream markers, masking of secrets, the size cap. Until 121 the standard output and the standard error of the command go to `/dev/null` (C2). Section 10 says what 121 inherits.
- **200 to 203 (run engine):** passing the timeout and the grace of a step, turning the result into the step state, the result check, retries, cancel. The engine stub in `crates/pero` is not changed by this task and keeps compiling (section 9).
- **212 (recovery):** what the daemon does after a restart with the functions of section 4.4.
- **232 and 301:** the service files and the failure test of a daemon restart under systemd and launchd.
- **017-platform-group-members and 122-wrapper-grace-group:** the wait after the termination signal that covers every process of the step and not only its shell. The concept asks for it, and it needs a function that the platform crate does not have. Both tasks are on the board and are not optional; 300-assembly depends on 122. Until 122 is merged, the behaviour of this task is the interim of D4.

## 2. Decisions

Each decision names what it follows from. A decision the concept does not cover is also an assumption (section 12) and is recorded in `docs/open-questions.md`.

- **D1. Three process groups.** The wrapper process leads a process group of its own, and the shell of the step leads another. Task 020 left the wrapper in the group of the daemon and passed the question here (020 A14). Reasons: the concept says “A step lives separately from the daemon” and “Steps must survive a daemon restart” (Process tracking). A signal for the group of the daemon, such as the interrupt key of a terminal, or the clean-up of a job’s process group that launchd does by default, would otherwise end every wrapper and leave its step running with nobody to enforce the timeout or write the result. A second gain is safety: a mistaken signal for “the group of the wrapper” can then reach only that wrapper. Assumption A1.
- **D2. The wrapper holds the shell as a child it has not collected for as long as it may signal.** While a child has ended but is not collected, the system keeps its process id, and so the id of its process group, away from every other process. The wrapper therefore sees the end of the shell *without collecting it* (`pero_platform::process_start` returns `Ok(None)` for such a process, 014 PS5), sends what it still has to send, and only then collects. After the collection it sends nothing. This is rule H15 of 020 applied to product code. **What this rests on:** the system keeps an ended child, and with it the id, only while its parent neither ignores SIGCHLD nor waits for “any child”, and only until the parent waits for that child. The wrapper keeps all three: it installs a handler for SIGCHLD before the shell is started (R2) and starts no shell without it (R4); it never waits for any child; and it waits for the shell only through the `Child` value of the shell, which it does not drop before the shell is collected (K2).
- **D3. A stop request is the signal SIGTERM for the wrapper process.** It is the only event that reaches a wrapper whose daemon has been restarted: a pipe or a socket of the old daemon is gone. It is private to the crate, as CLAUDE.md asks of what passes between the two ends (“One binary and the wrapper”). Assumption A3.
- **D4. Interim: after the termination signal the wrapper waits for the shell, not yet for the whole step.** The concept gives the wait to the step: “a step first gets a termination signal and time to finish its work: 1 minute by default, configurable per step. If the step has not exited, the whole process group is killed” (Reliability, Stopping), and a step is its whole process group (Resources and concurrency, “Process group per step”); CLAUDE.md says “Stopping sends a termination signal, waits 1 minute by default, then kills the whole group”. So the wait ends when no process of the group is left, or when the grace has passed. This task cannot deliver that: the system reports to the wrapper only the end of its own child, and nothing in `pero-platform` tells whether a process group still has members. It delivers what can be built today. The termination signal goes to the whole group. The wrapper then waits for the shell, at most for the grace. When the shell has ended, whatever is left in its group is killed at once; when the grace has passed, the group is killed. What is missing is limit K-L1: a process of the step that still runs when the shell has ended within the grace gets the termination signal and then the kill, without the rest of the wait.

  The full behaviour comes with two tasks that are on the board: 017-platform-group-members, a function of `pero-platform` that tells whether a process group still has members, and 122-wrapper-grace-group, a wrapper that waits for every process of the group. 300-assembly depends on 122, so the first version is not assembled with the interim. Section 10.2 says what 017 must offer and lists what 122 changes. The statements that carry the interim are S3, S6, S10 (list 1), the note under E7, and the limits K-L1 and K-L8. No acceptance case asserts it (`test-cases.md`, “What 122 changes”), so 122 has no frozen test to change.

  One other way was looked at and not taken: to wait for the end of the output pipes that 121 adds. A pipe ends when every process that holds it has ended or closed it, and that is not the set of the group: a process that sends its output elsewhere, as a server with its own log file does, is in the group and not on the pipe, and a process that left the group may still hold the pipe. So a pipe can prove neither that the group is empty nor that it is not, and 121 decides by itself what a pipe that is still open means (section 10.1).
- **D5. A command that ends by itself is never signalled.** No signal is sent on the normal path, also when the command leaves processes behind in its group. The concept speaks of killing the group on a timeout and on a cancel only. The normal path of every step of every workflow then contains no signal at all. Assumption A5.
- **D6. The kill of the group is sent at most twice, not “until nobody is left”.** Once when the grace has passed, and once when the wrapper sees that the shell has ended. The second one also narrows the gap that 014 measured on macOS, where a signal for a group can miss a process that is being created at that moment (014 SG4). It does not close it: limit K-L10 says who can survive. The wrapper cannot repeat “until the group is empty”, because it cannot know that: on Linux a signal for a group whose leader has ended and is not collected is always answered `Sent` (014 SG4, SG7), and after the collection the group id may not be signalled any more (D2). Assumption A6.
- **D7. The timeout is counted on the clock, from the moment the wrapper starts the command.** The deadline is `started_at + timeout`, and `started_at`, the deadline and `ended_at` are all read from the one `pero_contracts::Clock` (CLAUDE.md, “Clock”). The wait after the termination signal is counted from the moment that signal is sent. Assumption A7.
- **D8. No timeout is given, no timeout is enforced.** The concept makes the timeout of a step required; that is a rule for the workflow and for the engine. The wrapper invents no default, so that the engine stub of 020, which passes none, keeps working. The grace has the default of the concept, one minute, `pero_contracts::workflow::DEFAULT_GRACE`.
- **D9. `/bin/sh` by its fixed path, as 020 decided (020 A4).** Not reopened.
- **D10. One place sends signals.** Every signal goes through `pero_platform::send_signal`, which refuses the id 1 and cannot be given 0 or a negative number (014 PI1, SG3). The crate names that function in one place, and tests replace that place with a recorder (section 5.9). CLAUDE.md, “Platform module”.
- **D11. No new package.** The crate adds the workspace dependency `log` and two features of Tokio (section 9).

## 3. The processes

```
pero daemon          process D, group D
  pero wrapper       process W, group W     child of D      (P1)
    /bin/sh -c …     process P, group P     child of W      (P2)
      …              the processes of the command, group P unless they leave it
```

- The daemon signals W only, with the termination signal only: “please stop your step” (section 5.4).
- The wrapper signals the group P and the process P only, and only while it holds P (section 5.5).
- Nothing in this task signals D, the group D or the group W.

## 4. Interface

Everything of 020 stays as it is, with the same signatures: `Launcher::new`, `Launcher::start`, `StepStart::new`, `StepStart::env`, `StartedStep::process`, `StartedStep::wait`, `WrapperArgs`, `run_wrapper`, `WrapperError` with its five variants, `StartError`, `WaitError`. No public type of 020 loses a trait it has today, the automatic ones included: `Launcher` stays `Debug`, `Clone`, `Send` and `Sync`, and `StartedStep` stays `Debug` and `Send`, so that `crates/pero` compiles unchanged. This task adds what follows. The crate root exports every public item named here.

### 4.1 What the daemon gives a step

```rust
impl StepStart {
    /// The timeout of the step, counted from the moment the wrapper starts the command.
    /// Without this call the wrapper enforces no timeout.
    pub fn timeout(self, timeout: pero_contracts::Duration) -> StepStart;

    /// How long the wrapper waits after the termination signal before it kills the process
    /// group. Without this call it is `pero_contracts::workflow::DEFAULT_GRACE`, 60 seconds.
    pub fn grace(self, grace: pero_contracts::Duration) -> StepStart;
}
```

Both take any value, `0s` included. The last call wins.

### 4.2 Stopping a step the daemon started

```rust
impl StartedStep {
    /// A handle that asks the wrapper of this step to stop its command.
    pub fn stopper(&self) -> Stopper;
}

/// Asks the wrapper of one started step to stop its command. It works while the
/// `StartedStep` it came from is held (Q2) and does nothing afterwards.
/// It implements `Debug`, `Clone`, `Send` and `Sync`, and may be used on any thread (Q6).
pub struct Stopper { /* private */ }

impl Stopper {
    /// Sends the stop request. It does not wait for the step to end.
    pub fn request_stop(&self) -> Result<StopRequest, StopError>;
}

/// What became of a stop request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopRequest {
    /// The system took the request for the wrapper process.
    Sent,
    /// Nothing was sent: the wrapper process is gone, or the step is no longer held.
    NotSent,
}
```

### 4.3 Errors of the two stop functions

```rust
#[derive(Debug, thiserror::Error)]
pub enum StopError {
    /// The process of the step state cannot be found; nothing was sent.
    #[error("cannot find the wrapper process to stop")]
    Process(#[source] ProcessRefError),
    /// The id is 1 or the id of the calling process; nothing was sent.
    #[error("refusing to signal process {pid}: it is not a wrapper")]
    Refused { pid: u32 },
    /// The system did not take the signal.
    #[error("cannot ask the wrapper process {pid} to stop")]
    Signal {
        pid: u32,
        #[source]
        source: pero_platform::SignalError,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum ProcessRefError {
    /// `ProcessRef::pid` is not a process id.
    #[error("the process id {pid} of the step is not valid")]
    Pid {
        pid: u32,
        #[source]
        source: pero_platform::PidError,
    },
    /// `ProcessRef::start` is not the start of a process.
    #[error("the process start {start:?} of the step is not valid")]
    Start {
        start: String,
        #[source]
        source: pero_platform::ProcessStartError,
    },
    /// The system could not tell. This means “unknown”, never “gone”.
    #[error("cannot tell whether the wrapper process {pid} runs")]
    Liveness {
        pid: u32,
        #[source]
        source: pero_platform::ProcessError,
    },
}
```

`Stopper::request_stop` returns only `StopError::Signal`. The messages above are part of the interface.

### 4.4 A step that an earlier daemon started

```rust
/// Whether the wrapper process that the step state names still runs: the same process id
/// with the same start.
pub fn wrapper_is_alive(
    process: &pero_contracts::state::ProcessRef,
) -> Result<bool, ProcessRefError>;

/// Asks the wrapper process that the step state names to stop its command, when that
/// process still runs. It does not wait for the step to end.
pub fn request_stop(
    process: &pero_contracts::state::ProcessRef,
) -> Result<StopRequest, StopError>;
```

### 4.5 The command `pero wrapper`

`run_wrapper(args, clock, input)` keeps its signature and `WrapperError` its variants. It must be called on a Tokio runtime that has the I/O driver, as the one runtime of the binary has: Tokio needs that driver for the listeners of R2 and for the child process, and it panics without it. This is a condition on the caller, as 014 SC4 is for the timer, and the documentation of `run_wrapper` says so. How the process ends:

| The process ends with | Meaning |
| --- | --- |
| Code 0 | The result file is written (E5) |
| Code 1, after one line `pero: …` on standard error | A `WrapperError`: no result file |
| Signal 15 | A stop request came before the wrapper could listen: it started no command and wrote nothing (R3) |
| Code 2 | Wrong usage, as for every command |

### 4.6 The document between the two ends

Private to the crate, as in 020: one JSON object on the standard input of `pero wrapper`. It gains two members. A test outside the crate never writes or reads it.

| Member | Type | Written | Read |
| --- | --- | --- | --- |
| `timeout` | `pero_contracts::Duration` as text, such as `"10m"` | Only when `StepStart::timeout` was called | Absent means no timeout |
| `grace` | The same | Always | Absent means 60 seconds |

The other members and `deny_unknown_fields` stay. The document has no format version: both ends are one executable. A member may be absent on reading so that a document of the 020 form is still a step, which is what a daemon meets when its executable file is replaced while it runs.

### 4.7 The result file

`pero_contracts::state::StepResult`, unchanged, written with `pero_platform::write_atomic` to the path the daemon gave. This task is the first to write the member `stop`. Section 8 has examples.

## 5. Behaviour

“The shell” is the `/bin/sh` process that the wrapper starts for the command, with the process id P. “Held” and “collected” are the two states of a child as in 020 H15: held from the moment the spawn returns, collected from the moment a `try_wait` on it returns a status or an error. “The clock” is the `SharedClock` given to `run_wrapper`.

The statements W2, W3, W6 and W8 of 020 stay. W1 stays except for its clause on the process group (P1). W4 and W5 are restated here with what this task adds. W7 and D7 of 020 (“sends no signal”) end for the crate `pero-wrapper` and stay for `pero`, `pero-api` and `pero-workflow`. Section 10.1 lists every text of 020 that this design replaces.

### 5.1 Process groups

- P1. `Launcher::start` starts the wrapper process in a new process group whose id is the process id of the wrapper process. Everything else of 020 W1 holds: the one argument `wrapper`; an environment that holds `PERO_TEST_CLOCK` when a value was given and nothing else; standard input a pipe that carries the document; standard output `/dev/null`; standard error inherited.
- P2. The wrapper starts the shell in a new process group whose id is P. So the group of the daemon, the group of the wrapper and the group of the step are three different groups; the shell is a child of the wrapper, and the wrapper is a child of the process that called `Launcher::start`.
- P3. `StartedStep::process()` is as in 020 W3: the wrapper process, read once right after the spawn and before the first byte of the document is written.

### 5.2 The command

- C1. The wrapper starts `/bin/sh` with the two arguments `-c` and the command of the step, in the working directory of the step, with an environment that holds exactly the variables of the step.
- C2. The standard input, the standard output and the standard error of the shell are `/dev/null`. A read from standard input finds its end at once. Nothing the command writes to its standard output or standard error appears in the standard output or the standard error of the wrapper or of the daemon. For the two outputs, `/dev/null` holds until 121 replaces it; the other two sentences hold after 121 too.
- C3. The command starts with the default action for SIGTERM and for SIGPIPE: the termination signal ends a command that does not handle it, and a command that writes into a closed pipe dies of SIGPIPE. Nothing is promised for the other signals (limit K-L11).

### 5.3 Time

- T1. `started_at` is the time of the clock read immediately before the shell is started.
- T2. When the step has a timeout, the deadline is `started_at.saturating_add(timeout)`. Without a timeout there is no deadline, and the wrapper never stops the command on its own.
- T3. The wrapper begins the stop sequence with the cause `timeout` when it finds `clock.now() >= deadline` while the shell has not ended and no stop sequence has begun. A time equal to the deadline is enough.
- T4. With a timeout of `0s` the deadline is `started_at`, so the stop sequence begins as soon as the command is started.
- T5. `ended_at` is the time of the clock read after the shell has been collected, on every path on which a shell was started.
- T6. The wrapper waits for a moment only with `clock.sleep_until`: for the deadline, and for the end of the grace. It uses no other timer and reads no other time.

### 5.4 The stop request

- R1. A stop request is the signal SIGTERM for the wrapper process. The functions of 4.2 and 4.4 send it; nothing else of the daemon’s end signals a wrapper.
- R2. The wrapper, in this order: reads its input to the end and reads the document; installs its listeners, first the one for SIGTERM and then the one for SIGCHLD, through the installation it was given (K7); reads `started_at`; starts the shell. The listeners stay for the life of the process.
- R3. So a wrapper process that SIGTERM ended has started no command and has written no result. From the moment the listeners are installed, SIGTERM never ends the wrapper.
- R4. When the installation of a listener returns an error, the wrapper installs nothing more, starts no command and writes the result `NotStarted` by E3. The error text is `cannot listen for SIGTERM: ` or `cannot listen for SIGCHLD: `, followed by the `Display` text of the error that the installation returned. With the installation of the system this happens when `tokio::signal::unix::signal` returns an error; the missing I/O driver of 4.5 is not such an error.
- R5. When the wrapper finds a stop request while the shell has not ended and no stop sequence has begun, it begins the stop sequence with the cause `requested`. A request that arrived between the installation of the listeners and the start of the shell is found at the first look, right after the shell is started.
- R6. A stop request and a passed deadline that are found at the same look give the cause `requested`.
- R7. Once a stop sequence has begun, a stop request changes nothing: it sends no signal, it does not shorten the grace, and the cause stays.
- R8. The wrapper handles no other signal. SIGINT, SIGHUP and the rest keep the action they had when the wrapper was started.

### 5.5 The wait and the stop sequence

The wrapper looks at the state after every event, and never counts events: a notification of SIGCHLD can stand for several children or come late.

- S1. **Running.** After the shell is started, and again after every event, the wrapper looks in this order: (a) has the shell ended? In this state the look is `try_wait` on the shell, which collects it in the same call; the look of S7, which does not collect, belongs to the stop sequence alone. When the shell has ended, the step ended by itself (E1), also when the deadline has passed or a stop request has arrived. (b) Otherwise, has a stop request arrived? Then the stop sequence begins with `requested`. (c) Otherwise, has the deadline passed? Then it begins with `timeout`. (d) Otherwise it waits for the next event: the end of a child, a stop request, or the deadline.
- S2. **The termination signal.** The stop sequence begins with: read `t = clock.now()`, then send `Signal::Terminate` to `SignalTarget::Group(P)`. The end of the grace is `t.saturating_add(grace)`.
- S3. **The wait.** The wrapper then waits for the first of: the shell has ended; the clock has reached the end of the grace. At every look it asks first whether the shell has ended (S7) and only then reads the clock. **Interim (D4):** the wait is for the shell alone; 122 makes it a wait for every process of the group.
- S4. **The kill.** When the clock has reached the end of the grace and the shell has not ended, the wrapper sends `Signal::Kill` to `SignalTarget::Group(P)` and then `Signal::Kill` to `SignalTarget::Process(P)`, once, and from then on waits without a limit for the end of the shell. The second signal is for a shell that has left its own group.
- S5. With a grace of `0s`, S4 follows S2 without a wait, unless the shell has ended in between.
- S6. **The sweep. Interim (D4).** When the wrapper sees, after S2, that the shell has ended, and it still holds the shell, it sends `Signal::Kill` to `SignalTarget::Group(P)` once more, at once. This kills what outlives the shell, and it is sent whether or not S4 was sent. What is interim is the moment: a process that is still in the group when the shell has ended within the grace is killed without the rest of the wait. 122 moves that kill to the end of the grace.
- S7. **Seeing the end without collecting.** During the stop sequence the wrapper learns that the shell has ended from `pero_platform::process_start(P)` returning `Ok(None)`, looked at once when the sequence begins a wait and again after every notification of SIGCHLD. It does not call `try_wait` for that.
- S8. **Collecting.** After the sweep the wrapper collects the shell with `try_wait`. When `try_wait` says that the shell has not ended yet, which happens on macOS for a moment after the system already reports the process as ended, the wrapper waits for the next notification of SIGCHLD and tries again. From the moment the shell is collected the wrapper sends no signal.
- S9. **When the system cannot describe the shell.** If `process_start(P)` returns an error, the wrapper logs it once at the level `warn` and from then on learns the end of the shell from `try_wait`. The shell is then collected at once, so there is no sweep (limit K-L4).
- S10. **The signals of one stop, in order.** Exactly one of these four lists is sent, and nothing else:
  1. `[Terminate→Group, Kill→Group]`: the shell ended within the grace, then the sweep. The usual case. **Interim (D4):** 122 changes this list, because the kill then waits for the group or for the grace.
  2. `[Terminate→Group, Kill→Group, Kill→Process, Kill→Group]`: the grace passed, then the sweep.
  3. `[Terminate→Group]`: by S9 only, the shell ended within the grace.
  4. `[Terminate→Group, Kill→Group, Kill→Process]`: by S9 only, the grace passed.
- S11. **Outcomes.** The wrapper takes no decision from `SignalOutcome::Sent` or `NoSuchProcess` (014 SG4). When `send_signal` returns an error, the wrapper logs it at the level `warn`, with the target and the step key, and goes on as if the signal had been sent. The same holds for a signal that is not sent because the shell has no usable id (K3).
- S12. **The normal path sends nothing.** When the shell ends by S1 (a), no signal has been sent and none is sent, whatever is left in its group.
- S13. A log line of the wrapper never holds the command or a value of the environment of the step.

### 5.6 The end and the result

- E1. **Ended by itself.** `exit` is `Exited { code }` or `Signaled { signal }` as the collected status says, and `stop` is absent.
- E2. **Stopped.** `stop` is `Some(cause)` exactly when S2 was carried out, with the cause the sequence began with. `exit` is what the collected status says, whatever it is: a command that handles the termination signal and exits with a code gives `Exited { code }` with `stop` present.
- E3. **Not started.** When the shell cannot be started, or by R4, `exit` is `NotStarted { error }`, `ended_at` equals `started_at`, and `stop` is absent. When the shell cannot be started, `error` is the `Display` text of the error of the system, in one line; for R4 it is the text that R4 gives, and both times are the time of the clock when the failure is found.
- E4. The result holds `format` `StepResult::FORMAT` and the `run_id`, the `step` and the `attempt` of the document, with `started_at` by T1 and `ended_at` by T5.
- E5. The result is written once, through a temporary file and a rename, after the shell is collected: by a function of the wrapper itself, which does what `pero_platform::write_atomic` does and opens the temporary file as 124 NF1 to NF5 say (124, NS1 to NS5). `run_wrapper` returns `Ok(())` exactly when it is written (020 W6). (Text of 124: the first sentence, which named the function of the platform crate.)
- E6. When `try_wait` returns an error, the shell counts as collected: the wrapper sends nothing more, writes no result and returns `WrapperError::Wait`.
- E7. What the table says:

| What happened | `exit` | `stop` | `ended_at` |
| --- | --- | --- | --- |
| The command exited with the code `c` | `exited c` | absent | when it was collected |
| A signal `n` that the wrapper did not send ended the shell | `signaled n` | absent | when it was collected |
| Stopped; the shell died of the termination signal | `signaled 15` | the cause | when it was collected |
| Stopped; the shell handled the signal and exited with `c` | `exited c` | the cause | when it was collected |
| Stopped; the grace passed | `signaled 9` | the cause | at or after the end of the grace |
| The shell could not be started | `not_started` | absent | `started_at` |

  **Interim (D4):** in the third and the fourth row the shell is collected, and `ended_at` read, as soon as the shell has ended. With 122 that moment is when no process of the group is left or the grace has passed, so `ended_at` can be as late as the end of the grace.

### 5.7 The stop handle

- Q1. `StartedStep::stopper()` may be called any number of times, and a `Stopper` may be cloned. All of them belong to the one step.
- Q2. A `StartedStep` is *held* from the moment `Launcher::start` returns it until `StartedStep::wait` returns, with a status or an error, or until the `StartedStep` is dropped, whichever comes first. A `wait` that is cancelled drops it. A `StartedStep` that is dropped stops being held before its Tokio `Child` is dropped: Tokio collects a dropped child later by itself, at a moment that the crate does not see.
- Q3. `Stopper::request_stop` on a held step sends `Signal::Terminate` to `SignalTarget::Process(W)`, where W is the process id that the spawn gave. It returns `Ok(StopRequest::Sent)` for `SignalOutcome::Sent`, `Ok(StopRequest::NotSent)` for `NoSuchProcess`, and `Err(StopError::Signal { pid, source })` for an error.
- Q4. On a step that is no longer held it returns `Ok(StopRequest::NotSent)` and sends nothing: the process id is then free and may name any process. The same holds when the spawn gave no id that `Pid::new` accepts.
- Q5. A stop request may be repeated. By R7 a repeated request never turns into a kill.
- Q6. **Two steps that cannot be divided.** The held state is shared by the `StartedStep` and its stoppers behind one lock. `request_stop` looks at the state and sends while it has that lock. `StartedStep::wait` makes every poll of the Tokio wait, which is the only place where the wrapper process is collected while the step is held, with the same lock, and it ends the held state in the poll that returns the status or the error, before it gives the lock back. So on any thread, no stop request is sent between the moment the system collects the wrapper process and the moment the step stops being held. No function panics because of the lock: a lock that another thread left poisoned is used as it is.

### 5.8 Liveness and a step of an earlier daemon

- L1. `wrapper_is_alive(process)` converts `process.pid` with `Pid::new` and `process.start` with `ProcessStart::from_str`. A failure gives `ProcessRefError::Pid { pid, source }` or `ProcessRefError::Start { start, source }`, in this order.
- L2. Then it returns `Ok(b)` when `pero_platform::process_is_alive(pid, &start)` returns `Ok(b)`, and `Err(ProcessRefError::Liveness { pid, source })` when that returns an error. By 014 PS9, `Ok(false)` covers a process that is gone, one that has ended and is not collected, another process with the same id, and a process of another user.
- L3. `request_stop(process)` checks in this order, and the first check that fails gives the answer:
  1. `Pid::new(process.pid)`; a failure gives `StopError::Process(ProcessRefError::Pid { .. })`. The id 0 ends here.
  2. The id is 1, or it is `Pid::current()`: `StopError::Refused { pid }`.
  3. `process.start` is read; a failure gives `StopError::Process(ProcessRefError::Start { .. })`.
  4. `process_is_alive(pid, &start)`: an error gives `StopError::Process(ProcessRefError::Liveness { .. })`; `Ok(false)` gives `Ok(StopRequest::NotSent)`.
  5. Only then it sends `Signal::Terminate` to `SignalTarget::Process(pid)` and answers as Q3 does.
- L4. Checks 1 to 3 call nothing of the system. Check 4 only reads. Nothing is sent unless check 4 said `Ok(true)` in the same call, immediately before the send.
- L5. `request_stop` sends the termination signal to one process and nothing else: never a kill, never a group.

### 5.9 The discipline of signals in the code

These are checked by review (test cases R) and by unit tests with a recorder.

- K1. Exactly one function of the crate names `pero_platform::send_signal`. Every path that sends a signal receives that function, or a recorder in its place, as a value.
- K2. The crate contains no `Child::kill`, `Child::start_kill`, `kill_on_drop(true)`, no waiting `Child::wait` on the shell, no `libc`, no `unsafe`, no `cfg(target_os)`, and starts no program other than `/bin/sh` and, in the launcher, the `pero` executable. In particular it never runs `kill`, `pkill` or `killall`. For D2 it also never sets SIGCHLD to be ignored, never waits for “any child”, and does not drop the `Child` value of the shell before the shell is collected.
- K3. The wrapper builds a `Pid` for a signal in one way only: `Pid::new` of the id that the `Child` value of the shell gives, once, when the shell is started. If there is no such id or `Pid::new` refuses it, which no system does to a child that was just started, the shell has no usable id: the wrapper logs that at the level `warn` and sends no signal for this step. A stop sequence then runs as S9 and S11 say: the end of the shell is learned from `try_wait`, every signal is dropped, and the sequence comes down to waiting for the shell. The launcher builds a `Pid` from the id that the spawn of the wrapper process gave. `request_stop` builds one from `ProcessRef::pid`, which the daemon read from a step state file, and uses it only after the checks of L3. No other id reaches a signal: none is computed, negated, read from a file or taken from the output of a command.
- K4. The shell is held in one private type, in one module, which is the only place that calls `try_wait` on it and the only place that builds `SignalTarget::Group`. That type knows whether the shell is collected and sends nothing for a collected shell, whoever asks. The decision “may a signal be sent for this shell”, which is “it has a usable id and it is not collected”, is a part of that type that a unit test can build over a given id without starting a process (cases 47 and 25).
- K5. `Signal::Kill` appears only in the stop sequence of the wrapper. `SignalTarget::Group` is never built for a wrapper process.
- K6. The stop sequence is written against a private interface with three abilities: look whether the shell has ended, collect it, and send a signal. Unit tests drive every path of section 5.5 with a scripted shell and a recorder in place of the system, so those tests start no process and send no signal.
- K7. Exactly one function of the crate names `tokio::signal::unix::signal`. The code that carries out R2 receives the installation of a listener as a value, as it receives the sender of K1, and `run_wrapper` is the one place that hands in the two of the system. A unit test outside `real` hands in an installation that fails, and a recorder (case 68).

### 5.10 The wrapper and the daemon

- N1. After it has read its input, the wrapper reads nothing from the daemon, never looks at its parent process, and does not notice when the daemon ends. The timeout, the stop request, the stop sequence and the result work the same whether or not the daemon lives.
- N2. A log line that cannot be written, for example because the standard error it inherited is closed, is dropped and changes nothing.

## 6. Process safety

A mistake in a signal can end every process of the account that runs it. These rules bind the acceptance test author, the developer, the code reviewer and the integration tester of this task, and anyone who experiments with its code. A breach is a P0 finding.

- X1. **Which ids may be signalled.** Only these three, and only through the product code of sections 5.5, 5.7 and 5.8: the process group and the process of a shell that a wrapper started itself and holds; the process of a wrapper that a `Launcher` started and whose `StartedStep` is held; the process of a `ProcessRef` after the checks of L3. Never 0, never 1, never a negative number, never an id that was computed, never the group of the test process, of a shell of the session or of a daemon. Never an id read from a file or from the output of `ps` or `pgrep`; the `ProcessRef` of a step state is the one id that comes from a file, and it is signalled only by `request_stop`, after L3.
- X2. **A test sends no signal itself.** No test of this task, unit or acceptance, calls `pero_platform::send_signal`, and none runs `kill`, `pkill`, `killall` or a script that contains them. The commands of test steps contain none either. The harness rules H11 and H15 of 020 stay.
- X3. **What a test may ask the product to signal.** (a) It may let a wrapper stop a step that the test itself started. (b) It may call `Stopper::request_stop` on a `Stopper` of a `StartedStep` that it started and still holds. (c) It may call the public `pero_wrapper::request_stop` only with the unchanged value of `StartedStep::process()` of a `StartedStep` that it started and still holds, that is, before it is given to `wait_wrapper` or `wait`. No test passes a `ProcessRef` that it built, changed or kept beyond that moment to the public `request_stop`.
- X4. **A test of a refusal fails before the system is called.** Every case in which nothing may be sent (the ids 0 and 1, the own id, a start that cannot be read, a process that is gone or has another start, a collected shell, a shell or a wrapper without a usable id, a stopper after `wait`) is tested through the recorder of K1 and K6: the test hands in a recorder, and a wrong implementation fails by leaving a record. No such test lets a value reach `send_signal`. X11 fixes the ids of these tests, so that this stays true even when the code under test is wired wrongly.
- X5. **Everything a test starts ends by itself.** Every command of a test step ends by itself within 30 seconds, also when the test fails or the product does nothing. The longest are the commands that sleep for 25 seconds, and the command GATE, which gives up after 200 rounds of a tenth of a second: 23 seconds as measured, because each round also starts a `sleep`. No `sleep` longer than 25, no loop without a bound.
- X6. **The real sender is kept apart.** A unit test in which the product holds the real sender lives in a test module named `real`, so that one filter (`real::`) selects or skips all of them. That is every test that calls the public `run_wrapper`, `Launcher::new` or the public `request_stop`. No unit test stops a step for real: the commands of `real` end at once by themselves, with no timeout and no stop request, so a correct product sends nothing in any unit test, and a stop of a real command is tested only by the acceptance tests, where a watchdog ends a test whose wrapper hangs. A test outside `real` gives every path that could send a recorder in place of the system. It may start the harmless stand-in script of the launcher tests, and nothing in it can send a signal. The tests of K6 and X4 live outside `real`.
- X7. **Mutants and unfinished code.** A mutant of a mutation run, a condition that a reviewer changes by hand, and code that its developer has not finished all change the conditions that these rules rest on. On a tree that holds any of them, the only tests that are run are those of this command:

  ```
  cargo test -p pero-wrapper --lib -- --skip real::
  ```

  It runs the unit tests outside `real`, in which the product never holds the system sender, so nothing can be signalled whatever the code does. Not run on such a tree: `cargo test -p pero-wrapper` without the filter, `cargo test --workspace`, `scripts/check.sh` and the acceptance tests. Each of them runs `real::` or builds the `pero` binary from the tree and starts it. The order for the developer follows: the command above is green before `real::`, the acceptance tests, `cargo test --workspace` or `scripts/check.sh` are run for the first time, and again after every change to the code of sections 5.5, 5.7 and 5.8. Building, formatting and linting run no code of the crate and are not restricted.
- X8. **Prototypes and experiments.** Code that anyone runs while working on this task signals only a child that this code started itself, with `process_group(0)`, and has not collected, through `pero_platform::send_signal`. Its children end by themselves within a few seconds. Its files go under `target/`.
- X9. **Leftovers.** After the tests, and after the 30 seconds of X5, `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"` find nothing that the session started. A process that is left is a finding: its id and its command line are written to `notes.md` or to the integration report, and it is not signalled; a person ends it. After every run in which a test failed on a watchdog, the session looks in this way before it starts another run, and it does not repeat a run that left a wrapper behind before the cause is found. So wrappers that hang (section 7.3) do not pile up, for example over the ten runs of command case 93.
- X10. **Starting `pero` and waiting.** An acceptance test starts a `pero` process only through `Sandbox` or through `pero_acceptance::launcher` (section 7.3), and waits only with `wait_for`. It never awaits `StartedStep::wait` itself: `pero_acceptance::wait_wrapper` does that, after `wait_for` has seen that the wrapper process has ended.
- X11. **Fixed ids.** A unit test hands to a path that could send, with a recorder or without, only these ids:
  - 2147483647, the largest `Pid`, which neither system gives to a process or to a process group: the ids of Linux end near 4 million and those of macOS below 100 000. The system answers “no such process” for it, as the tests of 014 rely on. So nothing is signalled even when the code under test names the system sender by mistake, which is the very fault a recorder is there to find. The scripted id P of cases 30 to 48, and the ids of cases 23 and 59 to 61, are this number.
  - The ids 0 and 1 and the id of the test process itself, in the refusal cases of L3 only: 0 is no `Pid`, `send_signal` refuses 1, and the own id is the test itself.
  - No id at all, or the numbers 0 and 2147483648, from which no `Pid` can be built, in the cases of a shell or a wrapper without a usable id (cases 24 and 25).
  - The id of a child that the test started and holds at that moment (cases 53 and 56).

  No test calls a `request_stop` for a real id that it no longer holds. That a `StartedStep` ends its held state on `wait` and on drop is looked at in the state itself (cases 54 and 55), and what a `Stopper` does afterwards is tested over the fixed id (case 23).

## 7. How it is tested

### 7.1 Time

No test waits for time to pass. A timeout and a grace are moved by the test:

- **In the process, unit tests:** `pero_contracts::ManualClock`. The wrapper’s wait is a pending sleep of that clock; the test waits for it with `wait_for_pending`, checks `next_deadline()` and moves the clock.
- **A real `pero wrapper`, acceptance tests:** the clock file of the sandbox. `pero_acceptance::launcher` gives the wrapper the variable `PERO_TEST_CLOCK`, as the daemon does (020 W1). A pending sleep of that clock reads the file a hundred times a second (014). The test waits with `wait_for` for a file that the command writes, then replaces the clock file with `TestClock::advance`, then waits for the result file. Because the clock stands still between the moves of the test, the times in the result are exact: `started_at` is T0, and `ended_at` is a time the test set.
- **A real run:** the clock is the system clock. A pending sleep ends at the deadline; by 014 SC3 it also wakes at least every 30 seconds to follow a system clock that was set.

`PERO_TEST_CLOCK` reaches the wrapper and never the command (020 W8, frozen by its case 15).

### 7.2 Real processes

The stop sequence is tested with real commands only in the acceptance tests, which have `wait_for` to wait for the moment a command is ready and a watchdog that ends a test whose wrapper hangs. The commands are in `test-cases.md`: each writes a file when it is ready, and each ends by itself within 30 seconds (X5).

The unit tests with real processes (module `real`) cover what needs no such moment and no stop: a normal end, a command that cannot be started, the environment and the group, `/dev/null`, SIGPIPE. They cannot have a watchdog, because code of the crate may not read real time (CLAUDE.md, “Clock”). So each of them runs a command that ends at once by itself, and none sets a timeout or sends a stop request (X6). A wrapper whose wait is broken makes such a test wait without an end, as it would the six unit tests of 020; the acceptance tests then show the same fault under the watchdog.

### 7.3 The harness helper

The acceptance test author adds one file, `tests/acceptance/src/wrapper.rs`, and two lines in `lib.rs` (`mod wrapper;` and `pub use wrapper::{launcher, wait_wrapper};`):

```rust
/// The launcher of this sandbox: it starts `pero wrapper` from the executable under test,
/// on the test clock of the sandbox.
pub fn launcher(sandbox: &Sandbox) -> pero_wrapper::Launcher;

/// Waits, with the watchdog of `wait_for`, until the wrapper process of this step has
/// ended, then collects it and returns its exit status. Sends no signal.
pub async fn wait_wrapper(started: pero_wrapper::StartedStep) -> std::process::ExitStatus;
```

- WH1. `launcher(sandbox)` returns `Launcher::new(pero_exe(), Some(<the path of sandbox.clock()> as an OsString))`. It is the only place of the acceptance crate that names `Launcher::new`. A wrapper started this way gets an environment built from nothing (020 W1), so nothing of the test’s own environment reaches it.
- WH2. `wait_wrapper(started)` takes `started.process()` and panics, with a message that says so, when it is `None`. It converts the id with `Pid::new` and the start with `ProcessStart::from_str`. Then it calls `wait_for`, with a `what` that names the process id of the wrapper, until `pero_platform::process_is_alive(pid, &start)` returns `Ok(false)`; an error of that call means “not yet”. Then it awaits `started.wait()`, panics when that returns an error, and returns the status. It is the only place of the acceptance crate that names `StartedStep::wait`.
- WH3. Why the last step cannot wait long: the test holds the wrapper process as a child that nothing has collected, so `Ok(false)` can only mean that it has ended (014 PS5, PS9), and a wait for an ended child returns its status.
- WH4. Neither function sends a signal, and the acceptance crate has no handle that could signal a wrapper: `StartedStep` offers none.

**When a launcher test fails.** A failed assertion or the watchdog of `wait_for` panics, and the `StartedStep` is dropped, which signals nothing and leaves the wrapper running (020 W3). The command then ends by itself within 30 seconds (X5), and a wrapper that works ends with it; if the sandbox is gone by then, the wrapper cannot write its result and ends with the code 1 and one line on the standard error it inherited from the test. A wrapper that hangs, which is the fault such a test finds, is ended by nothing: no test may signal it (X2), and with its clock file gone it never sees time move again and reads a missing file a hundred times a second. It is found by X9 and ended by a person (limit K-L13). The same holds for the wrapper of a daemon test that fails: after P1 the kill of the group of a dropped `Daemon` (020 H9) reaches the daemon alone.

**Tokio in the test process.** The tests of this task are a new target, `tests/acceptance/tests/wrapper_run/`. A test that uses the launcher is `#[tokio::test(flavor = "local")]`; it calls the blocking `wait_for` between `Launcher::start` and `wait_wrapper`, which is sound because nothing else has to run on its thread in between. Such a test makes Tokio install a handler for SIGCHLD in the test process, where 020 H11 (point 5) says that the tests install none. H15 still holds for the children of the harness in the same process: a handler does not make the system collect a child, only ignoring the signal does, and Tokio collects only children that were started through it.

### 7.4 Both systems

`scripts/check.sh` runs on macOS locally, and on Linux in the pull request check `check (ubuntu-latest)`, which is the one required check; the nightly `check-macos` is a signal only (CLAUDE.md, “Tests”). So the first Linux run of this task’s tests is the pull request check (U1).

The test commands use only what `sh` of both systems has: `trap`, `wait`, `exec`, `$PPID`, `$$`, `( … ) &`, `$(( ))`, and the programs `sleep`, `ps`, `cat` from `/usr/bin:/bin`. `sleep 0.1` is used by the gate command; it is accepted by `sleep` of macOS and of GNU coreutils.

No case depends on whether the shell of the system replaces itself with the last command of a list, which the `sh` of macOS does for a single command only and `dash` does more often (K-L1): a command that must be the shell process itself is started with `exec`, and a command that must keep its shell ends in a builtin. The commands were run under `/bin/sh` and under `/bin/dash` of macOS with the same results (`notes.md`); the `dash` of the Linux runner was not (U7).

## 8. Examples

T0 is `2026-12-25T03:00:00.000Z`. The step has `timeout` `1m` and `grace` `10s`.

**The command `exec sleep 25`, and the clock is moved to T0 + 60 s.** The wrapper finds the deadline, reads t = T0 + 60 s, sends the termination signal to the group, sees that the shell has ended, sends the kill to the group, collects and writes:

```json
{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"s","attempt":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:01:00.000Z","exit":{"kind":"signaled","signal":15},"stop":"timeout"}
```

**A command that ignores the termination signal; the clock is moved to T0 + 60 s and, when the command has seen the signal, to T0 + 70 s.**

```
T0        start of the shell                      started_at = T0
T0+60s    Terminate → Group(P)                    end of the grace = T0+70s
T0+70s    Kill → Group(P), Kill → Process(P)
          the shell has ended: Kill → Group(P)    the sweep
          the shell is collected                  ended_at = T0+70s
```

```json
{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"s","attempt":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:01:10.000Z","exit":{"kind":"signaled","signal":9},"stop":"timeout"}
```

**`Stopper::request_stop()` while `exec sleep 25` runs, the clock never moved:** `"ended_at":"2026-12-25T03:00:00.000Z","exit":{"kind":"signaled","signal":15},"stop":"requested"`.

**A command with `trap 'exit 7' TERM`, stopped by the timeout:** `"exit":{"kind":"exited","code":7},"stop":"timeout"`.

**A command that exits with 3 by itself:** `"exit":{"kind":"exited","code":3}` and no `stop`.

**The listener for SIGTERM cannot be installed, and the installation answers `refused`:** `"ended_at"` equal to `"started_at"`, `"exit":{"kind":"not_started","error":"cannot listen for SIGTERM: refused"}` and no `stop`.

The run id in the examples is only an illustration of its form; a test compares the `RunId` value it passed.

## 9. Files and dependencies

The task owns the crate `pero-wrapper` and may touch:

- `crates/pero-wrapper/Cargo.toml`, `crates/pero-wrapper/src/**`, `crates/pero-wrapper/tests/fixtures/**`. The developer chooses the modules; K4 and X6 fix what must be separable. The six unit tests of 020 stay, as they are or moved, and those that start a real process move into `real`.
- `Cargo.lock`, for the two new edges below and nothing else.
- `tasks/120-wrapper-run/**`, and the section `## 120-wrapper-run` of `docs/open-questions.md`.
- The acceptance test author only: `tests/acceptance/tests/wrapper_run/**`, `tests/acceptance/src/wrapper.rs`, the two lines in `tests/acceptance/src/lib.rs`, and one line in `tests/acceptance/Cargo.toml`. No other line of the frozen harness changes: the two comments of the harness that this design puts out of date stay as they are and are passed on (section 10.1).

It does not touch `crates/pero`, the contracts, the platform crate or any other crate. **The engine stub in `crates/pero/src/engine.rs` needs no change:** every item it uses keeps its signature, it passes no timeout and so gets none (D8), and it never looks at `stop`. The 43 acceptance tests of 020 keep passing; none of them looks at the group of the wrapper process, and its case 16 (the group of the step is not the group of the daemon) holds as before.

Dependencies. No package is new to the workspace.

| Where | Change | Reason |
| --- | --- | --- |
| `crates/pero-wrapper/Cargo.toml` | `log = { workspace = true }` | S9 and S11: a signal that the system refuses must reach the daemon’s log, and a library crate does not print. Adds `log` to the dependency list of `pero-wrapper` in `Cargo.lock` |
| `crates/pero-wrapper/Cargo.toml` | Tokio features `signal` and `macros` added to `rt`, `process`, `io-util` | The listeners of R2 (`tokio::signal::unix::signal`), and `select!` for S1 and S3. `crates/pero` builds Tokio with both already; nothing changes in `Cargo.lock` |
| `tests/acceptance/Cargo.toml` | `pero-wrapper = { workspace = true }` under `[dependencies]` | The helper of 7.3 lives in `src/`. Adds `pero-wrapper` to the dependency list of `pero-acceptance` in `Cargo.lock` |

Tasks 110 and 130 run in parallel and may change `Cargo.lock` too; the two edges above are in the entries of `pero-wrapper` and `pero-acceptance`, which those tasks do not own.

## 10. Notes for other tasks

The main session passes these on.

### 10.1 Notes

- **121-wrapper-logs.** It replaces `/dev/null` for standard output and standard error (C2); standard input stays `/dev/null`. It keeps the order of R2 and the whole of sections 5.5 and 5.9. It adds the masking input to the private document. Its unit test of C2 replaces the one of this task (case 65). It must decide what the wrapper does with a pipe that a process of the command still holds after the shell has ended, on both paths, and in neither may the result wait for such a pipe without a bound:
  - *After a normal end.* By S12 and acceptance case 16 a process that the command left behind is not signalled. Whether the result waits for the pipe of such a process is not frozen: case 16 passes either way.
  - *After a stop.* When the shell is collected, the group has been killed (S4, S6). A pipe can then still be held only by a process that left the group (K-L2), by one of another user (K-L3) or by the survivor of K-L10.
  - A pipe is no way to learn that the group is empty (D4). 122 moves the kill and changes neither of the two points.
- **200 to 203, run engine.** Pass `StepStart::timeout` and `StepStart::grace` from `StepSettings`. Map `stop: timeout` to `FailureReason::Timeout` and `stop: requested` to `FailureReason::Stopped` whatever `exit` says (E2). A wrapper that ended by signal 15 without a result after a stop request started no command (R3). A result that cannot be read, or that a newer wrapper wrote, counts as no result. To stop a step the daemon started itself, use `Stopper`, which has no window for a reused process id; use `request_stop(&ProcessRef)` only for a step adopted after a restart. A request may be repeated (Q5). A wrapper that receives SIGTERM from the system at shutdown, or from `systemctl kill`, which signals every process of the control group, reports `stop: requested` too.
- **212, recovery.** `wrapper_is_alive` returning an error means “unknown”: do not mark a step as lost on it. Look in this order: the result file; then the process; and when the process is gone, the result file once more, because the wrapper writes it just before it ends. The daemon finds a wrapper again by `Attempt::process`, which is the wrapper process (020 W3).
- **232 and 301, the service.** Under systemd the process group plays no part: systemd kills by control group, `KillMode=process` is what keeps wrappers and steps alive, and leaving the group of the daemon neither helps nor harms there. Under launchd the default clean-up is by the process group of the job, so P1 takes the wrappers out of its reach, as 020 already did for the steps; `AbandonProcessGroup` in the setup would do the same once more. This is from reading (U6). The proof of both is the failure test of the concept, a restart of the daemon under the service manager while a step runs, and it belongs to 232 and 301. Cases 21 and 22 of this task check the same without a service manager.
- **All tasks that use the harness: a failing or a killed test can leave a wrapper and a step running.** Before P1 the wrappers of a daemon test died with the process group of the daemon when the `Daemon` was dropped (020 H9), and only the step lived on. Now the group of a daemon is the daemon alone, so the wrapper and its step both live until the command ends: at once for the commands of 020, and for at most 25 seconds for the commands of this task. A wrapper started through `launcher` was never in a group that the harness holds. A wrapper that works always ends with its command, also when its test was killed; a wrapper that hangs is ended by nothing (K-L13). So every command of a test step still ends by itself, and a task that needs one that runs longer states the longest, as X5 does.
- **Texts of 020 that this design replaces.** None of them is frozen code, and no frozen test has to change: H15 and the harness cases 44 to 46 of 020 hold as they are, and case 46 still records exactly `(Group(pid), Kill)`.
  - W1, the clause “without changing the process group of the wrapper process”: replaced by P1.
  - W7, and D7 for the crate `pero-wrapper`: the wrapper now enforces the timeout and sends signals.
  - A14, and the same assumption in `docs/open-questions.md`: replaced by A1.
  - H9, in its effect, and H11 point 2 where it names “the wrappers it started (W1)” as members of the group of a daemon: the group of a held daemon is the daemon alone. The argument of H11 for why the signal is safe is untouched.
  - A18, where it says that the harness kills the process group of the daemon: it still does, and the group no longer holds the wrappers; “wrappers it may have left end by themselves” is now true of every test.
  - Section 10 of 020: the note for 120 and 121 (“today it inherits it, so the harness cleanup of H9 reaches it”) and the note for 232 (“A wrapper inherits the process group of the daemon today”).
- **The next task whose acceptance test author changes the harness: two comments are out of date.** They are in frozen files that this task may not change beyond its two lines, so they are passed on. `tests/acceptance/src/daemon.rs`, line 119: “The group of a held daemon is the daemon and the wrappers it started, never a step”; after P1 it is the daemon alone. `tests/acceptance/src/lib.rs`, line 13: “Start `pero` only through [`Sandbox`], and wait only through [`wait_for`]”; after X10 a test also starts `pero wrapper` through `launcher`, and `wait_wrapper` awaits the end of a wrapper after `wait_for` has seen it. The code of both files is right as it is.

### 10.2 The two tasks that end the interim

Both are on the board. Neither is optional: the concept asks for the behaviour (D4).

**017-platform-group-members** (crate `pero-platform`, no dependency). The interface is 017’s to design. What the wrapper of 122 needs from it:

- *The question.* “Does the process group G still have a member that has not ended?” It is asked for a group whose leader the caller started and has not collected, once per look of the wait and for at most the grace of one step. The answer is yes or no, or an error that means “unknown” and never “empty”, as `process_start` has it (014 PS7).
- *It only reads.* It sends no signal, the signal 0 included, so that `send_signal` stays the one place of the workspace that calls `kill`.
- *A member* is a process whose process group is G at the moment of the call and that has not ended. A process that has ended and waits to be collected is not a member: the shell of a step is in exactly that state while the wrapper holds it, and it must not keep its own group alive. This is the line that `process_start` draws (014 PS5).
- *A process that left the group*, with `setsid`, `setpgid` or job control, is not a member, whoever started it. It gets neither the signals nor the wait (K-L2), and 122 does not look for it.
- *A process of another user* in the group, as after `sudo` or a set-user-id program: it counts as a member wherever the system lets the caller see that it is there, also when the system shows nothing else about it. Where the system hides such processes altogether, as Linux does with `hidepid`, it does not count, and the function does not fail because of it. So such a process makes the wrapper wait the whole grace, and the kill that follows cannot reach it (K-L3).
- *On Linux* no call lists a group, and `kill(-G, 0)` cannot answer the question, because a group whose only member is an ended leader that is not collected still answers “exists” (014 SG4). What is left is `/proc`: the process group and the state of every process (fields 5 and 3 of `/proc/<pid>/stat`). That is one pass over the processes of the machine per look. It is acceptable for a look that happens a few times during a stop, and it must never become something an idle daemon does. 017 says what the function answers for a program whose first thread has ended while others run (K-L8); it should count as a member.
- *On macOS* `proc_listpgrppids` lists the ids of a group and `proc_pidinfo` gives the state of each. Whether the list holds ended processes, and what it gives for a process of another user, is for 017 to measure.
- *Its tests* keep the rules of 014: a test signals only a child it holds. They need a group with a running member, a group whose only member is the ended leader that the test holds, a group that is gone, and the id 2147483647.

Nothing of this was tried here, with one exception: in the prototype of this task `pgrep -g` did not list the ended, held leader of a group on macOS, and listed the two processes that had outlived it.

**122-wrapper-grace-group** (crate `pero-wrapper`; depends on 121 and 017; 300-assembly depends on it). After the termination signal the wrapper waits until the shell has ended and the group has no member left, or until the grace has passed, and then goes on as today. Nothing tells the wrapper that a process which is not its child has ended, so it asks the question of 017 after every notification of SIGCHLD and at a poll on the clock; once a second is the proposal. With a test clock that stands still such a poll never comes, so an acceptance case of 122 in which a process outlives the shell moves the clock.

What 122 changes in this specification:

| Where | In this task | With 122 |
| --- | --- | --- |
| D4, A4 | The interim | The rule of the concept |
| S3 | The wait ends when the shell has ended, or the grace has passed | It ends when the shell has ended and the group has no member, or the grace has passed |
| S4 | The kill is sent when the grace has passed and the shell has not ended | Also when the shell has ended and a member is left; 122 decides whether `Kill→Process(P)` is then still sent |
| S6 | The kill of the group at once when the shell is seen as ended | No kill before the grace has passed while a member is left. 122 decides whether a last kill is still sent for a group that is already empty; looking at the group before collecting would let it close K-L10 |
| S9 | No sweep when the system cannot describe the shell | 122 decides what happens when the question of 017 gets no answer; the proposal is the behaviour of this task |
| S10, list 1 | `[Terminate→Group, Kill→Group]` | Depends on the group: no kill is needed for an empty group, and with a member the kill comes at the end of the grace |
| E7, rows 3 and 4 | `ended_at` is the moment the shell had ended | The moment the group was empty or the grace had passed |
| K-L1 | A limit | Gone. K-L8 holds only if 017 does not count such a program |
| Unit cases 32 and 37 | Assert list 1 | Change with S10 |
| Unit cases 42, 43 and 45 | Script a shell that ends within the grace | Get a scripted answer to the question of 017, as every scripted stop does |
| Acceptance cases | None asserts the interim | None has to change. Case 14 allows two values of `ended_at`; 122 may narrow it to `T0 + 70 s` |

The last row was checked with the prototype on macOS (`notes.md`), with `pgrep -g` in the place of the function of 017 and the stop sequence run once as this task has it and once as 122 would: the exit, the cause and `ended_at` of acceptance cases 9 to 13, 15 and 17 to 19 came out the same both ways, under `/bin/sh` and under `/bin/dash`, and case 14 gave `T0 + 60 s` the one way and `T0 + 70 s` the other. Cases 1 to 8, 16, 21 and 22 stop nothing, and case 20 stops a command that is one process. This says nothing about how 122 will be built; it says that the frozen cases do not stand in its way.

### 10.3 Split

None. The task is one pull request: about 650 lines of product code in one crate, about 750 lines of unit tests and about 650 lines of acceptance tests. The part to read with most care is the stop sequence and the type that holds the shell, about 250 lines. The two tasks of 10.2 are not a split of this one: 017 is in another crate, and 122 needs 017 and 121.

## 11. Known limits

- K-L1. **Interim: a process that outlives the shell gets no grace.** When the shell of the step has ended within the grace while another process of the step still runs, that process is killed at once by S6. Which commands keep a shell next to their program is decided by the shell of the system and not by the workflow: `cd app && ./job` keeps the `sh` of macOS as the parent of `./job`, while `dash` replaces itself with the last command of such a list; a pipeline, and a script whose long command is not its last one, keep the shell everywhere. In this task a program gets its grace when it is the shell process itself, which `exec` before the program gives on every system, or when the script handles the termination signal and waits for its children. This follows from D4 and ends with 122.
- K-L2. A process that leaves the process group of the step, with `setsid` or job control, is not reached by any signal of the wrapper.
- K-L3. A process of the step that runs as another user cannot be signalled; the wrapper logs the refusal and waits for the shell.
- K-L4. When the system cannot describe a process at all, for example without `/proc`, there is no sweep (S9). The timeout, the grace and the kill of the group still work.
- K-L5. A wrapper that is killed, by SIGKILL or by a signal it does not handle (R8), leaves its command running with no timeout and writes no result. The daemon then sees a lost step; nothing kills the command.
- K-L6. `request_stop(&ProcessRef)` looks and then sends. Between the two, the wrapper could end and its id could be given to another process, which would then get one termination signal. The window is a few microseconds and needs the system to reuse that very id in it. `Stopper` has no such window (Q6).
- K-L7. A change of the system clock moves a deadline that is waited for (D7).
- K-L8. On Linux a program whose first thread has ended while others run looks ended to `process_start`. In a stop sequence its group is then killed before the grace has passed. **Interim:** this comes from S6; 017 is asked to count such a program as a member (10.2).
- K-L9. Between the look of S1 (a) and the signal of S2 the shell can end by itself. The result then says `stop` although the command was not interrupted, and processes it left behind are killed.
- K-L10. **A process that is being created when the kill arrives, on macOS.** There a signal for a group can miss a process that a member is creating at that very moment (014 SG4, measured there 1 time in 300). In list 1 of S10 the group is killed once, so the gap is open. In list 2 it is killed twice, and a process that the first kill missed is missed again only if it is itself creating a child when the second arrives. After the shell is collected nothing may be sent (D2), so such a process stays, with no timeout. Linux has no such gap. 122 can close this by looking at the group before it collects (10.2).
- K-L11. A signal that the wrapper process inherited as ignored stays ignored in the command, for example SIGHUP when the daemon was started under `nohup`. The exceptions are SIGTERM and SIGCHLD, which the wrapper handles and which the start of a program therefore resets, and SIGPIPE, which the start of a program resets too. Resetting the others needs the platform crate (C3).
- K-L12. A daemon that a person starts by hand in a terminal: its wrappers are in background process groups of that terminal (P1). If the terminal is set to stop background writers (`stty tostop`), a log line of a wrapper stops that wrapper with SIGTTOU, and its step runs on with nobody watching the timeout. N2 covers a write that fails, not this. A daemon that runs as a service has no terminal.
- K-L13. **A wrapper under test that hangs is ended by nothing.** The tests may not signal it (X2), and the harness holds no handle for it (WH4). After its test has failed it waits on a clock file that is gone. It is found by X9 and ended by a person.

## 12. Assumptions

Recorded in `docs/open-questions.md` under `## 120-wrapper-run`.

- A1. The wrapper leads its own process group (D1).
- A2. Until 121 the output of the command goes to `/dev/null`; standard input is `/dev/null` for good (C2).
- A3. A stop request is SIGTERM for the wrapper process; no other signal is handled (D3, R8).
- A4. **Not an assumption any more: the concept answers the question.** The wait after the termination signal belongs to the step, which is every process of its group. This task delivers the wait for the shell alone as an interim, and 017 and 122 deliver the rest (D4, 10.2). Nothing is asked of the person.
- A5. A command that ends by itself is not signalled, also when it leaves processes behind (D5). **For the person.**
- A6. The kill of the group is sent at most twice (D6); who can survive that is K-L10.
- A7. The timeout counts on the clock from the start of the command; `0s` stops at once; without a timeout nothing is enforced; the grace counts from the termination signal (D7, D8, T4).
- A8. A stop request and a passed deadline at the same look give `requested`; a command that has ended at that look ended by itself (R6, S1).
- A9. A repeated stop request never becomes a kill (R7).
- A10. `stop` is present whenever the termination signal was sent, whatever the exit (E2).
- A11. A signal that the system refuses is logged and waited out; a listener that cannot be installed gives `not_started` (S11, R4).
- A12. A step stopped through a `ProcessRef` accepts the window of K-L6.
- A13. A lost step’s command is not hunted down (K-L5).

## 13. Unverified

The design was tried with a prototype on macOS: a throwaway program under `target/proto-120/` that carries out sections 5.4 to 5.6 with `ManualClock` and real `/bin/sh` and `/bin/dash` children, through `pero_platform::send_signal`. `notes.md` holds what it showed in both iterations. Not verified:

- U1. **Everything on Linux.** No Linux machine was used. Taken from 014 and from reading, by the designer and by design review 1: Linux marks a child as ended before it notifies the parent, so `process_start` returns `Ok(None)` for the ended shell by the time SIGCHLD is notified (014 PS5, PS8); a signal for a group whose leader has ended and is held is answered `Sent` (014 SG4). The pull request check is the first Linux run of the stop sequence, so a red check there is possible. If the first point were false, a stop would end only at the end of the grace, and acceptance cases 9, 10, 15, 17 and 18 would fail on the watchdog in that check; the fault could not reach main unseen. The developer runs command case 92 first.
- U2. **A real `pero wrapper` on the clock file.** The prototype ran the sequence in its own process on a `ManualClock`. The file clock end to end is first run by the acceptance tests; the developer runs cases 5, 6 and 9 before the rest.
- U3. **`Stopper`.** The stop request itself was tried in iteration 1: a termination signal for a stand-in wrapper that the prototype started and held gave the results that R3 and R5 state, in each of the three moments. The held state of Q2 and Q6 was tried in iteration 2 with Tokio’s `Child` and a recorder, on one thread: before `wait` a request is recorded, and after `wait`, after a drop and after a cancelled `wait` it is not. That two threads cannot divide the two steps of Q6 is from reading.
- U4. **macOS orders.** That the system reports the shell as ended by the time SIGCHLD is notified was seen 300 times of 300 and is documented nowhere. The design does not rest on it: S1, S7 and S8 look again after every notification. That `try_wait` can say “not ended” right after `process_start` said “ended” was seen 13 times of 100 after a kill; S8 is there for it.
- U5. **Closed.** Iteration 1 expected `tokio::signal::unix::signal` to return an error on a runtime without the I/O driver; design review 1 ran it, and it panics. R4 no longer rests on that: it is tested through the installation of K7 (case 68), and 4.5 states the driver as a condition.
- U6. **launchd and systemd.** That launchd kills what is left in the process group of a job, and that systemd kills by control group, is from their manuals. This task does not rest on either; 232 and 301 prove it.
- U7. **The `dash` of the Linux runner.** That it replaces itself with the last command of a list, as the `/bin/dash` of macOS does, was not tried. No test case depends on it (7.4).
- U8. **What 017 can do.** The calls named in 10.2 for Linux and macOS are from reading.
