# 120-wrapper-run: the wrapper runs, times out and stops a step

Design iteration 1. Crate: `pero-wrapper`. Depends on 020-skeleton and 014-platform, both merged.

**Read section 6 first if you are going to run anything of this task.** This task sends signals to process groups. Section 6 holds the rules for every session that writes, runs, tests or reviews its code.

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
- A wait that covers the processes that outlive the shell of a step. It needs a function the platform crate does not have. It is a proposed follow-up (section 10.2) and a question for the person (A4).

## 2. Decisions

Each decision names what it follows from. A decision the concept does not cover is also an assumption (section 12) and is recorded in `docs/open-questions.md`.

- **D1. Three process groups.** The wrapper process leads a process group of its own, and the shell of the step leads another. Task 020 left the wrapper in the group of the daemon and passed the question here (020 A14). Reasons: the concept says “A step lives separately from the daemon” and “Steps must survive a daemon restart” (Process tracking). A signal for the group of the daemon, such as the interrupt key of a terminal, or the clean-up of a job’s process group that launchd does by default, would otherwise end every wrapper and leave its step running with nobody to enforce the timeout or write the result. A second gain is safety: a mistaken signal for “the group of the wrapper” can then reach only that wrapper. Assumption A1.
- **D2. The wrapper holds the shell as a child it has not collected for as long as it may signal.** While a child has ended but is not collected, the system keeps its process id, and so the id of its process group, away from every other process. The wrapper therefore sees the end of the shell *without collecting it* (`pero_platform::process_start` returns `Ok(None)` for such a process, 014 PS5), sends what it still has to send, and only then collects. After the collection it sends nothing. This is rule H15 of 020 applied to product code.
- **D3. A stop request is the signal SIGTERM for the wrapper process.** It is the only event that reaches a wrapper whose daemon has been restarted: a pipe or a socket of the old daemon is gone. It is private to the crate, as CLAUDE.md asks of what passes between the two ends (“One binary and the wrapper”). Assumption A3.
- **D4. The grace belongs to the shell.** The termination signal goes to the whole group. The wrapper then waits for the shell, at most for the grace. When the shell has ended, whatever is left in its group is killed at once; when the grace has passed, the group is killed. Concept, Reliability: “a step first gets a termination signal and time to finish its work … If the step has not exited, the whole process group is killed”, and Resources: “A timeout kills the whole group: the agent, its browser and all child processes.” The wrapper cannot wait for the other processes of the group: the system reports only the end of its own child, and nothing in `pero-platform` lists the members of a group. Consequence, stated as limit K-L1 in section 11: a child of a shell that dies of the termination signal gets that signal and is then killed without a wait. Assumption A4, with a question for the person.
- **D5. A command that ends by itself is never signalled.** No signal is sent on the normal path, also when the command leaves processes behind in its group. The concept speaks of killing the group on a timeout and on a cancel only. The normal path of every step of every workflow then contains no signal at all. Assumption A5.
- **D6. The kill of the group is sent at most twice, not “until nobody is left”.** Once when the grace has passed, and once when the wrapper sees that the shell has ended. The second one also closes the gap that 014 measured on macOS, where a signal for a group can miss a process that is being created at that moment (014 SG4). The wrapper cannot repeat “until the group is empty”, because it cannot know that: on Linux a signal for a group whose leader has ended and is not collected is always answered `Sent` (014 SG4, SG7), and after the collection the group id may not be signalled any more (D2). Assumption A6.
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
/// It implements `Debug` and `Clone`.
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

`run_wrapper(args, clock, input)` keeps its signature and `WrapperError` its variants. How the process ends:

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

The statements W2, W3, W6 and W8 of 020 stay. W1 stays except for its clause on the process group (P1). W4 and W5 are restated here with what this task adds. W7 and D7 of 020 (“sends no signal”) end for the crate `pero-wrapper` and stay for `pero`, `pero-api` and `pero-workflow`.

### 5.1 Process groups

