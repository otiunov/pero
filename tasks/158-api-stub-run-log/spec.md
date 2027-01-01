# 158-api-stub-run-log: specification

Design iteration 2; what design review 1 asked for and what was done is in `notes.md`, “Design 2”. Board line: “Split from 151 by its design, confirmed in design review 1: `run_log` of the stub engine: the log of a seeded attempt, tail, search, read from a position, the cut forward read of note 151.5 of 021, following a log that a test lets grow with `set_run`”. Part: API, CLI, MCP, crate `pero-api`. Depends on 151, which is merged; the design also reads 013, 015, 019, 021, 112, 121, 123, 140, 150, 154, 156 and 160, all merged, so nothing waits.

The task is the third command that reads runs. 151 put the runs into the seed of the stub and served `run_list` and `run_show`; this task puts the log of an attempt into the seed and serves `run_log`. The hand-over is `tasks/151-api-runs/spec.md`, section 12, the note for 158, and its part 12.1.

Names used below. *The stub* is the stub engine of 154: the module `pero_api::stub`. *The seed* is the value that a test builds and gives to the stub. *An address* is a `RunRef`. *An entry* is a `pero_contracts::step_log::LogEntry`: a *line*, which is one line of output or one part of one, or *the note* about a dropped middle. *A log* is the list of entries that a seed states for one attempt. “013, B15” is rule B15 of the specification of 013, in the wording that 021 gave it; “015, F2”, “112, AT2” and “151, RS9” are statements of those tasks. A statement without a task number is one of this specification. *Frozen*, *shown* and *default* are the three tags of section 6, FS1.

## 1. Scope

In scope:

- The log of a seeded attempt: five functions of `AttemptSeed`, one more step of the check of a seed, and one variant of `SeedError` with an error type of its own behind it.
- `run_log` of the stub, in the four cells of its row of the run table of 013, section 7, with the rules 013, B1 to B6, B8 and B12 to B20.
- The cut forward read that note 151.5 of 021 asks for: a seed leads to an answer of a request with `after` that holds no entry and has `more` true.
- Following: a log that a test lets grow with `Stub::set_run` between two requests, and an attempt that it lets end.
- The fixtures that 013, section 11 and 015, section 10 ask of “151 to 153 and 161”, as logs of the test cases: an escape sequence and control characters, the note at a position below the one that was sent, a long line in entries that continue each other, and a line that stays cut short until a later `set_run`.
- The unit tests of `pero-api` that name the served commands, and the file list of the search of the source (section 8).

Out of scope, each with its owner:

- `run_start`, `run_rerun`, `run_resume` and `run_cancel` of the stub: 159. `daemon_reload` of the stub: 155.
- `run_log` of the daemon over the state store, with the checks of note 151.2 of 021, the cut tail of note 151.3, the daemon’s log and the errors of a file: 303. This task calls no function of `pero-state`.
- What writes a log: the wrapper, 121 and 123. What a client prints of an entry: 152, 153 and 161.
- `log_stop` of the step result (019) and its place in an API view (024): no answer of `run_log` carries it, and nothing here builds a step result.
- A model of what a file can be and a list of entries cannot: a fragment at the end, a damaged line, a header that does not read, an entry that is no file (section 7).

## 2. What exists and what this task does with it

- `crates/pero-api/src/stub/` (154, 156, 151) holds the seed, its check in seven steps, the stub with its state behind a lock, and thirteen commands in `mod.rs`, `check.rs`, `change.rs`, `list.rs` and `runs.rs`. The other six commands are answered `unavailable` through one macro call, `not_served!`. This task takes `RunLogRequest` out of that list and serves it; five stay.
- `AttemptSeed`, `StepSeed` and `RunSeed` of 151 state a run through functions. `AttemptSeed` holds an `Attempt` today and nothing else. 151, 5.7 lets a later task add functions to it “with private fields behind them”, and says that two values that today’s functions made compare as today.
- `pero_contracts::api` has `RunLogRequest` with `validate`, `RunLogResponse`, `LogItem`, `LogBudget` and `log_entry_bytes` (013, 5.9). `pero_contracts::step_log` has `LogEntry`, `LogLine`, `LogGap`, `LogStream`, `LogPosition`, `LogHeader`, `LogMap` and `LogEncodeError` (015). The stub adds no type of its own to an answer.
- `pero_state::LogStore::read_log` (112) is the read of the daemon: it chooses the attempt, reads one version of the file and returns the answer of the command. 013, B15 and B17 were reworded by 021 to allow what it returns when it stops at its bound of 64 MiB. The stub repeats that read in memory, over a list of entries (decision D5); it does not call the store.
- The acceptance targets `tests/acceptance/tests/api_stub/`, `api_stub_apply/` and `api_stub_runs/` are frozen. So is `dashboard_ui/` of 160, the fourth target that builds a `Stub`: its case 30 serves one with a seed of one user and asks it for `daemon_status`, `workflow_list` and `run_list`. This task adds a target of its own (decision D14). No line of the four changes (section 10).

## 3. Decisions