- P1. `Launcher::start` starts the wrapper process in a new process group whose id is the process id of the wrapper process. Everything else of 020 W1 holds: the one argument `wrapper`; an environment that holds `PERO_TEST_CLOCK` when a value was given and nothing else; standard input a pipe that carries the document; standard output `/dev/null`; standard error inherited.
- P2. The wrapper starts the shell in a new process group whose id is P. So the group of the daemon, the group of the wrapper and the group of the step are three different groups; the shell is a child of the wrapper, and the wrapper is a child of the process that called `Launcher::start`.
- P3. `StartedStep::process()` is as in 020 W3: the wrapper process, read once right after the spawn and before the first byte of the document is written.

### 5.2 The command

- C1. The wrapper starts `/bin/sh` with the two arguments `-c` and the command of the step, in the working directory of the step, with an environment that holds exactly the variables of the step.
- C2. The standard input, the standard output and the standard error of the shell are `/dev/null`. A read from standard input finds its end at once. Nothing the command writes to its standard output or standard error appears in the standard output or the standard error of the wrapper or of the daemon. For the two outputs, `/dev/null` holds until 121 replaces it; the other two sentences hold after 121 too.
- C3. The command starts with the default action for every signal. In particular the termination signal ends a command that does not handle it, and a command that writes into a closed pipe dies of SIGPIPE.

### 5.3 Time

- T1. `started_at` is the time of the clock read immediately before the shell is started.
- T2. When the step has a timeout, the deadline is `started_at.saturating_add(timeout)`. Without a timeout there is no deadline, and the wrapper never stops the command on its own.
- T3. The wrapper begins the stop sequence with the cause `timeout` when it finds `clock.now() >= deadline` while the shell has not ended and no stop sequence has begun. A time equal to the deadline is enough.
- T4. With a timeout of `0s` the deadline is `started_at`, so the stop sequence begins as soon as the command is started.
- T5. `ended_at` is the time of the clock read after the shell has been collected, on every path on which a shell was started.
- T6. The wrapper waits for a moment only with `clock.sleep_until`: for the deadline, and for the end of the grace. It uses no other timer and reads no other time.

### 5.4 The stop request

- R1. A stop request is the signal SIGTERM for the wrapper process. The functions of 4.2 and 4.4 send it; nothing else of the daemon’s end signals a wrapper.
- R2. The wrapper, in this order: reads its input to the end and reads the document; installs its listeners for SIGTERM and for SIGCHLD; reads `started_at`; starts the shell. The listeners stay for the life of the process.
- R3. So a wrapper process that SIGTERM ended has started no command and has written no result. From the moment the listeners are installed, SIGTERM never ends the wrapper.
- R4. When a listener cannot be installed, the wrapper starts no command and writes the result `NotStarted` by E3, with an error text that names the signal.
- R5. When the wrapper finds a stop request while the shell has not ended and no stop sequence has begun, it begins the stop sequence with the cause `requested`. A request that arrived between the installation of the listeners and the start of the shell is found at the first look, right after the shell is started.
- R6. A stop request and a passed deadline that are found at the same look give the cause `requested`.
- R7. Once a stop sequence has begun, a stop request changes nothing: it sends no signal, it does not shorten the grace, and the cause stays.
- R8. The wrapper handles no other signal. SIGINT, SIGHUP and the rest keep the default action of the system.

### 5.5 The wait and the stop sequence

The wrapper looks at the state after every event, and never counts events: a notification of SIGCHLD can stand for several children or come late.