- **D1. The log of an attempt is part of the seed, stated entry by entry through `AttemptSeed`.** Three functions add an entry: a line, a part that continues a line, and the note. A test never writes a literal of `LogLine` or of `LogGap`. Reasons: 151, D2 (a run is stated through builder values, so that a task that adds a member to a contract type breaks no test) and its 5.7; the hand-over of 151, section 12. A log belongs to an attempt, as a log file does (the concept, “Logs”: “one file per attempt”), so it moves with the attempt through `StepSeed::attempt`, `RunSeed::step`, `Seed::run` and `Stub::set_run`, and none of those signatures changes. Assumption A1.
- **D2. An attempt has a log with no entry until a function adds one, and `without_log` says that nothing is where the log would be.** The two are different for an attempt that has ended: a log with no entry is answered with no entry, and a missing log is `not_found` (013, B13). The first is the default, so that a seed of 151, whose attempts call no function of this task, is answered 200 for every attempt and no client test meets `not_found` for a reason that it did not state. Assumption A2.
- **D3. Positions are those that 015 gives the file that would hold the entries.** The first entry has the position 0, a line is followed by its position plus its bytes in a file, and the entry after the note has the position of the note plus its `bytes` (015, F2). The stub computes them from the entries; it writes no file and keeps no header. So a test of a client computes a position with `log_entry_bytes` or with `LogMap` over the bytes that `LogHeader::encode` and `LogEntry::encode` give, and gets what the stub answers. 013, B18; the hand-over of 151. Assumption A3.
- **D4. The check of a seed gets one step for logs, after the seven that it has.** It refuses an entry that `LogEntry::encode` refuses, a second note, and a log whose end does not lie below the largest position. Nothing else of a log is compared. Reasons: with these three every log of a stub is a file that keeps 015, F6.1, F6.4 and F6.6 and has distinct, rising positions, so the stub needs neither of the two checks of note 151.2 of 021, never gives a client a `next` that does not rise (112, A8), and never answers `internal`. 154, 5.6 and 151, RS9 (a new check comes after those that exist and refuses none of the seeds that were accepted). Assumption A4.
- **D5. `run_log` of the stub is the read of 112 in memory.** The choice of the attempt, `ended`, the missing log, the empty log, the tail, the forward read, the search and the positions follow 112, AT2 to AT4, FI3, FI4, TL3, TL4, FW1 to FW6, SR1 to SR6 and PO1 to PO3, over the entries of the seed in the place of the lines of a file. Reason: note 151.1 of 021 and 112, N1 make the daemon send what the store returns, so the stub answers as the daemon of 303 will, for every log that a wrapper writes. A scratch prototype holds it: the model of section 6 without its window and `FileStore::read_log` over the file with the same entries gave the same result for 681 120 requests (`notes.md`). What the store has and a list of entries has not is in section 7. Assumption A5.
- **D6. The cut read is a window of entries with a small slack.** For a request with `after` the stub examines at most `limit() + 1 + RUN_LOG_SLACK` entries, and ends the answer there when the budget refused none and entries are left. The constant is public and its value is 2, where the store reads 64 MiB, so that a seed of five lines leads to a cut answer. A test names the constant and never its value. It counts entries and not bytes, because a bound in bytes that a test can reach would also cut reads without a search, which hides the difference that a client has to be tested against: a read without a search is never cut in the stub, and a search is cut when it passes over more lines than the slack. A read without `after` is never cut (013, B15: “Only an answer with `after` ends at that bound”). Reasons: note 151.5 of 021; 151, D7, which did the same for `run_list`; the hand-over of 151. Assumption A6. It rests on assumption A1 of 112, the bound of one read of the store, which the person closed on 2026-12-30 to stand as designed and built: the cut read waits for nothing.
- **D7. A test lets a log grow with `Stub::set_run`.** It puts the same run in place with an attempt whose log is a later version: more entries at its end, or a head, the note and a tail. At the end it puts the run in place with an attempt that has ended. The stub compares the new log with nothing (151, RV4): that a log only grows, and that a drop only makes the dropped run longer (015, F7 and F6.3), is a rule that the test keeps. Nothing waits for real time: `run_log` is complete at its first poll (013, B20: “`run_log` never waits for output”), and time plays no part in an answer. 151, D8; CLAUDE.md, “Tests and time”. Assumption A7.
- **D8. Callers pass `pero_access::admit`, as in 154 and 151.** `run_log` needs the level `reader` (013, 5.2), so a caller with any level in the space passes and `forbidden` cannot occur. 151, D9; CLAUDE.md, “Identity and permission checks go through the authentication and authorization interfaces”.
- **D9. No code of this task reads the clock, needs a random number or writes to the daemon’s log.** Every time of a log is a value that the test gives. The stub has no call of the `log` facade at all, so the search text, which may be a value that must not be logged (112, N4), is logged nowhere; that says nothing about the daemon, whose rule is 303’s. 151, D10; CLAUDE.md, “Clock”.
- **D10. The stub writes five new messages, and no contract fixes them.** They follow 013, 5.3 (lower case, no full stop, the offending value), borrow the wording of `pero_state::ReadLogError` where it has one, and are held by a unit test only. The message for a missing log says that the attempt “has ended and has no log”, which is true of a log that was removed and of one that never was written (013, design review 2, finding 22). No message holds the search text. Assumption A8.
- **D11. A typed request that `validate` would refuse is read as the store reads it.** The server calls `validate` before the stub is asked (151, RG2), so through `Commands` an `after` without `attempt` and an empty `search` are `bad_request`. A test that calls `Handle::handle` with such a request gets what 112, AT4 and SR1 give: the position is one of the log of the latest attempt, and an empty search is no search. The stub calls `validate` nowhere (013, B8). Assumption A9.
- **D12. Only what a contract fixes is frozen; the model is shown.** As in 151, D12 and 156, D2: every statement of section 6 carries a tag, an acceptance case checks frozen statements only, and unit cases hold what is shown. Little is shown here, because 013 and 015 fix the answer of `run_log` whole for a log that the seed states.
- **D13. The stub stays a test double.** Its cost is not on the path of the lightness budget: no file of the crate `pero` names the module (154, M2), so the binary holds none of it. A log is held as a list of entries in the memory of a test, and one answer may look at every entry of a log; the window of D6 shapes the answer and bounds nothing. 154, M1 to M3 hold for the code of this task: it calls nothing but the contracts and `pero_access::admit`. CLAUDE.md, “Lightness budget”.
- **D14. The acceptance tests are a new target, `api_stub_log`.** `main.rs` of each of the three frozen targets of the stub lists its modules, so a file added there would change a frozen line. The new folder has its own `main.rs`, helpers and values and takes no file of another target. Most cases call the stub in the test process; two serve it on a socket. 154, D11; 151, D14. Assumption A10.
- **D15. A refused log is `SeedError::RunLog`, with its cause behind a `Box`.** The cause is a new error type, `SeedLogError`, which names the step, the attempt and the entry. With the `Box` the variant has 80 bytes and `SeedError` keeps its 112; with the cause as a member the type would have 136 bytes, above the 128 at which `clippy::result_large_err` reports every function that returns it, a frozen line of 154 among them (151, D19 and RU5). Measured by a run (`notes.md`). CLAUDE.md, “Errors” (typed, the failing value in the fields, the cause as `#[source]`). Assumption A11.
- **D16. The unit tests that name the served commands are rewritten for one command more, and the search of the source gets the new file.** Section 8; 151, RU1 to RU3. Assumption A12.
- **D17. The task is not split, and no contracts task is needed.** The estimate is 450 lines of product code, 600 of unit tests and 4 500 to 5 000 of acceptance tests, counted with the double for tests that code review 1 of 156 asks for: 42 acceptance cases, a table of entries and logs, and helpers that hold LT2 and bound every walk, where 151 needed 5 007 lines for 39 cases. That is the size of 151 as it was merged (about 740 lines of the stub, 800 of unit tests and 5 007 of acceptance tests), which went through its reviews as one pull request. Every type that the command needs is in the contracts as merged. CLAUDE.md, “A task fits one pull request that a reviewer can read in one session”.
- **D18. No frozen line of 154, 156, 151 or 160 changes.** Section 10 says how that was checked.

## 4. The cells of the row

013, section 7 gives every run command the cells “Effect and answer”, `not_found`, `invalid` and `conflict`. The statements of section 6 that give each of the four cells of this task:

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `run_log` | LR4, LR6, LP1, LT1, LT2, LF1 to LF5, LQ1 to LQ3, LE1 | LR1, LR2, LR3, LR5 | LP2 with LF1, and LR6 | none: LX1 |

The cell that says “none” is a statement too. The sixteen cells of the four other run commands are owed by 159, and the four of `daemon_reload` by 155.

## 5. Interface

Everything below is in the module `pero_api::stub`, beside what 154, 156 and 151 put there. The types named without a path are `pero_contracts::step_log::{LogEntry, LogEncodeError, LogStream}`; `pero_contracts::state::StepKey`; and `pero_contracts::{RunId, SpaceName, Timestamp, WorkflowName}`.

### 5.1 The constant

```rust
/// How many lines one answer of `run_log` with `after` may pass over before the stub cuts
/// the answer: one answer examines at most `limit() + 1 + RUN_LOG_SLACK` entries, where
/// `limit()` is that of `LogBudget::of(&request)`.
pub const RUN_LOG_SLACK: u32 = 2;
```

A test names the constant and never the number 2 (FS2).

### 5.2 The log of an attempt

```rust
impl AttemptSeed {
    /// Adds a line to the log of the attempt: an entry that starts a line of output.
    #[must_use] pub fn line(self, at: Timestamp, stream: LogStream, text: impl Into<String>) -> AttemptSeed;
    /// Adds a part of a line to the log: an entry that continues the latest entry of the
    /// same stream before it.
    #[must_use] pub fn continued(self, at: Timestamp, stream: LogStream, text: impl Into<String>) -> AttemptSeed;
    /// Adds the note about a dropped middle to the log: `bytes` in `lines` entries were
    /// dropped at this place.
    #[must_use] pub fn gap(self, at: Timestamp, bytes: u64, lines: u64) -> AttemptSeed;
    /// Says that nothing is where the log of the attempt would be: it was never written, or
    /// it was removed.
    #[must_use] pub fn without_log(self) -> AttemptSeed;
    /// The entries of the log, in their order; `None` when nothing is where the log would be.
    pub fn log(&self) -> Option<&[LogEntry]>;
}
```