- S1. **Running.** After the shell is started, and again after every event, the wrapper looks in this order: (a) has the shell ended? Then it is collected and the step ended by itself (E1), also when the deadline has passed or a stop request has arrived. (b) Otherwise, has a stop request arrived? Then the stop sequence begins with `requested`. (c) Otherwise, has the deadline passed? Then it begins with `timeout`. (d) Otherwise it waits for the next event: the end of a child, a stop request, or the deadline.
- S2. **The termination signal.** The stop sequence begins with: read `t = clock.now()`, then send `Signal::Terminate` to `SignalTarget::Group(P)`. The end of the grace is `t.saturating_add(grace)`.
- S3. **The wait.** The wrapper then waits for the first of: the shell has ended; the clock has reached the end of the grace. At every look it asks first whether the shell has ended (S7) and only then reads the clock.
- S4. **The kill.** When the clock has reached the end of the grace and the shell has not ended, the wrapper sends `Signal::Kill` to `SignalTarget::Group(P)` and then `Signal::Kill` to `SignalTarget::Process(P)`, once, and from then on waits without a limit for the end of the shell. The second signal is for a shell that has left its own group.
- S5. With a grace of `0s`, S4 follows S2 without a wait, unless the shell has ended in between.
- S6. **The sweep.** When the wrapper sees, after S2, that the shell has ended, and it still holds the shell, it sends `Signal::Kill` to `SignalTarget::Group(P)` once more. This kills what outlives the shell, and it is sent whether or not S4 was sent.
- S7. **Seeing the end without collecting.** During the stop sequence the wrapper learns that the shell has ended from `pero_platform::process_start(P)` returning `Ok(None)`, looked at once when the sequence begins a wait and again after every notification of SIGCHLD. It does not call `try_wait` for that.
- S8. **Collecting.** After the sweep the wrapper collects the shell with `try_wait`. When `try_wait` says that the shell has not ended yet, which happens on macOS for a moment after the system already reports the process as ended, the wrapper waits for the next notification of SIGCHLD and tries again. From the moment the shell is collected the wrapper sends no signal.
- S9. **When the system cannot describe the shell.** If `process_start(P)` returns an error, the wrapper logs it once at the level `warn` and from then on learns the end of the shell from `try_wait`. The shell is then collected at once, so there is no sweep (limit K-L4).
- S10. **The signals of one stop, in order.** Exactly one of these four lists is sent, and nothing else:
  1. `[Terminate→Group, Kill→Group]`: the shell ended within the grace, then the sweep. The usual case.
  2. `[Terminate→Group, Kill→Group, Kill→Process, Kill→Group]`: the grace passed, then the sweep.
  3. `[Terminate→Group]`: by S9 only, the shell ended within the grace.
  4. `[Terminate→Group, Kill→Group, Kill→Process]`: by S9 only, the grace passed.
- S11. **Outcomes.** The wrapper takes no decision from `SignalOutcome::Sent` or `NoSuchProcess` (014 SG4). When `send_signal` returns an error, the wrapper logs it at the level `warn`, with the target and the step key, and goes on as if the signal had been sent.
- S12. **The normal path sends nothing.** When the shell ends by S1 (a), no signal has been sent and none is sent, whatever is left in its group.
- S13. A log line of the wrapper never holds the command or a value of the environment of the step.

### 5.6 The end and the result

- E1. **Ended by itself.** `exit` is `Exited { code }` or `Signaled { signal }` as the collected status says, and `stop` is absent.
- E2. **Stopped.** `stop` is `Some(cause)` exactly when S2 was carried out, with the cause the sequence began with. `exit` is what the collected status says, whatever it is: a command that handles the termination signal and exits with a code gives `Exited { code }` with `stop` present.
- E3. **Not started.** When the shell cannot be started, or by R4, `exit` is `NotStarted { error }` with the `Display` text of the error in one line, `ended_at` equals `started_at`, and `stop` is absent. For R4 both times are the time of the clock when the failure is found.
- E4. The result holds `format` `StepResult::FORMAT` and the `run_id`, the `step` and the `attempt` of the document, with `started_at` by T1 and `ended_at` by T5.
- E5. The result is written once, with `pero_platform::write_atomic`, after the shell is collected. `run_wrapper` returns `Ok(())` exactly when it is written (020 W6).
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

### 5.7 The stop handle