`AttemptSeed::new` and the six functions of 151, 5.2 stay as they are, and so do `StepSeed`, `RunSeed`, `Seed` and their bounds: `AttemptSeed`, `StepSeed` and `RunSeed` are each `Clone + Debug + PartialEq + Eq + Send + Sync + 'static`. None of the five functions fails, and none compares what it is given with anything.

How a test uses them:

```rust
let first = AttemptSeed::new(1, started)
    .line(ts("2026-12-10T03:00:02.500Z"), LogStream::Out, "fetching page 1");
let run = RunSeed::new(&address, 7, YAML, RunStatus::Running, interval)
    .step(StepSeed::new(fetch.clone(), StepStatus::Running).attempt(first.clone()));
let stub = Stub::new(seed.run(run.clone()), clock)?;
// The command writes on, and later it ends:
let longer = first.line(ts("2026-12-10T03:00:03.004Z"), LogStream::Out, "done");
stub.set_run(run.clone().step(StepSeed::new(fetch.clone(), StepStatus::Running).attempt(longer.clone())))?;
stub.set_run(run.step(StepSeed::new(fetch, StepStatus::Success).attempt(longer.ended_at(ended).exit_code(0))))?;
```

### 5.3 The check of a seed

`SeedError` gets one variant; its nine others, its derives and its bounds stay, and so does its size of 112 bytes (LU5).

```rust
/// The log of an attempt of a run cannot be the log of a step.
#[error("the log seeded for the run {run_id} of the workflow {workflow} of the space {space} is refused")]
RunLog {
    space: SpaceName,
    workflow: WorkflowName,
    run_id: RunId,
    /// Which log, and why. Behind a `Box`, so that `SeedError` keeps its size (LU5).
    #[source]
    source: Box<SeedLogError>,
},
```

```rust
/// Why the log that a seed states for an attempt is refused. It names the place and holds
/// numbers only, never the text of an entry.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SeedLogError {
    /// An entry is one that `LogEntry::encode` refuses.
    #[error("the entry {index} of the log of the attempt {attempt} of the step {step} cannot be written to a log")]
    Entry {
        step: StepKey,
        /// The number of the attempt.
        attempt: u32,
        /// The place of the entry in the log, counted from 0.
        index: usize,
        #[source]
        source: LogEncodeError,
    },

    /// The log has a note already.
    #[error("the entry {index} of the log of the attempt {attempt} of the step {step} is a second note")]
    SecondNote { step: StepKey, attempt: u32, index: usize },

    /// The end of the log is not below the largest position.
    #[error("the log of the attempt {attempt} of the step {step} ends beyond the largest position")]
    End { step: StepKey, attempt: u32 },
}
```

`SeedLogError` is `Clone + Debug + PartialEq + Eq + Send + Sync + 'static` and has 64 bytes; `RunLog` has 80. What a reader of the error gets is what 151, 5.4 says of `RunCopy`: `std::error::Error::source()` of a `RunLog` is present and is the `SeedLogError`, whose own `source()` is present for `Entry` and absent for the two others; the member gives the value through a dereference (`&**source`); and a pattern that binds the member or skips it is written the same with the `Box` and without it. A test compares the cause as `*source == SeedLogError::Entry { .. }`.

### 5.4 The stub

`Stub::new`, `Stub::snapshot`, `Stub::set_run` and the bounds of `Stub` stay as 154, 5.4 and 151, 5.4 have them. `Stub` now serves fourteen commands (LG1), through `Handle<RunLogRequest>`, whose answer is `Result<RunLogResponse, ApiError>`. The doc comment of the module names the commands that are served, `run_log` among them.

### 5.5 What an answer is

The answer is `RunLogResponse { attempt, entries, next, more, ended }` of 013, 5.9, written as 013, L6 says. An answer with the status 200 has the form

```json
{"attempt":1,"entries":[{"position":"45","entry":{"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":86,"lines":2}},{"position":"131","entry":{"kind":"line","at":"2026-12-10T03:00:04.000Z","stream":"out","continued":false,"text":"fetching page 2"}}],"next":"176","more":true,"ended":false}
```

and the answer for a log without an entry is exactly `{"attempt":1,"entries":[],"next":"0","more":false,"ended":false}`.

### 5.6 Messages

The stub writes five new messages. `<…>` is the value, written with its `Display`: a `StepKey` as `fetch` or `on_failure.0`, a position as its digits.

| Answer | Message | Tag |
| --- | --- | --- |
| `not_found`, a run | The message of 151, 5.5: `the workflow <workflow> of the space <space> has no run <run_id>` | *shown* |
| `not_found`, a step without a state | `the step <step> of the run <run_id> has no state` | *shown* |
| `not_found`, an attempt that the request names | `the step <step> of the run <run_id> has no attempt <n>` | *shown* |
| `not_found`, a request without `attempt` for a step without attempts | `the step <step> of the run <run_id> has no attempt` | *shown* |
| `not_found`, a missing log | `the attempt <n> of the step <step> of the run <run_id> has ended and has no log` | *shown* |
| `invalid`, a position | `<after> is not a position of the log of the attempt <n> of the step <step> of the run <run_id>` | *shown* |

Every other error of the command is `ApiError::from` of what `pero_access::admit` returned, with the texts of 140 that 154, 5.5 lists. No message holds the search text or the text of an entry (LG5).

### 5.7 The errors of the command

Every error that `run_log` can answer, in the order in which the conditions are looked at. The command answers with the first that holds.

| Code | Status | Condition | Statement |
| --- | --- | --- | --- |
| `too_large` | 413 | The body has more than `MAX_REQUEST_BYTES` bytes. The server answers before the stub is asked (013, 5.4) | LG2 |
| `bad_request` | 400 | The body is not a request of the command: no JSON object, a member that is missing, unknown or of another type, a name, a run id or a step key that is none, a `limit` or a `max_bytes` of 0, an `after` that is no text of digits, an `after` without `attempt`, an empty `search`. The server answers before the stub is asked (013, 5.4 and Q7) | LG2 |
| `unauthenticated` | 401 | The seed has no user with the user id of the caller | LC1 |
| `not_found` | 404 | The seed has no such space, or the caller has no level in it; the same message for both | LC2 |
| `not_found` | 404 | The state has no run at the address of the request | LR1 |
| `not_found` | 404 | The run has no state for the step of the request | LR2 |
| `not_found` | 404 | The step has no attempt that the request asks for | LR3 |
| `not_found` | 404 | The attempt has ended and nothing is where its log would be | LR5 |
| `invalid` | 422 | `after` is no position of the log | LP2, LF1, LR6 |

After these rows the answer is 200. The stub answers `run_log` with the codes of this table and no other: never `forbidden`, `conflict`, `internal` or `unavailable`.

### 5.8 What a later task may change, and what it keeps

- It may add functions to the builders, to `Seed` and to `Stub`, and variants to `SeedError` and to `SeedLogError`, as long as `SeedError` stays below 128 bytes (LU5). A seed that calls none of them behaves as today, and two values that today’s functions made compare as today.
- It may change every statement tagged *shown* and its unit cases through its own specification: the messages of 5.6, what a typed request that `validate` refuses gives (LW1), and that `Stub::new` accepts a log of the list that ends LS5.
- It keeps every statement tagged *frozen*, and with it the signatures of 5.2 and 5.3.
- For a seed that calls only the functions of 154, of 156, of 151 and of this task, it keeps the one point that the frozen cases rest on and that no contract fixes; its statement is tagged *default*: `Stub::new` and `set_run` refuse no log for anything but step 8 of LS4, except a log of the list that ends LS5.
- `RUN_LOG_SLACK` stays a constant that a test can name. Its value may change, and no frozen case breaks, because the cases build their logs from the constant or keep clear of the window (FS2).
- 154, 5.6, 156, 5.6 and 151, 5.7 hold as they stand for everything of those tasks.