- Q1. `StartedStep::stopper()` may be called any number of times, and a `Stopper` may be cloned. All of them belong to the one step.
- Q2. A `StartedStep` is *held* from the moment `Launcher::start` returns it until `StartedStep::wait` returns, with a status or an error, or until the `StartedStep` is dropped, whichever comes first. A `wait` that is cancelled drops it.
- Q3. `Stopper::request_stop` on a held step sends `Signal::Terminate` to `SignalTarget::Process(W)`, where W is the process id that the spawn gave. It returns `Ok(StopRequest::Sent)` for `SignalOutcome::Sent`, `Ok(StopRequest::NotSent)` for `NoSuchProcess`, and `Err(StopError::Signal { pid, source })` for an error.
- Q4. On a step that is no longer held it returns `Ok(StopRequest::NotSent)` and sends nothing: the process id is then free and may name any process. The same holds when the spawn gave no id that `Pid::new` accepts.
- Q5. A stop request may be repeated. By R7 a repeated request never turns into a kill.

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
- K2. The crate contains no `Child::kill`, `Child::start_kill`, `kill_on_drop(true)`, no waiting `Child::wait` on the shell, no `libc`, no `unsafe`, no `cfg(target_os)`, and starts no program other than `/bin/sh` and, in the launcher, the `pero` executable. In particular it never runs `kill`, `pkill` or `killall`.
- K3. The wrapper builds a `Pid` for a signal in one way only: `Pid::new` of `std::process::Child::id()` of the shell, once, when the shell is started. If `Pid::new` refuses that id, which no system gives a child, the wrapper logs it at the level `warn`, sends no signal for this step and only waits for the shell. The launcher builds a `Pid` from the id that the spawn of the wrapper process gave. `request_stop` builds one from `ProcessRef::pid`, which the daemon read from a step state file, and uses it only after the checks of L3. No other id reaches a signal: none is computed, negated, read from a file or taken from the output of a command.
- K4. The shell is held in one private type, in one module, which is the only place that calls `try_wait` on it and the only place that builds `SignalTarget::Group`. That type knows whether the shell is collected and sends nothing for a collected shell, whoever asks.
- K5. `Signal::Kill` appears only in the stop sequence of the wrapper. `SignalTarget::Group` is never built for a wrapper process.
- K6. The stop sequence is written against a private interface with three abilities: look whether the shell has ended, collect it, and send a signal. Unit tests drive every path of section 5.5 with a scripted shell and a recorder in place of the system, so those tests start no process and send no signal.

### 5.10 The wrapper and the daemon

- N1. After it has read its input, the wrapper reads nothing from the daemon, never looks at its parent process, and does not notice when the daemon ends. The timeout, the stop request, the stop sequence and the result work the same whether or not the daemon lives.
- N2. A log line that cannot be written, for example because the standard error it inherited is closed, is dropped and changes nothing.

## 6. Process safety

A mistake in a signal can end every process of the account that runs it. These rules bind the acceptance test author, the developer, the code reviewer and the integration tester of this task, and anyone who experiments with its code. A breach is a P0 finding.

- X1. **Which ids may be signalled.** Only these three, and only through the product code of sections 5.5, 5.7 and 5.8: the process group and the process of a shell that a wrapper started itself and holds; the process of a wrapper that a `Launcher` started and whose `StartedStep` is held; the process of a `ProcessRef` after the checks of L3. Never 0, never 1, never a negative number, never an id that was computed, never the group of the test process, of a shell of the session or of a daemon. Never an id read from a file or from the output of `ps` or `pgrep`; the `ProcessRef` of a step state is the one id that comes from a file, and it is signalled only by `request_stop`, after L3.
- X2. **A test sends no signal itself.** No test of this task, unit or acceptance, calls `pero_platform::send_signal`, and none runs `kill`, `pkill`, `killall` or a script that contains them. The commands of test steps contain none either. The harness rules H11 and H15 of 020 stay.
- X3. **What a test may ask the product to signal.** (a) It may let a wrapper stop a step that the test itself started. (b) It may call `Stopper::request_stop` on a `Stopper` of a `StartedStep` that it started and still holds. (c) It may call the public `pero_wrapper::request_stop` only with the unchanged value of `StartedStep::process()` of a `StartedStep` that it started and still holds, that is, before `wait` was awaited. No test passes a `ProcessRef` that it built, changed or kept beyond `wait` to the public `request_stop`.
- X4. **A test of a refusal fails before the system is called.** Every case in which nothing may be sent (the ids 0 and 1, the own id, a start that cannot be read, a process that is gone or has another start, a collected shell, a stopper after `wait`) is tested through the recorder of K1 and K6: the test hands in a recorder, and a wrong implementation fails by leaving a record. No such test lets a value reach `send_signal`.
- X5. **Everything a test starts ends by itself.** Every command of a test step ends by itself within 30 seconds, also when the test fails or the product does nothing. No `sleep` longer than 30, no loop without a bound.
- X6. **The real sender is kept apart.** A unit test in which the product holds the real sender lives in a test module named `real`, so that one filter (`real::`) selects or skips all of them. That is every test that calls the public `run_wrapper`, `Launcher::new` or the public `request_stop`. A test outside `real` gives every path that could send a recorder in place of the system. It may start the harmless stand-in script of the launcher tests, and nothing in it can send a signal. The tests of K6 and X4 live outside `real`.
- X7. **Mutants.** A mutation run changes the conditions that these rules rest on. It may run only the unit tests outside `real`, which send nothing. It never runs the tests of `real` and never the acceptance tests. So a mutant can signal nothing at all.
- X8. **Prototypes and experiments.** Code that anyone runs while working on this task signals only a child that this code started itself, with `process_group(0)`, and has not collected, through `pero_platform::send_signal`. Its children end by themselves within a few seconds. Its files go under `target/`.
- X9. **Leftovers.** After the tests, `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"` find nothing that the session started. A process that is left is a finding: its id and its command line are written to `notes.md` or to the integration report, and it is not signalled.
- X10. **Starting `pero`.** An acceptance test starts a `pero` process only through `Sandbox` or through `pero_acceptance::launcher` (section 7.3), and waits only with `wait_for`.

## 7. How it is tested

### 7.1 Time

No test waits for time to pass. A timeout and a grace are moved by the test:

- **In the process, unit tests:** `pero_contracts::ManualClock`. The wrapper’s wait is a pending sleep of that clock; the test waits for it with `wait_for_pending`, checks `next_deadline()` and moves the clock.
- **A real `pero wrapper`, acceptance tests:** the clock file of the sandbox. `pero_acceptance::launcher` gives the wrapper the variable `PERO_TEST_CLOCK`, as the daemon does (020 W1). A pending sleep of that clock reads the file a hundred times a second (014). The test waits with `wait_for` for a file that the command writes, then replaces the clock file with `TestClock::advance`, then waits for the result file. Because the clock stands still between the moves of the test, every time in the result is exact: `started_at` is T0, and `ended_at` is the time the test last set.
- **A real run:** the clock is the system clock. A pending sleep ends at the deadline; by 014 SC3 it also wakes at least every 30 seconds to follow a system clock that was set.

`PERO_TEST_CLOCK` reaches the wrapper and never the command (020 W8, frozen by its case 15).

### 7.2 Real processes

The stop sequence is tested with real commands only in the acceptance tests, which have `wait_for` to wait for the moment a command is ready. The commands are in `test-cases.md`: each writes a file when it is ready, and each ends by itself within 30 seconds (X5). The unit tests with real processes (module `real`) cover what needs no such moment: a normal end, a command that cannot be started, the environment and the group, `/dev/null`, SIGPIPE, and a timeout of `0s`.

### 7.3 The harness helper

The acceptance test author adds one file, `tests/acceptance/src/wrapper.rs`, and two lines in `lib.rs` (`mod wrapper;` and `pub use wrapper::launcher;`):

```rust
/// The launcher of this sandbox: it starts `pero wrapper` from the executable under test,
/// on the test clock of the sandbox.
pub fn launcher(sandbox: &Sandbox) -> pero_wrapper::Launcher;
```