## 6. Behaviour

### Frozen and shown

- FS1. Every sentence of a statement of this section stands under the tag that follows it. `[frozen: R]` restates the rule `R` of a contract or of an earlier task of the stub, or is the interface of this task; an acceptance case checks it. `[shown]` is the stub’s own model of something that another task decides; only unit cases check it. `[default: 5.8]` is a choice of the stub that no contract fixes and that 5.8 promises to keep for a seed of today’s functions; acceptance cases rest on it.
- FS2. No acceptance case depends on a *shown* statement. None compares a message of 5.6 with a literal. None writes the value of `RUN_LOG_SLACK`: a log that is meant to lead to a cut answer is built from the constant, and a case that sends `after` together with `search` for any other log sends a `limit` that is at least the number of entries of that log, or no `limit` for a log of at most 200 entries, so that the window of LF2 is larger than the log whatever the constant is. None gives a stub a log of the list that ends LS5. None calls `set_run` between two answers of a walk with a log that is not a later version of the log before it, as 015, F7 and F6.3 describe one. And none compares two answers of the stub with each other, except where a rule says that they are equal: the answers of a stub and of the stub made from its snapshot (154, V4), and the answer of a read-only command before and after something that changes nothing it reads (LG3, LG6).
- FS3. Where an acceptance case meets a message of 5.6, it checks the form and one value: the message is not empty, does not start with an upper-case letter, does not end with a full stop, holds no line break, and holds the text of the value that the case names: the run id of the request, the text of its step key, or the digits of its `after` (013, 5.3). A case names a value only when its text stands nowhere else in the message that 5.6 gives for the request, so that the check fails for a message without it: a position that a case sends to be named has digits that are neither in the run id of the request nor its attempt number. It never holds the search text of the request (LG5).
- FS4. Where an acceptance case checks what an answer holds, it compares the whole body, read as JSON, with a value that is written in `test-cases.md`: the entries as JSON texts, each with its position as a number of that file, and `attempt`, `next`, `more` and `ended`. A position is never taken from another answer of the stub, and never computed by the test from the stub’s own reader. Where a log is one entry many times, or is built from `RUN_LOG_SLACK`, `test-cases.md` gives the positions as a formula. One case holds the positions against `LogMap` (LP1).

### The log of a seed

- LS1. `AttemptSeed::new(number, started_at)` has a log with no entry: `log()` is `Some` of an empty slice. `line(at, stream, text)` adds `LogEntry::Line(LogLine { at, stream, continued: false, text })` after the entries that the log has; `continued(at, stream, text)` adds the same with `continued: true`; `gap(at, bytes, lines)` adds `LogEntry::Gap(LogGap { at, bytes, lines })`. The entries stand in the order of the calls and are neither sorted nor joined, and `log()` returns them. None of the five functions of this task changes the `Attempt`, and none of the functions of 151 changes the log. `[frozen: the interface of this task]`
- LS2. `without_log()` leaves the attempt with nothing where its log would be: `log()` is `None`, whatever entries it had. A later call of `line`, `continued` or `gap` starts a new log that holds that one entry. `without_log()` of an attempt that has no log changes nothing. `[frozen: the interface of this task]`
- LS3. Equality takes the log in. Two `AttemptSeed`s are equal exactly when they give the same `Attempt` (151, RS6) and their `log()` is equal: a log with no entry and a missing log differ. Two `StepSeed`s are equal exactly when they give the same `StepState` for one run and their attempts, one after the other, are equal. Two `RunSeed`s are equal exactly when they are equal by 151, RS6 and their steps are equal in that sense, and two seeds exactly when they are equal by 151, RS7 with runs compared so. `StepSeed::attempt` keeps the log of the attempt that it is given. `state()`, `context()`, `yaml()` and `step_states()` of a `RunSeed` do not depend on a log: a `StepState` holds none. For values that call no function of this task everything is as 151, RS6 and RS7 say. `[frozen: the interface of this task; 151, 5.7]`
- LS4. `Stub::new` makes the seven steps of 151, RS9 and then one more, and returns the first failure:
  8. For every run, in the rising order of its space, then its workflow, then its run id; for every step of it that has a state, in the order of `StepKey`; for every attempt of the step, in the order in which the attempts stand; when the attempt has a log:
     1. for every entry in order, with `index` counted from 0, these two, one after the other: `LogEntry::encode` accepts the entry, otherwise `SeedLogError::Entry { step, attempt, index, source }` with the error of `encode`; and the entry is not a note that follows an earlier note of the same log, otherwise `SeedLogError::SecondNote { step, attempt, index }`;
     2. then the end of the log (LP1), computed without a bound, is at most 18 446 744 073 709 551 614, which is `u64::MAX − 1`; otherwise `SeedLogError::End { step, attempt }`.

     `attempt` is the number of the attempt. The failure is returned as `SeedError::RunLog { space, workflow, run_id, source }` with the three names of the address and the `SeedLogError` in a `Box`. An attempt with a missing log has nothing to check.

  A failure of one of the steps 1 to 7 is returned before a failure of step 8, also when the run of the log comes first in the order. `[frozen: the interface of this task; 154, 5.6; 151, RS9]`
- LS5. `Stub::new` makes no other check of a log. So it accepts, among others: a log for an attempt in any state, of a step or of a command of a hook or of a notification, in a run of any status; a missing log for an attempt that has ended or has not; a log with no entry for an attempt that has ended; a log whose first entry is the note, and one whose last entry is the note; an entry with `continued` right after the note; a text of 16 384 bytes, an empty text, and a text with control characters, with characters of several bytes, or one that looks like the prefix of a line or like a note; entries with any times, because the times of a log are not sorted (015, L16) and the stub compares none: a line whose time is earlier than the time of the line before it, and an entry whose time is earlier than the start of its attempt; a note with any `bytes` and `lines` from 1 on that keep the end below the bound of LS4; and any number of entries. The promise is wider than what a wrapper writes: a note with more bytes than its lines can hold, as in the log `EDGE` of the test cases, and a short first part of a line before an entry with `continued`, as in `HELD2`, are logs that no wrapper writes today, and they stay accepted. `[default: 5.8]` One list is the exception to that promise: the logs that a later task may refuse. It has two kinds, and no writer that keeps 015 produces either: an entry with `continued` that no entry of its stream precedes, in a log without a note; and a note whose `bytes` is less than 30 times its `lines`. The stub accepts both today. `[shown]` A test of a client seeds logs as a wrapper would write them, and section 12 says so.
- LS6. `set_run(run)` makes the steps 6, 7 and 8 for that one run, in this order (151, RV2). When they pass, `run_log` answers from the logs of the new run. When step 8 fails, the call returns the `SeedError::RunLog` and has changed nothing (151, RV3). `set_run` compares a log with nothing that the state holds: a log may be replaced by a shorter one, by another one or by a missing one (151, RV4). `[frozen: the interface of this task; 151, RV2 to RV4]`
- LS7. The snapshot holds the logs. Right after `Stub::new(seed, clock)` has returned `Ok(stub)`, `stub.snapshot() == seed`, in the sense of LS3; after `set_run(run)` has returned `Ok`, `snapshot()` equals the snapshot before the call with `.run(run)` applied to it; and `Stub::new(stub.snapshot(), clock)` is `Ok` and answers every request of `run_log` as `stub` does at that moment. `[frozen: 154, V3 and V4; 151, RV1 and RV2]`

### Positions

In the statements from here on, the log that a request is about is the log of the attempt that LR3 chooses: its entries `x(0)` to `x(n − 1)`, with `n` equal to 0 for a log with no entry.