It returns `Launcher::new(pero_exe(), Some(<the path of sandbox.clock()> as an OsString))`. It is the only place of the acceptance crate that names `Launcher::new`. A wrapper started this way gets an environment built from nothing (020 W1), so nothing of the test’s own environment reaches it. The test holds the wrapper as a `StartedStep`; it has no handle that could kill it, and needs none, because every command ends by itself (X5).

The tests of this task are a new target, `tests/acceptance/tests/wrapper_run/`. A test that uses the launcher is `#[tokio::test(flavor = "local")]`; it calls the blocking `wait_for` between `Launcher::start` and `StartedStep::wait`, which is sound because nothing else has to run on its thread in between.

### 7.4 Both systems

`scripts/check.sh` runs on macOS locally and on Linux in the pull request check. The test commands use only what `sh` of both systems has: `trap`, `wait`, `exec`, `$PPID`, `$$`, `( … ) &`, `$(( ))`, and the programs `sleep`, `ps`, `cat` from `/usr/bin:/bin`. `sleep 0.1` is used by the gate command; it is accepted by `sleep` of macOS and of GNU coreutils.

## 8. Examples

T0 is `2026-12-25T03:00:00.000Z`. The step has `timeout` `1m` and `grace` `10s`.

**The command `exec sleep 30`, and the clock is moved to T0 + 60 s.** The wrapper finds the deadline, reads t = T0 + 60 s, sends the termination signal to the group, sees that the shell has ended, sends the kill to the group, collects and writes:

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

**`Stopper::request_stop()` while `exec sleep 30` runs, the clock never moved:** `"ended_at":"2026-12-25T03:00:00.000Z","exit":{"kind":"signaled","signal":15},"stop":"requested"`.

**A command with `trap 'exit 7' TERM`, stopped by the timeout:** `"exit":{"kind":"exited","code":7},"stop":"timeout"`.

**A command that exits with 3 by itself:** `"exit":{"kind":"exited","code":3}` and no `stop`.

The run id in the examples is only an illustration of its form; a test compares the `RunId` value it passed.

## 9. Files and dependencies

The task owns the crate `pero-wrapper` and may touch:

- `crates/pero-wrapper/Cargo.toml`, `crates/pero-wrapper/src/**`, `crates/pero-wrapper/tests/fixtures/**`. The developer chooses the modules; K4 and X6 fix what must be separable. The six unit tests of 020 stay, as they are or moved, and those that start a real process move into `real`.
- `Cargo.lock`, for the two new edges below and nothing else.
- `tasks/120-wrapper-run/**`, and the section `## 120-wrapper-run` of `docs/open-questions.md`.
- The acceptance test author only: `tests/acceptance/tests/wrapper_run/**`, `tests/acceptance/src/wrapper.rs`, the two lines in `tests/acceptance/src/lib.rs`, and one line in `tests/acceptance/Cargo.toml`.

It does not touch `crates/pero`, the contracts, the platform crate or any other crate. **The engine stub in `crates/pero/src/engine.rs` needs no change:** every item it uses keeps its signature, it passes no timeout and so gets none (D8), and it never looks at `stop`. The 43 acceptance tests of 020 keep passing; none of them looks at the group of the wrapper process, and its case 16 (the group of the step is not the group of the daemon) holds as before.

Dependencies. No package is new to the workspace.

| Where | Change | Reason |
| --- | --- | --- |
| `crates/pero-wrapper/Cargo.toml` | `log = { workspace = true }` | S9 and S11: a signal that the system refuses must reach the daemon’s log, and a library crate does not print. Adds `log` to the dependency list of `pero-wrapper` in `Cargo.lock` |
| `crates/pero-wrapper/Cargo.toml` | Tokio features `signal` and `macros` added to `rt`, `process`, `io-util` | The listeners of R2 (`tokio::signal::unix::signal`), and `select!` for S1 and S3. `crates/pero` builds Tokio with both already; nothing changes in `Cargo.lock` |
| `tests/acceptance/Cargo.toml` | `pero-wrapper = { workspace = true }` under `[dependencies]` | The helper of 7.3 lives in `src/`. Adds `pero-wrapper` to the dependency list of `pero-acceptance` in `Cargo.lock` |

Tasks 110 and 130 run in parallel and may change `Cargo.lock` too; the two edges above are in the entries of `pero-wrapper` and `pero-acceptance`, which those tasks do not own.

## 10. Notes for other tasks

### 10.1 Notes

- **121-wrapper-logs.** It replaces `/dev/null` for standard output and standard error (C2); standard input stays `/dev/null`. It keeps the order of R2 and the whole of sections 5.5 and 5.9. It must decide what the wrapper does with a pipe that a process left behind by the command still holds after the shell has ended: by S12 and acceptance case 16 the result of a command that ended by itself does not wait for such a process and the process is not signalled. It adds the masking input to the private document. Its unit test of C2 replaces the one of this task (case 65).
- **200 to 203, run engine.** Pass `StepStart::timeout` and `StepStart::grace` from `StepSettings`. Map `stop: timeout` to `FailureReason::Timeout` and `stop: requested` to `FailureReason::Stopped` whatever `exit` says (E2). A wrapper that ended by signal 15 without a result after a stop request started no command (R3). A result that cannot be read, or that a newer wrapper wrote, counts as no result. To stop a step the daemon started itself, use `Stopper`, which has no window for a reused process id; use `request_stop(&ProcessRef)` only for a step adopted after a restart. A request may be repeated (Q5). A wrapper that receives SIGTERM from the system at shutdown reports `stop: requested` too.
- **212, recovery.** `wrapper_is_alive` returning an error means “unknown”: do not mark a step as lost on it. Look in this order: the result file; then the process; and when the process is gone, the result file once more, because the wrapper writes it just before it ends. The daemon finds a wrapper again by `Attempt::process`, which is the wrapper process (020 W3).
- **232 and 301, the service.** Wrappers no longer share the process group of the daemon (P1), so a clean-up by process group, which launchd does by default for a job, does not reach them. systemd kills by control group and still needs `KillMode=process`. The failure test of the concept (restart the daemon under the service manager while a step runs) is theirs; cases 21 and 22 of this task check the same without a service manager.
- **The acceptance harness.** The comment in `tests/acceptance/src/daemon.rs` that says the group of a held daemon holds “the daemon and the wrappers it started” is out of date after P1: the group holds the daemon alone. The code is right as it is. A later harness task may correct the comment (P3).
- **Platform, optional.** See 10.2.

### 10.2 Proposed follow-up, only if the person answers A4 with “the grace must cover every process of the step”

- `015-platform-group-members` (crate `pero-platform`): a function that tells which processes are in a process group, on Linux and macOS. No dependency.
- `122-wrapper-grace-group` (crate `pero-wrapper`): after the termination signal the wrapper waits until no process of the group is left or the grace has passed, checking once a second on the clock. Depends on 120 and on 015.

### 10.3 Split

None. The task is one pull request: about 600 lines of product code in one crate, about 700 lines of unit tests and about 600 lines of acceptance tests. The part to read with most care is the stop sequence and the type that holds the shell, about 250 lines.

## 11. Known limits