- LP1. Every entry has a *position*, and the log has an *end*, by 015, F2. `p(0)` is 0. When `x(i)` is a line, `p(i + 1)` is `p(i) + log_entry_bytes(x(i))`, which is `p(i)` plus 30 plus the number of bytes of its text. When `x(i)` is the note, `p(i + 1)` is `p(i)` plus the `bytes` of the note: the note takes no room of its own. The end `E` is `p(n)`, and 0 for a log with no entry. These are the positions of the file that `LogHeader::encode` and `LogEntry::encode` write for the entries, with the header naming `p(g)` for a note `x(g)`: `LogMap` over that file gives each of them. Every entry of an answer carries its position, as a `LogItem`. `[frozen: 015, F2; 013, B18]`
- LP2. A position `a` is *a position of the log* exactly when it is the position of an entry, `p(i)` for some `i`; or it lies inside the dropped middle, `p(g) < a < p(g) + bytes` for the note `x(g)`; or it is the end `E`. The *start* of `a` is then: for `p(i)`, the entry `x(i)`; for a position inside the dropped middle, the note `x(g)`; for `E`, nothing. A position inside an entry and one beyond the end are no positions of the log, the largest number `18446744073709551615` among them. `[frozen: 013, B16; 015, F3]`

### Every command

- LG1. The stub serves fourteen commands: the thirteen of 154, 156 and 151, and `run_log`. `[frozen: 013, section 7, the row of `run_log`]` 154, N1 and N2 hold for the other five: `run_start`, `run_rerun`, `run_resume`, `run_cancel` and `daemon_reload`. `[shown, as in 154]`
- LG2. The checks come in the order of 013, B5 and 154, G2, and then in the order of 5.7. `pero_api::server::answer` reads the request before the stub is asked, so a body that is not a request of the command is `bad_request` whoever calls, also what `validate` refuses: an `after` without `attempt` and an empty `search`. A `search` of one space is a request like any other (013, Q7). Then the caller (LC1), then the space (LC2), then the run, the step, the attempt, the log and the position, in this order: an `after` that is no position is not looked at before the attempt and its log are found. The stub relies on `validate` (013, B8) and calls it nowhere. `[frozen: 013, B1 to B5, B8, B12, B13 and Q7; 154, G2; 112, FI3]`
- LG3. `run_log` is read-only: `snapshot()` after a call equals `snapshot()` before it, whether the answer is a success or an error. `[frozen: 013, B6]`
- LG4. `run_log` never waits: the future that `handle` returns is complete at its first poll, also for an attempt that has not ended and for a position at the end of its log. It reads the state as one step, so one answer is from one log, and no lock is held across an `await`. `[frozen: 013, B19 and B20; 154, G5 and G6; 150, section 12]`
- LG5. No message of an error of `run_log` holds the search text of the request or the text of an entry. `[frozen: 013, 5.3; CLAUDE.md, “Errors”]` The command never reads the clock and never writes to the `log` facade. `[shown]`
- LG6. A log changes nothing that another command answers: `run_show` and `run_list` answer for a run with logs as for the same run without them, and the eleven commands of 154 and of 156 as 151, RG6 says. `[frozen: 013, section 7, the rows of `run_list` and `run_show`; 151, RG6]`
- LG7. 154, M1 to M3 hold for the code of this task as they stand: it starts no task, no thread and no process, reads and writes no file, reads no environment variable and opens no connection. It calls no function outside `pero-contracts` and `pero_access::admit`. `[frozen: 154, M1 to M3; by the checks C and R of the test cases]`

### Callers

- LC1. The identity of a caller is the user that the seed has for its user id; a user id that the seed does not have is answered `unauthenticated` with the message of 140. `[frozen: 013, B1; 154, X1]`
- LC2. When the seed has no space of the name in the request, or the caller has no level in it, the answer is `not_found` with the message of 140, the same in both cases, whatever the rest of the request names. A caller with any level in the space passes, because the command needs `reader`: no caller is answered `forbidden`. `[frozen: 013, B2, B3 and B5; 154, X3]`
- LC3. The stub decides neither of the two itself: it calls `pero_access::admit` (154, X5). The command records the caller nowhere. `[frozen: 154, X5; 013, B6]`

### The run, the step and the attempt

- LR1. For an address at which the state has no run, the answer is `not_found`: an address that the seed does not have, among them the run id of a run of another workflow or of another space; and an unusable address (151, RH3). `[frozen: 013, section 7, the row of `run_log`, and B4]` The message is the one of 151, 5.5. `[shown]`
- LR2. When the run has no state for the step that the request names, the answer is `not_found`: a step of the copy that has not started, a command of a hook that has not run, and a key that the copy does not have. `[frozen: 013, B12; 112, AT1 and N3]`
- LR3. With `attempt` equal to `n` in the request, the attempt is the last one of the attempts of the step whose number is `n`. Without `attempt` it is the last one of the attempts of the step. When there is no such attempt, the answer is `not_found`: for the number 0, for a number that the step does not have, and for a step without attempts, whatever its status is. A step with the status `reused` has no attempt in this run, and the stub does not follow `reused_from`. `[frozen: 013, B12; 112, AT2 and N7]`
- LR4. In an answer with the status 200, `attempt` is the number of that attempt, also when the request named none, and `ended` is true exactly when that attempt has an `ended_at`. Nothing else of the run plays a part in an answer: not the status of the step or of the run, not the other attempts and their logs, not the requests of the run. `[frozen: 013, B12 and B13; 112, AT3]`
- LR5. When nothing is where the log of the attempt would be (LS2): while the attempt has not ended, the log is the empty log of LR6; after it has ended, the answer is `not_found`, before the position is looked at, so also with an `after` that is not 0 and with a `search`. `[frozen: 013, B13; 112, FI3]`
- LR6. A log with no entry, and the missing log of an attempt that has not ended, has one position, 0. With `after` absent or 0 the answer has no entry, `next` equal to 0 and `more` false; with any other `after` the answer is `invalid`. The search text and the limits change nothing of it. So the log with no entry of an attempt that has ended is answered 200, with `ended` true, and never `not_found`. `[frozen: 013, B13 and B16; 112, FI4 and FI7]`

### Without `after`: the end of the log

- LT1. Without `after`, the stub offers the entries to one `LogBudget::of(&request)` from the last one backwards, as LQ1 and LQ2 say which are offered, and stops at the first that `take` refuses or when no entry is left. The answer holds the entries that were taken, in the order of the log. `next` is the end `E` and `more` is false, in every case: an answer without `after` is never cut, whatever the number of entries and whatever `RUN_LOG_SLACK` is. `[frozen: 013, B14, B15 and B17]`
- LT2. Every answer keeps the limits of its request, with and without `after`: it holds at most `limit()` entries of `LogBudget::of(&request)`, which is the `limit` of the request, 200 without one and never more than 1000; and the bytes of its entries, counted with `log_entry_bytes`, are at most `max_bytes()`, which is the `max_bytes` of the request, 262 144 without one and never more than 1 048 576, unless the answer holds one entry, which is taken also when it is larger. The body of an answer has at most `6 × bytes + 128` bytes, with `bytes` the bytes of its entries. `[frozen: 013, L3 to L5 and L7; 150, section 12 and A11]`

### With `after`: from a position on