- K-L1. **The grace of a compound command.** `cd app && ./job` keeps the shell as the parent of `./job`. The termination signal reaches both; the shell dies of it at once; by S6 `./job` is then killed without the wait. A command gets its grace when the shell replaces itself with it (a single command, or `exec` before the last one) or when the script handles the signal and waits for its children. This follows from D4.
- K-L2. A process that leaves the process group of the step, with `setsid` or job control, is not reached by any signal of the wrapper.
- K-L3. A process of the step that runs as another user cannot be signalled; the wrapper logs the refusal and waits for the shell.
- K-L4. When the system cannot describe a process at all, for example without `/proc`, there is no sweep (S9). The timeout, the grace and the kill of the group still work.
- K-L5. A wrapper that is killed, by SIGKILL or by a signal it does not handle (R8), leaves its command running with no timeout and writes no result. The daemon then sees a lost step; nothing kills the command.
- K-L6. `request_stop(&ProcessRef)` looks and then sends. Between the two, the wrapper could end and its id could be given to another process, which would then get one termination signal. The window is a few microseconds and needs the system to reuse that very id in it. `Stopper` has no such window.
- K-L7. A change of the system clock moves a deadline that is waited for (D7).
- K-L8. On Linux a program whose first thread has ended while others run looks ended to `process_start`. In a stop sequence its group is then killed before the grace has passed.
- K-L9. Between the look of S1 (a) and the signal of S2 the shell can end by itself. The result then says `stop` although the command was not interrupted, and processes it left behind are killed.

## 12. Assumptions

Recorded in `docs/open-questions.md` under `## 120-wrapper-run`.

- A1. The wrapper leads its own process group (D1).
- A2. Until 121 the output of the command goes to `/dev/null`; standard input is `/dev/null` for good (C2).
- A3. A stop request is SIGTERM for the wrapper process; no other signal is handled (D3, R8).
- A4. The grace belongs to the shell, and what outlives the shell is killed at once (D4). **For the person:** whether the grace should cover every process of the step (10.2).
- A5. A command that ends by itself is not signalled, also when it leaves processes behind (D5). **For the person.**
- A6. The kill of the group is sent at most twice (D6).
- A7. The timeout counts on the clock from the start of the command; `0s` stops at once; without a timeout nothing is enforced; the grace counts from the termination signal (D7, D8, T4).
- A8. A stop request and a passed deadline at the same look give `requested`; a command that has ended at that look ended by itself (R6, S1).
- A9. A repeated stop request never becomes a kill (R7).
- A10. `stop` is present whenever the termination signal was sent, whatever the exit (E2).
- A11. A signal that the system refuses is logged and waited out; a listener that cannot be installed gives `not_started` (S11, R4).
- A12. A step stopped through a `ProcessRef` accepts the window of K-L6.
- A13. A lost step’s command is not hunted down (K-L5).

## 13. Unverified

The design was tried with a prototype on macOS: a throwaway program under `target/proto-120/` that carries out sections 5.4 to 5.6 with `ManualClock` and real `/bin/sh` children, through `pero_platform::send_signal`. `notes.md` holds what it showed. Not verified:

- U1. **Everything on Linux.** No Linux machine was used. Taken from 014 and from reading: that `process_start` returns `Ok(None)` for the ended shell by the time SIGCHLD is notified (014 PS5, PS8); that a signal for a group whose leader has ended and is held is answered `Sent` (014 SG4); that `dash` runs the test commands as `bash` does. The pull request check is the first Linux run. If the first point were false, a stop would wait for a notification that never comes; acceptance cases 9 to 15 would then fail on the watchdog in that check, so the fault could not reach main unseen.
- U2. **A real `pero wrapper` on the clock file.** The prototype ran the sequence in its own process on a `ManualClock`. The file clock end to end is first run by the acceptance tests.
- U3. **`Stopper`.** The stop request itself was tried: a termination signal for a stand-in wrapper that the prototype started and held gave the results that R3 and R5 state, in each of the three moments (before the listener, between the listener and the start of the shell, while the command ran). The held flag of Q2 with Tokio’s `Child` was not prototyped.
- U4. **macOS orders.** That the system reports the shell as ended by the time SIGCHLD is notified was seen 300 times of 300 and is documented nowhere. The design does not rest on it: S1, S7 and S8 look again after every notification. That `try_wait` can say “not ended” right after `process_start` said “ended” was seen 13 times of 100 after a kill; S8 is there for it.
- U5. **A listener that cannot be installed (R4).** The unit test builds a runtime without the I/O driver and expects `tokio::signal::unix::signal` to return an error there; that was read, not run.
- U6. **launchd.** That it kills what is left in the process group of a job is from its manual page, not tried.