- LF1. With `after` equal to a position of the log, the stub reads from the start of that position on (LP2). With an `after` that is no position of the log, the answer is `invalid`. `[frozen: 013, B16]`
- LF2. How a forward answer ends. Let `W` be the window, `limit() + 1 + RUN_LOG_SLACK`. The stub goes through the entries from the start on, in order. Before each entry it looks whether an entry is left and, if one is, whether it has *examined* `W` entries. It examines an entry by offering it to one `LogBudget::of(&request)`, when LQ1 and LQ2 say that it is offered, or by passing it over. Then:
  1. *Refused.* `take` refused the entry. The answer holds the entries that were taken before it, `next` is the position of the refused entry, and `more` is true.
  2. *End.* No entry was left. The answer holds every entry that was taken, `next` is the end `E`, and `more` is false.
  3. *Cut.* `W` entries were examined, none was refused, and an entry is left. The answer holds every entry that was taken, which can be `limit()` entries, fewer or none; `next` is the position of the first entry that was not examined; and `more` is true.

  `[frozen: the interface of this task; 013, B15 and B17; 112, FW2 to FW5]`
- LF3. So a request without a `search` is never cut: every entry is offered, and the budget refuses at the latest the entry number `limit() + 1`, inside the window. An answer is cut only when more than `RUN_LOG_SLACK` of the entries examined for it are lines that the search passes over. In every answer `next` is not below `after`, and it is above `after` whenever `more` is true. `[frozen: 013, B15; the interface of this task, by LF2]`
- LF4. For an `after` inside the dropped middle the first entry of the answer is the note, at its own position, which is below `after`; the entry after it has the position of the note plus its `bytes`. The budget takes the note like any entry, and as the first entry always. The first entry of an answer may have `continued` set. `[frozen: 013, B18; 112, FW6 and PO2]`
- LF5. A client that sends back the `next` of each answer as `after`, with the `attempt` of the first answer, receives every line of the log once and in order, and the note for a dropped middle, as long as each `set_run` in between put a later version of the same log in place (FS2); `next` then never decreases, and no such request is answered `invalid`. It has the whole log when an answer has `ended` true and `more` false. A walk over a log that does not change ends after at most one answer more than the log has entries. `[frozen: 013, B19 and B20; 015, F8.2 and F8.3]` The stub does not look whether a log is a later version of the one before it (LS6).

### With `search`

- LQ1. With `search`, a line is offered to the budget only when the bytes of its `text` hold the bytes of the search text as one run. The case of letters counts, nothing is a pattern, and no form of a character is made equal to another. The time, the stream and the mark of a continued entry are not searched, and no entries are joined: a text that lies across two entries of one long line is not found. A line that does not hold the text is passed over and counts against no limit of the request. Without `after` the search goes from the end backwards (LT1), and with `after` forwards (LF2). `[frozen: 013, B17; 112, SR2 to SR5]`
- LQ2. The note is offered whenever the read comes to it, with a search too. An answer of a search can hold the note alone. `[frozen: 013, B17; 112, SR6]`
- LQ3. A search text of one space is a search like any other: it finds the lines whose text holds a space. `[frozen: 013, Q7 and B17]`

### What an entry holds

- LE1. An entry of an answer is the entry that the seed states: `at`, `stream`, `continued` and the text byte for byte. Nothing of a text is trimmed or changed: spaces at both ends, a carriage return at the end, an escape sequence, a control character and a text that looks like the prefix of a line or like a note stay as they are, and a text may be empty. The note is returned with its `at`, `bytes` and `lines`. The entries of one answer are in the order of the log, and no entry between the first and the last entry of an answer is left out, except, with a search, a line that does not hold the text. `[frozen: 013, B18; 015, R5; 112, PO2 and PO3]`

### The codes

- LX1. `run_log` is never answered `conflict`: it answers alike for a run in each of the six statuses, with and without requests, for a workflow that is paused, for a workflow that the seed has no record for, and in both management modes. `[frozen: 013, section 7, the row of `run_log`; 016, B32 and B33]` It is answered with no code but those of 5.7. `[frozen: the interface of this task]`

### A typed request

- LW1. Through `Handle::handle`, a request with `after` and without `attempt` is answered for the latest attempt, with the position taken as one of its log, and a request whose `search` is the empty text is answered as one without `search`. `[shown]`

## 7. What the stub keeps of each rule, and what it cannot

| Rule | In the stub |
| --- | --- |
| 013, B1 to B3 and B5 | Kept, by `admit` (LC1 to LC3, LG2). `forbidden` cannot occur: the command needs `reader` |
| 013, B4 | Kept (LR1, LR2, LR3, LR5) |
| 013, B6 | Kept (LG3) |
| 013, B7 | Not kept: the stub never answers `internal`. A log that does not read, a file that cannot be opened and a storage that fails do not exist in memory, and the check of a seed refuses the one log that the store reads and cannot answer for (112, A8) (Text of 159: from the merge of 159 the stub answers `internal` in one case, ID3 of 159: a command that creates a run finds `RUN_ID_TRIES` addresses taken. It still answers none for a log.) |
| 013, B8 | Relied on (LG2) |
| 013, B12 | Kept (LR2 to LR4) |
| 013, B13 | Kept for the first three sentences (LR4, LR5, LR6). “A log file that has no header yet” is the log with no entry. “Any other log file whose header `LogHeader::decode` refuses … `internal`” cannot occur: a seed states entries, not bytes |
| 013, B14 | Kept (LT1) |
| 013, B15 | Kept (LF1 to LF3). The bound of the backend is the window of LF2. Of the two things that the rule says of an answer at the bound, the stub shows both: an answer with no entry, and `more` true although nothing follows that the request would take |
| 013, B16 | Kept (LP2, LF1, LR6) |
| 013, B17 | Kept (LQ1 to LQ3, LT1, LF2) |
| 013, B18 | Kept (LP1, LF4, LE1) |
| 013, B19 | Kept for one answer (LG4) and for a follower (LF5), as far as the test keeps 015, F7 between two versions. “What a line of the file that `LogEntry::decode` refuses gives” has no place: no entry of a seed is such a line (LS4) |
| 013, B20 | Kept (LG4, LF5) |
| 013, L3 to L5 and L7 | Kept (LT2), by the one `LogBudget` of each answer |
| 015, F2 and F3 | Kept (LP1, LP2) |
| 015, F4, a fragment at the end of a file | Not modelled. A line that goes on behind the end of an answer is a whole entry whose line goes on in a later entry with `continued`: the first entry of the log `LONG` of the test cases, which is what the wrapper of 121 writes, and the logs `HELD1` and `HELD2`, a short first part that 015 allows and that this wrapper does not write (section 12) |
| 015, F6.1, F6.4 and F6.6 | Held by the check of a seed (LS4) |
| 015, F6.2, F6.3, F6.7, F6.8, F7 and F8 | Not checked: a test states logs that keep them (LS5, LS6, FS2) |
| 112, AT1 to AT4, FI3, FI4, TL3, TL4, FW1 to FW6, SR1 to SR6, PO1 to PO3 | Repeated in memory (D5) |
| 112, FI1, FI2, FI5 and FI6, the damaged lines, `LOG_SCAN_LIMIT`, `cut` without `after` | Not modelled: they are about a file. The cut with `after` is the window of LF2 |
| 112, N2, N3 and N6 | Kept: an answer within its `LogBudget` (LT2), the codes of 5.7, and no wait (LG4) |
| 112, N4 | The stub logs nothing (D9, LG5) |
| 112, N7 | Kept (LR3) |
| 021, note 151.5 | Kept for `run_log` (LF2; D6) |
| 021, notes 151.2 and 151.3 | Not carried out: they are checks of the daemon on what the store returns (303). The check of a seed makes the first one needless here (D4), and a tail of the stub is never cut (LT1) |
| 121, D4 and V4; 123, CD11 and CV8 | Not modelled: the stub writes no log and compares no time, no length of a part and no size of a file. Section 12 says where the logs of the test cases differ from what the wrapper writes as merged |
| The concept, “Investigation commands”, step logs | Kept as far as 013 carries it: the tail, the search, and following by a new request with the position; the whole log is never returned in one answer beyond its limits (LT2) |

## 8. The unit tests of `pero-api`

- LU1. The unit cases that name the commands which are served and not served (151, RU1; cases 60 to 62 of 154) are rewritten for one command more: the two lists of `crates/pero-api/src/tests/stub.rs` lose and gain `run_log`, with a request that reads and that an administrator of the seed of those tests is answered 200 for. The run of that seed gets a step with one attempt for it. With 155 and 159 not merged the lists hold five and fourteen commands; the task that is merged later updates its branch first, and no number of `.await` has to change (151, RU3).
- LU2. The unit tests that this task adds stand in a new file, `crates/pero-api/src/tests/stub_log.rs`, with one `mod` line in `crates/pero-api/src/tests.rs`. They wait for nothing: they call `Handle::handle` or `Commands::dispatch`, poll the future once and use no socket (151, RU2). None calls `until`, `rest` or `exchange`, and no helper of `tests.rs` that waits is touched.
- LU3. The search of the source of 151, RU3 gets the source file that this task adds in its list of files, so that the list is again every `.rs` file of `crates/pero-api/src/stub/`. Nothing else of it changes: the code of this task holds no `.now()`, no `parse(`, no `check_bytes(`, no `validate(` and none of the words of its list; it has one `self.admit(caller, &request).await?` for its one command, which the comparison with the list of LU1 holds without a written number.
- LU4. The unit case of the messages of `SeedError` (151, RU4) is extended by `RunLog`: its message, and that `source()` is present and is a `SeedLogError`. A case of its own holds the three messages of `SeedLogError` and that `source()` is present for `Entry` alone.
- LU5. `std::mem::size_of::<SeedError>()` stays below 128 (151, RU5; its unit case 59 is not changed and holds it). The type keeps its 112 bytes with `RunLog`, which has 80.

## 9. Dependencies

None is added. `pero-api` has `pero-access`, `pero-contracts`, `pero-platform`, `pero-workflow`, `serde_json` and `thiserror` already, and the command needs only the first two: the contract types of the log and `admit`. The search of a text is `str::contains` of the standard library. `crates/pero-api/Cargo.toml`, the root `Cargo.toml` and `Cargo.lock` do not change. `pero-state` is not added: the stub repeats the read of 112 over a list in some hundred lines and reads no file (D5). The acceptance crate needs no change of its manifest.

Nothing of this reaches the binary: no file of the crate `pero` names the stub (154, M2; LG7).

## 10. Files this task may touch

The developer:

- `crates/pero-api/src/stub/mod.rs`: `RUN_LOG_SLACK`, the variant `RunLog`, step 8 of the check, the check of `set_run`, the list of `not_served!`, the `mod` and `pub use` lines, and the doc comment of the module.
- `crates/pero-api/src/stub/runs.rs`: the five functions of `AttemptSeed` and the fields behind them, and what `StepSeed` keeps of an attempt.
- New files under `crates/pero-api/src/stub/`, for example `log.rs` for `SeedLogError`, the positions and the command.
- `crates/pero-api/src/lib.rs`: the doc comment of the crate only, where it speaks of the stub.
- `crates/pero-api/src/tests/stub.rs`: LU1, LU3 and LU4, and nothing else.
- `crates/pero-api/src/tests/stub_log.rs` (new), and its `mod` line in `crates/pero-api/src/tests.rs`.
- `tasks/158-api-stub-run-log/notes.md`.

The acceptance test author:

- `tests/acceptance/tests/api_stub_log/` (new): one test target, `api_stub_log`, with a `main.rs` that lists its modules and with helpers and values of its own. No file of it is taken from another target by a `#[path]`. Cargo finds it by its folder, so no manifest changes.
- `tasks/158-api-stub-run-log/notes.md`.

Not touched: `crates/pero-api/Cargo.toml`, `crates/pero-api/src/server/`, `client.rs` and `cli.rs`; `crates/pero-api/src/stub/check.rs`, `change.rs` and `list.rs`; `crates/pero-api/src/tests/server.rs`, `socket.rs`, `limits.rs` and `stub_runs.rs`, and every helper of `tests.rs`; every file of every other crate; `Cargo.toml` and `Cargo.lock`; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; and the frozen tests of every other task.

What changes in merged specifications and frozen tests: no text of either. Three statements of 154 and 151 are read with this task from its merge on:

1. 154, N1 and N2 no longer hold for `run_log`, as 154, N3 and 5.6 arrange; 151, RG1 (“thirteen commands”, “the other six”) is read with LG1.
2. 151, RS6 and RS7 (when two builder values and two seeds are equal) are read with LS3: the log is compared too, as 151, 5.7 and the hand-over of its section 12 arrange (“RS6 then compares the log too”). No frozen test of 151 calls a function of this task, so none sees the difference.
3. 151, RS9 (“two more”) and RV2 (“the checks of RS9, steps 6 and 7”) are read with LS4 and LS6: one step follows them, as 151, 5.7 allows.

No frozen line of 154, 156, 151 or 160 must change. How that was checked, at main 462ada2; main at a3b1d79, with 123 and 230 merged, changes no file of `crates/pero-api` and adds no target that names the stub:

- `grep -rnE "run_log|RunLog|does not serve|[Uu]navailable|503|RUN_LOG_SLACK|SeedLogError|without_log|\.continued\(|\.gap\(" tests/acceptance/tests/api_stub tests/acceptance/tests/api_stub_apply tests/acceptance/tests/api_stub_runs` finds one line, a comment of `api_stub_runs/support.rs` that says which statuses `run_list` and `run_show` have: no frozen line calls `run_log`, expects the answer of 154, N1, or has a name that this task adds.
- Only `api_stub/value.rs` uses `COMMANDS`, to find the places of its own list of the eight commands of 154.
- `grep -rl "pero_api::stub\|stub::" tests/acceptance` names files of four folders: the three above and `tests/acceptance/tests/dashboard_ui/` of 160, with one file, `forward.rs`. Its case 30 builds a `Stub` from a seed with one user and no run, serves it, and asks for `daemon_status`, `workflow_list` and `run_list`. It never asks for `run_log`, names no variant of `SeedError` and calls no function of a builder. The search of the first point over that folder finds only lines about the status 503 and the code `unavailable` of `pero ui` itself, for a socket without a daemon and for a daemon that does not answer, and one list of statuses that a daemon of the test answers with; none is an answer of the stub.
- Every frozen test that expects a refused seed names the variant that it expects and has an arm for any other, so one more variant of `SeedError` breaks none: the two variants of 151 were added over the same tests of 154 and 156, and `grep -rn "SeedError::" tests/acceptance/tests/api_stub*` names the nine variants of today only.
- The size of `SeedError` stays 112 bytes with `RunLog` (D15, LU5), so `clippy::result_large_err` names no line of 154, of 156 or of 151.
- No frozen seed calls a function of this task, so 154, 5.6, 156, 5.6 and 151, 5.7 promise its answers; and `run_list` and `run_show` do not read a log (LG6).

## 11. Split

None. The estimate of D17 is the size of 151 as it was merged, which was reviewed as one pull request, and the parts of this task do not stand alone: the functions of the builder are only seen through the command, and the command needs the check.

## 12. Notes for other tasks

The main session passes these on.

- **The main session.**
  - No split and no contracts task. The acceptance tests are a new target, `tests/acceptance/tests/api_stub_log/`. No frozen line of 154, 156, 151 or 160 changes (section 10).
  - The files of section 10. 155 and 159 touch `stub/mod.rs` (the list of `not_served!`) and `tests/stub.rs` (the two lists of LU1) like this task: whichever is merged later updates its branch first. 157 shares no file with this task.
  - The cut read of the stub rests on assumption A1 of 112: one read of the store is bounded, so a read with `after` may be cut. The person closed it on 2026-12-30, to stand as designed and built. So the cut read waits for nothing, and the clients are built against cut answers, as note 151.5 of 021 asks. The frozen cases that expect a cut answer are cases 22 to 24 of `test-cases.md`.
  - The backlog of 151 that the board places with 158 or 159 (code review 1 of 151, its two P3). Finding 1, that no test holds the order of the two checks of `set_run`, is taken: case 5, point 7 of `test-cases.md` calls `set_run` with a run that has the faults of both. Finding 2, three builders that could change what they are given and pass every test, stays for 159: it is about `rerun`, `ended_at` of a run and the status of a step, which this task does not touch and the commands of 159 write, and its fix is in unit case 44 of 151, in `crates/pero-api/src/tests/stub_runs.rs`, a file that this task does not change.
- **303.** The stub is the read of 112 in memory (D5), so for a log that a wrapper writes the daemon should answer what the stub answers, apart from the cut: the stub cuts a search by a count of entries, and the store cuts no read of a log that the wrapper of 123 wrote, because its file has at most `MAX_LOG_CAP` bytes, which is `LOG_SCAN_LIMIT` (123, CV8). A daemon cuts a read only of a larger file, which this wrapper does not write. What the stub does not have is yours alone: the two checks of note 151.2 of 021, the cut tail of note 151.3, `internal` for the errors of a file (112, N3), the damaged lines, and the daemon’s log with the rule that the search text is not in it (112, N4). The messages of 5.6 are the stub’s own; yours come from `ReadLogError` and must not hold a path of the data root in an answer.
- **152, 153.** How to reach each answer of `run_log`:
  - Build a log with `line`, `continued` and `gap` of `AttemptSeed`, as a wrapper would write it: times that do not go back, a note whose `bytes` and `lines` are those of the entries that it stands for. `test-cases.md` has the logs `E2`, `E3` and `E4` of 015, which are three versions of one log, and `TXT`, `LONG`, `HELD1` and `HELD2`.
  - Following: `Stub::set_run` between two requests, with the same run and a later version of the log; then with the attempt ended. A client has the whole log when an answer has `ended` true and `more` false, and not before: an answer with no entry and `more` false for an attempt that still runs says only that nothing new is there now.
  - The note comes with a position below the `after` that was sent, and more than once with other numbers, so the position alone is no key of an entry (cases 12 and 26). A line can go on in an entry with `continued`, in the same answer or in a later one: what `pero logs` prints must not put a line feed between the two. With the wrapper of today a client meets this only for a line of more than 16 384 bytes, whose first part fills an entry (121, V4; the log `LONG`, case 20): the wrapper has no flush on a pause, so a prompt without a line feed appears only when its line ends, fills an entry or the command ends (121, D4 and its note for 152 and 161). `HELD1` and `HELD2` (case 28) are a short first part with the rest in a later version of the log: 015 allows it, no wrapper writes it today, and a flush on a pause would. A client that joins the parts of `LONG` rightly handles both.
  - The text of an entry may hold escape sequences and control characters (the log `TXT`); what a terminal shows is your decision (015, section 10).
  - A cut answer: build the log from `RUN_LOG_SLACK`, as the logs `SCAN`, `PART`, `FULL` and `DRY` of `test-cases.md` do, and never write the value. Three answers are worth a test each: one with no entry and `more` true, one with entries and `more` true whose `next` is not right after its last entry, and an answer with no entry and `more` false at the end of a search. A daemon sends no cut answer for a log that the wrapper of 123 wrote (123, CV8); 013, B15 allows one all the same, and the stub is where a client is tested against it.
  - `not_found` has four causes behind one code (5.7), and a client tells them apart only by the message, which is the stub’s own: do not compare it with a text. The stub never answers `internal` for a log; a daemon can.
  - What your acceptance cases may not rest on is FS2 of this specification.
- **161.** The log view needs this task. A step with the status `reused` has no attempt in this run and its log is `not_found` (LR3; 112, N7): what a page shows there, for example a link to the run that `reused_from` names, is yours. The notes of 015, section 10 on escape sequences and on the note hold for a page as for a terminal.
- **159, 155.** Nothing of this task implements or freezes a rule of yours. A run that `run_start` or `run_rerun` creates has no step state, so `run_log` of any step of it is `not_found` until a test puts states in place with `set_run`. Your part of the unit cases of LU1 is your own rows, and you write no number of `.await` into the search of the source. 159 also takes finding 2 of code review 1 of 151 (the note for the main session above): unit case 44 of 151 holds it once it reads the members that it stated from the JSON of the answer.
- **024.** If you add a member to `Attempt`, the stub builds an `Attempt` in one place (151, section 12): the log is held beside it and is not touched.
- **121, 123.** The stub states logs and writes none, and nothing here asks anything of you. Where the logs of `test-cases.md` differ from what the wrapper writes as merged:
  - `E2`, `E3` and `E4`, a log whose middle is dropped twice, are the examples of 015, section 7. They match 123 in the head that stays, in the one note with its sums at the end of the head, and in the position of the entry after it (123, CF5, CF7, CF11 and CF12). The times of the two notes are those of 015, 03:00:05.100 and 03:00:06.100; 123, CD11 gives a note the time of the entry that made the drop necessary, which would be 03:00:05.000 and 03:00:06.000. And `e5` continues `e4`, a first part of 15 bytes, which is the shape of the next point.
  - `HELD1` and `HELD2` are a first part of 14 bytes of a line with the rest in an entry with `continued`. 015 allows the log, and the wrapper does not write it: a line that has not ended is written when it ends, fills an entry or its stream ends (121, D4), so the first part of a cut line has 16 381 to 16 384 bytes (121, V4), as the first entry of `LONG`.
  - `EDGE` has a note with more bytes than one line can hold, to reach the largest position.

  No frozen case depends on any of this, because the stub compares no time, no length of a part and no sum of a note (LS5).
- **The contracts owner.** Nothing is asked. Case 18 of this task holds, through the stub, the place that 013, code review 1, finding 5 left to “151”: a log request with the search `" "` is a request, and it finds the lines that hold a space.

## 13. Assumptions

Recorded in `docs/open-questions.md`, section `158-api-stub-run-log`, with the same numbers. None is a question for the person. A6 rests on assumption A1 of 112, which the person closed on 2026-12-30 to stand as designed and built.

- A1. The log of an attempt is stated through `AttemptSeed`, entry by entry, with `line`, `continued` and `gap`, and moves with the attempt.
- A2. An attempt has a log with no entry unless a function says otherwise; `without_log` says that nothing is where the log would be.
- A3. Positions are those that 015 gives the file with the same entries; the stub writes no file and keeps no header.
- A4. The check of a seed gets one step for logs: what `LogEntry::encode` refuses, a second note, and an end that is not below the largest position. Nothing else of a log is compared, and LS5 names the two kinds of logs that a later task may refuse.
- A5. `run_log` of the stub is the read of 112 in memory, without what only a file has: a fragment, a damaged line, a header that does not read, and `internal`.
- A6. A read with `after` examines at most `limit() + 1 + RUN_LOG_SLACK` entries, with the slack 2, so only a search is ever cut; a read without `after` is never cut. It rests on assumption A1 of 112, which is closed.
- A7. A log grows through `Stub::set_run`, and the stub does not compare the new log with the one before it.
- A8. The five messages of `run_log` are the stub’s own.
- A9. A typed request that `validate` would refuse is read as the store reads it: `after` without `attempt` is about the latest attempt, and an empty search is no search.
- A10. The acceptance tests are a new target, `api_stub_log`.
- A11. A refused log is `SeedError::RunLog` with a boxed `SeedLogError`.
- A12. The unit tests that name the served commands are rewritten for `run_log`, and the search of the source gets the new file and no number.
