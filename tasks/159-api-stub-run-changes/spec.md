# 159-api-stub-run-changes: specification

Design iteration 1. Crate: `pero-api`. The task serves the last four commands of the stub engine: `run_start`, `run_rerun`, `run_resume` and `run_cancel`.

Written on main at 723da82, which holds 032 (`RunContext::source_root`). The task branch was created at dcafbb5, before that merge: it is updated with main before step 2a starts (section 12, the note for the main session). “154”, “151”, “156”, “158”, “155” are the tasks of the stub; “013”, “016”, “012”, “021”, “032” the contracts tasks; “200” is `tasks/200-engine-core/spec.md` on the branch `task/200-engine-core`, approved and not merged.

## 1. Scope

The line of the board: `run_start`, `run_rerun`, `run_resume` and `run_cancel` of the stub engine of `pero-api`: what the daemon records on accepting each, and nothing after (the stub runs no step); the run id from the clock and a seeded entropy; the interval of a manual run of a workflow without a schedule; the notes that 151 carried for a start and a request; and unit case 44 of 151, which code review 1 of 151, finding 2, left open.

In scope:

- The four commands of `pero_api::stub::Stub`, with every answer of their rows of 013, section 7.
- One function of `Seed`, for the entropy of the run ids, and one public constant.
- The unit tests of `pero-api` that name the commands which are served, the search of the source, and unit case 44 of 151 in `crates/pero-api/src/tests/stub_runs.rs`.
- A new acceptance target, `api_stub_run_changes`.

Out of scope, each with its owner:

- Anything that happens after a command was accepted: a step that starts, a status that changes, a hook, a notification, what a cancel stops and what a resume runs again. 200, 203 and 204 own it in the daemon; in the stub a test moves a run with `Stub::set_run` (151, D8).
- The real rules behind three points that the stub only models: the interval of a manual run (210; 020, A9), the limit on parallel runs (211; 013, section 11) and what a rerun takes from its base (203; 013, section 11).
- The commands of the daemon itself (304), the CLI (152) and MCP (153).
- A change of a contract type. None is needed (section 12).
- Run for a period, `run_after` and tokens (`docs/later.md`): nothing is built from them. A start request with `interval` or `run_id`, and a rerun request with `params`, do not read (013, Q9), which the server answers before the stub is asked.

## 2. What exists and what this task does with it

- `crates/pero-api/src/stub/mod.rs` answers the four commands through the macro `not_served!` with `unavailable` (154, N1 and N2). This task writes the four handlers and removes the macro and the function behind it: no command is left for them.
- `Seed`, `Stub`, `RunSeed`, `StepSeed`, `AttemptSeed`, `Stub::snapshot` and `Stub::set_run` stay as 154, 151 and 158 specify them. A run that a command creates is a `RunSeed` of the state, as a seeded run is (151, section 12).
- The stub keeps the parsed definition of every accepted workflow and, beside every run, the parsed definition of its copy (`State::definitions`, `State::copies`). A created run takes the first as its copy: no text is parsed by a command of this task.
- `State::vars` gives the variables of a space as 154, Q8 orders them. `pero_access::admit` gives the identity of the caller (140).
- 032 added `RunContext::source_root`, and `RunSeed::new` sets it to `None` (032, B1; its frozen case 29 holds that for a seed after every builder function).

## 3. Decisions

- **D1. A command records what the daemon records on accepting it, and nothing happens after.** `run_start` and `run_rerun` add one run to the state; `run_resume` and `run_cancel` add one request to a run. No later call and no time changes a run. Reasons: 151, D1 and D8 (runs do not execute in the stub; a test moves a run with `set_run`); the line of the board; CLAUDE.md, “Tests and time” (nothing waits for time).
- **D2. A created run has its two documents and its copy, and no step state.** `run_show` shows every step of the copy as `waiting` (013, V5.1), and `run_log` of a step of it is `not_found` until a test puts states in place (158, section 12). The daemon writes one `waiting` state for every step (200, R6); the two answers of `run_show` are the same. Reasons: the hand-over of 151, section 12, and of 158, section 12; 151, RH1 (a step without a state is shown as `waiting`). Assumption A1.
- **D3. A created run is `queued`.** 013 allows `queued` or `running` in the answer of a start; the daemon answers `queued` (200, R6 and R8), and the stub has nothing that would take the run. Assumption A2.
- **D4. The run id is `RunId::new(now, entropy)`, with the clock read once and an entropy that the seed gives.** A new function, `Seed::entropy`, sets the entropy of the next created run; it is 0 without a call. It counts up by one for every created run and past an address that is taken, so the ids of a test are fixed by its seed and its clock, and no code of the stub asks for a random number. Reasons: CLAUDE.md, “Randomness” (“the caller passes the random value in … so that tests can fix it”) and “Clock”; the hand-over of 151, section 12; 110, section 12 (a taken id gives a new id). Assumption A3.
- **D5. After `RUN_ID_TRIES` taken addresses the answer is `internal`.** The search for a free address must end for every seed, so it needs a bound and an answer behind it. The bound is the one of the daemon (200, R7: sixteen tries, then an error that 304 answers as `internal`), as a public constant that a test names and never writes as a number. So a test of a client can reach the answer `internal` of a start with sixteen `unusable_run` calls. 151, section 12 told 152 and 153 that the stub never answers `internal`: from this task on it does, in this one case (section 12). Assumption A3.
- **D6. The interval of a run that `run_start` creates is the empty interval at the moment of its creation, for every workflow.** The stub has no scheduler: it evaluates no cron expression and looks no time zone up (154, section 7: “there is no scheduler”; the search of the source refuses `jiff`). For a workflow without a schedule this is assumption A9 of 020, which 210 owns. For a workflow with a schedule the daemon gives “the last completed interval” (the concept, “Schedule and intervals”), which only a scheduler knows; the stub gives the same empty interval and says so. The statement is tagged *default*: a later task may add a way for a seed to state an interval, and a seed without it keeps this one. Assumption A4, with a point for the person.
- **D7. The limit on parallel runs is a count of the runs of the workflow that are not finished.** With `on_overlap: skip` a new run is refused when `max_runs` runs are not finished; with `queue`, when `max_runs + 1` are. `max_runs()` and `on_overlap()` are read from the accepted definition. Reasons: 013, section 7 (“the limit on parallel runs refuses the run (it would be skipped, or the queue of one is taken)”); the concept, “Resources and concurrency” (one run at once by default; the extra run waits or is skipped; the queue holds one). A run of the stub never moves by itself, so a `queued` run stands for a run that takes a place: either it is about to run or it holds the queue. 211 owns the real rule, and whether a run that needs attention counts is open in 200 (its A18). The model is *shown*; for the states that the contract and the concept decide without doubt it is *default* (LM2). Assumption A5.
- **D8. A run can be the base of a rerun when it is finished.** 013 leaves “cannot be the base of a rerun in its state” to 203. The stub refuses a base that is `queued`, `running` or `needs_attention`, and accepts every finished one. *Shown*, with two *default* points for the seeds of clients (RR6). Assumption A6.
- **D9. A rerun takes from its base the interval and the run attempt, and everything else from the present.** The copy, the version and the hash are those of the accepted version; the variables are those of the space at that moment; every parameter has its default and none is overridden. The concept, “Rerun from a step”, names what comes from the old run (the results of the reused steps and the interval) and what is new (the YAML version) and is silent about parameters; a rerun request carries none (013, D14). 203 decides which values the new run gets. The stub writes no `reused` state, as it writes no state at all (D2). The parameters of a rerun are *shown*. Assumption A7, with a point for the person.
- **D10. `source_root` of a created run is absent.** The daemon sets it to the source root of the record (200, R5; 032, M1). No answer of the API shows the member, so no client can see the difference; 032, B1 left the choice to this task, and a value would need one more builder function only to compare a snapshot. The statement is *default*, so that a created run stays equal to a value that a test builds. Assumption A8.
- **D11. A parameter value is checked as the daemon checks it.** A name that the workflow does not declare and a value that `ParamDef::check_value` refuses are `invalid` (013, section 7; 011, D10). A text value that holds U+0000 is `invalid` as well, which `check_value` does not refuse (101, section 10; 200, R4: `ParamNul`). The order follows 200, R4. The NUL rule and the order are *shown*: no merged contract fixes them. Assumption A9.
- **D12. `run_resume` and `run_cancel` follow the letter of their rows.** A resume is recorded whenever the status is `needs_attention`, also for a run that has a cancel request, and a second resume is recorded again, because the run of a stub stays as it is. A cancel is recorded for every run that is not finished, a run that needs attention among them (020, A19; 200, C8). A run that already has a cancel request is answered with success and nothing is recorded (013, A21). Assumption A10.
- **D13. An address that is seeded as unusable is `not_found` for the three commands that name a run,** with the message of an address without a run, as it is for `run_show` (151, D11 and RH3). It still makes its run id taken (D4) and is no run for the limit (D7). Assumption A11.
- **D14. Callers pass `pero_access::admit`.** The four commands need the level `member` (013, 5.2), so a reader is `forbidden`. The one who started a run and the one who asked for a resume or a cancel is `Admitted::identity.actor()` (140, section 1). CLAUDE.md, “Identity and permission checks go through the authentication and authorization interfaces”.
- **D15. The clock is read once by a command that records, and never by one that is refused.** A second cancel records nothing and reads no clock. CLAUDE.md, “Clock”; 154, G7.
- **D16. No variant is added to `SeedError`.** The new function of the seed is checked by nothing: every `u32` is an entropy. The type keeps its 112 bytes, below the 128 of `clippy::result_large_err` (151, D19 and RU5; measured by a run, `notes.md`).
- **D17. Only what a contract fixes is frozen; the model is shown.** As 151, D12 and 158, D12. More is shown here than in 158, because three owners (203, 210, 211) have not designed their rules.
- **D18. The stub stays a test double.** Nothing of it reaches the binary (154, M1 to M3). No dependency is added. CLAUDE.md, “Lightness budget”.
- **D19. The acceptance tests are a new target, `api_stub_run_changes`,** with its own `main.rs`, helpers and values (154, D11; 151, D14; 158, D14).
- **D20. Unit case 44 of 151 reads what it stated from the JSON of the answer.** Section 8, UT5. Code review 1 of 151, finding 2; design review 2 of 158, which names this task as the owner.
- **D21. The task is not split.** Section 11.

## 4. The cells of the four rows

013, section 7. Every cell has a statement of section 6.

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `run_start` | ST5 to ST9 | ST2 | ST3, ST4 | LM1, LM2 |
| `run_rerun` | RR7, RR8 | RR2, RR3 | RR4 | RR5, RR6, LM1, LM2 |
| `run_resume` | RE3, RE4 | RE2 | none: RE5 | RE5 |
| `run_cancel` | CA3 to CA5 | CA2 | none: CA6 | CA6 |

## 5. Interface

All of it is in `pero_api::stub`. Nothing else of the module changes its signature.

### 5.1 The constant

```rust
/// How many addresses a command that creates a run tries before it answers `internal`.
pub const RUN_ID_TRIES: u32 = 16;
```

### 5.2 The seed

```rust
impl Seed {
    /// The entropy of the run id of the next run that a command creates. 0 without a call.
    #[must_use]
    pub fn entropy(self, entropy: u32) -> Seed;
}
```

The function only records, as every function of the seed does. `Stub::new` returns the same errors as before for every seed.

### 5.3 The stub

`Stub` implements `pero_contracts::api::Handle<C>` for `RunStartRequest`, `RunRerunRequest`, `RunResumeRequest` and `RunCancelRequest`, as 154, G1 says it does for all nineteen; the four implementations of today, which answer `unavailable`, are replaced. `Commands<Stub>`, `Stub::new`, `Stub::snapshot`, `Stub::set_run` and `Stub::set_folder` keep their signatures.

### 5.4 What an answer is

A success of each of the four commands is `RunResponse { run }`, where `run` is `RunSummary::new(state, context)` of the two documents of the run as the command left them: the new run for `run_start` and `run_rerun`, the named run for `run_resume` and `run_cancel`.

### 5.5 Messages

Written by the stub. No contract fixes them (D17): they follow 013, 5.3 and CLAUDE.md, “Errors”, and are held by unit case 46 only. `<cause>` is the text of the `ParamValueError` that `check_value` returned. The messages of the callers (401, 403 and the 404 of a space) are those of `pero_access` (140) and are not written in the stub (154, X5).

| | Code | Message |
| --- | --- | --- |
| M1 | `not_found` | `the workflow <workflow> has no accepted version in the space <space>` (the message of 154, 5.5) |
| M2 | `not_found` | `the workflow <workflow> of the space <space> has no run <run_id>` (the message of 151, 5.5) |
| M3 | `invalid` | `the workflow <workflow> has no parameter <name>` |
| M4 | `invalid` | `the value of the parameter <name> of the workflow <workflow> is refused: <cause>` |
| M5 | `invalid` | `the value of the parameter <name> of the workflow <workflow> holds a NUL character` |
| M6 | `invalid` | `the workflow <workflow> has no step <step>` |
| M7 | `conflict` | `the limit on parallel runs of the workflow <workflow> refuses a new run` |
| M8 | `conflict` | `the run <run_id> of the workflow <workflow> is not finished and cannot be the base of a rerun` |
| M9 | `conflict` | `the run <run_id> of the workflow <workflow> has the largest run attempt and cannot be the base of a rerun` |
| M10 | `conflict` | `the run <run_id> of the workflow <workflow> does not need attention and cannot be resumed` |
| M11 | `conflict` | `the run <run_id> of the workflow <workflow> is finished and cannot be cancelled` |
| M12 | `internal` | `no free run id for the workflow <workflow> of the space <space> after <n> tries`, where `<n>` is `RUN_ID_TRIES` |

### 5.6 The errors of the commands

In the order in which they are decided (013, B5). `bad_request` and `too_large` come from the server before the stub is asked (154, G2).

| Code | Status | `run_start` | `run_rerun` | `run_resume` | `run_cancel` |
| --- | --- | --- | --- | --- | --- |
| `unauthenticated` | 401 | CC1 | CC1 | CC1 | CC1 |
| `not_found` | 404 | the space: CC1; M1 | the space: CC1; M1, then M2 | the space: CC1; M2 | the space: CC1; M2 |
| `forbidden` | 403 | CC1 | CC1 | CC1 | CC1 |
| `invalid` | 422 | M3, M4, M5 | M6 | never | never |
| `conflict` | 409 | M7 | M8, M9, M7 | M10 | M11 |
| `internal` | 500 | M12 | M12 | never | never |

No command of the stub answers `unavailable`.

### 5.7 What a later task may change, and what it keeps

A later task of the stub (one that follows 203, 210 or 211, or a task of a client) may change every statement tagged *shown*, add functions to `Seed`, to the builders and to `Stub`, and add variants to `SeedError` below 128 bytes (151, 5.7 and RU5). It keeps:

1. Every statement tagged *frozen*.
2. For a seed that calls only the functions of 154, 151, 158, 155 and this task, the statements tagged *default*: the status `queued` of a created run (ST7); the empty interval at the moment of creation (ST6); the absence of step states and of `source_root` (ST8, RR8); the answer `internal` behind `RUN_ID_TRIES` taken addresses (ID3); the limit in the states of LM2; and the two points of RR6.
3. The value of `RUN_ID_TRIES` is no promise: a test names the constant.

## 6. Behaviour

### Frozen and shown

- FS1. Every sentence of a statement of this section stands under the tag that follows it. `[frozen: R]` restates the rule `R` of a contract or of an earlier task, or is the interface of this task (5.1 to 5.4); an acceptance case checks it. `[shown]` is the stub’s own model of something that another task decides; only unit cases check it. `[default: 5.7]` is a choice of the stub that no contract fixes and that 5.7 promises to keep; acceptance cases rest on it.
- FS2. No acceptance case depends on a *shown* statement. None compares a message of 5.5 with a literal. None writes the value of `RUN_ID_TRIES`. None gives a stub a run of the list that ends 151, RS10. None compares two answers of the stub with each other, except where 154, V4 says that they are equal. And none starts or reruns a workflow whose runs in the seed are in a state that LM1 decides and LM2 does not.
- FS3. Where an acceptance case meets a message of 5.5, it checks the form and one value: the message is not empty, does not start with an upper-case letter, does not end with a full stop, holds no line break, and holds the text of the value that the case names: the workflow, the run id, the parameter or the step of the request (013, 5.3). For M12 it checks the form alone.
- FS4. Where an acceptance case checks what an answer holds, it compares the whole body, read as JSON, with a text of `test-cases.md`. Where it checks what was recorded, it compares `snapshot()` or `snapshot().run_seed(…)` with a value that `test-cases.md` builds through the builders of 151.

### The seed

- CS1. `Seed::entropy(e)` records `e`; a second call replaces the first. `Seed::new()` has the entropy 0, so `entropy(0)` gives the same seed as no call, and two seeds that differ in nothing but the entropy are not equal (154, S4, read with this). `[frozen: 5.2]`
- CS2. `Stub::new` accepts every entropy and compares it with nothing. `[frozen: 5.2]`
- CS3. `snapshot()` holds the entropy that the next created run would take first (ID2). So a stub that is made from a snapshot creates the runs that the first stub would create (154, V4). `[frozen: 5.2; 154, V4]`

### Every command

- CG1. The stub serves the nineteen commands of `COMMANDS`. 154, N1 and N2 hold for no command any more. `[frozen: 154, N3]`
- CG2. The stub is asked after the server has read the request: a body that does not read as the request of the command is `bad_request` whoever calls, and nothing changes (154, G2; 151, RG2). The stub calls `validate` nowhere, and `validate` of the four requests refuses nothing (013, 5.2). `[frozen: 154, G2]`
- CG3. A command that is answered with an error has changed nothing: `snapshot()` equals the snapshot before it, the entropy included. `[frozen: 013, B6; 154, G3]`
- CG4. The future of `handle` is complete at its first poll, and a command reads and changes the state as one step (154, G5 and G6). `[frozen: 154, G5 and G6]`
- CG5. `run_start` and `run_rerun` read the clock once, after every check of ST1 or RR1 has passed and before the id is searched. `run_resume` and `run_cancel` read it once, when they record a request. A call that is refused, and a cancel that records nothing (CA5), read no clock. `[frozen: 154, G7; CLAUDE.md, “Clock”]`
- CG6. A success changes one thing. `run_start` and `run_rerun` add one run at an address that held nothing, and raise the entropy (ID2). `run_resume` and `run_cancel` add one request at the end of the requests of the run they name. No command of this task changes a record, a text, a paused state, a removed version, a folder, a probe, a load, a variable, a secret name, a pool or a setting of a space, and none changes another run. `[frozen: 013, section 7; 154, Q10]`
- CG7. The other commands answer from the changed state at once: `run_list` and `run_show` show a created run and a recorded request (151, RL1 and RH1), and `snapshot().run_seed(…)` returns the run. `[frozen: 151, RV1, RL1 and RH1]`
- CG8. Nothing happens after a command: no later call and no moved clock changes a created run or acts on a request. A test moves a run with `Stub::set_run`, which replaces it whole, its requests included (151, RV2). `[frozen: 151, D1 and D8]`
- CG9. The code of this task starts no task, thread or process, reads and writes no file, reads no environment variable, asks for no random number and writes nothing to the log (154, M3). No file outside the module names it (154, M2). `[frozen: 154, M2 and M3]`

### Callers

- CC1. Each of the four commands calls `pero_access::admit` once, before it reads the state. A user id that the seed does not have is `unauthenticated`. A space in which the caller has no level, and a space that the seed does not have, are `not_found` with one message. A caller with the level `reader` is `forbidden`. A member of the space and an administrator pass, in a folder-managed and in an API-managed space alike. The three messages are those of 140. `[frozen: 013, B1 to B3 and 5.2; 140; 154, X1 to X5]`
- CC2. These answers come before every check of the command itself: a reader is `forbidden` and a caller without a level is `not_found` for the space, whatever workflow, run, parameter or step the request names. `[frozen: 013, B5]`
- CC3. `started_by` of a created run, and `by` of a recorded request, is `Admitted::identity.actor()`: the user whose name the seed gives for the user id of the caller. `[frozen: 013, section 7; 140, section 1]`

### Run ids

- ID1. A command that creates a run reads the clock once: `now`. With `e` the entropy of the state, it takes the first `k` of 0, 1, … below `RUN_ID_TRIES` for which the state has neither a run nor an unusable mark at the address of the space, the workflow and `RunId::new(now, e.wrapping_add(k))`. That is the run id. `[frozen: 5.1 and 5.2]`
- ID2. After the run is created the entropy of the state is `e.wrapping_add(k).wrapping_add(1)`. `[frozen: 5.2]`
- ID3. When all `RUN_ID_TRIES` addresses are taken, the answer is `internal` with M12, and nothing changes. `[default: 5.7]`
- ID4. A run or a mark of another workflow or of another space with the same run id takes nothing. `[frozen: 5.2]`
- ID5. `started_at` of the state and of the context of a created run is `now`, with its milliseconds; the run id holds its second (012; CLAUDE.md, “A run id starts with the UTC start time”). `[frozen: 012]`

### The limit on parallel runs

- LM1. Let `n` be the number of runs of the space and the workflow of the request whose status is `queued`, `running` or `needs_attention`. An unusable address is no run. Let `m` be `max_runs()` of the accepted definition. With `on_overlap()` `skip` the limit refuses a new run when `n ≥ m`; with `queue`, when `n ≥ m + 1`. A refused run is `conflict` with M7. `[shown]`
- LM2. LM1 is kept, as the count that the contract and the concept describe (013, section 7; the concept, “Resources and concurrency”), for every state in which each unfinished run of the workflow is one of these: a seeded run that is `running`; one seeded run that is `queued`, beside at least `m` that are `running`; a run that a command of the stub created and that no `set_run` has replaced. In such a state an unusable address counts as no run. So no unfinished run refuses nothing; with `skip`, `m` runs refuse the next; with `queue`, `m` runs leave one place and `m + 1` refuse the next; and a second start of a workflow with the default limit is refused. `[default: 5.7]`

### `run_start`

- ST1. After CC1 the checks come in this order: ST2, then ST3 and ST4, then the limit (LM1). The first that fails is the answer. Then the id is searched (ID1 to ID3) and the run is recorded. `[frozen: 013, B5]`
- ST2. A workflow without a record in the space is `not_found` with M1: a name that the seed never had, a workflow of another space, and a workflow that `workflow_delete` removed, whose runs stay (016, B32). `[frozen: 013, section 7; 016, B32]`
- ST3. A parameter of the request that the accepted definition does not declare is `invalid`, and so is a value that `ParamDef::check_value` of its definition refuses. No value is converted: the text `"250"` is no number (013, D14). `[frozen: 013, section 7; 011, D10]` When several faults stand in one request, the answer names the least undeclared name, with M3; without one, it goes through the declared parameters that the request names in the order of their names and answers for the first whose value `check_value` refuses (M4) or, after that check, holds U+0000 (ST4). `[shown]`
- ST4. A text value that `check_value` accepts and that holds the character U+0000 is `invalid` with M5. `[shown]`
- ST5. The context of the new run: `workflow_version` is the version of the record, and `workflow_hash` is the hash of the accepted text, which is also the copy of the run (016, B31: after an apply, the new text); the trigger is `manual`; `started_by` is CC3; `run_attempt` is 1; `params` has one entry for every parameter that the definition declares, with the value of the request where the request names it and the default otherwise; `overridden` holds exactly the names that the request gave, also where the value equals the default; `vars` holds every variable of the space as `space_vars` would answer it at that moment, by 154, Q8. `[frozen: 013, section 7; 012; 016, B31; 154, Q8]`
- ST6. The interval of the new run is `Interval::new(now, now)`, whether the workflow has a schedule or not. `[default: 5.7]`
- ST7. The state of the new run: the status `queued`, no `ended_at`, no request. `[default: 5.7]` for the status, which 013 leaves between `queued` and `running`; `[frozen: 013, section 7]` for the rest.
- ST8. The new run has no step state, and `source_root` of its context is absent, so the run equals a `RunSeed` that the builders of 151 give. `[default: 5.7]`
- ST9. A paused workflow, a workflow of a space whose schedules are off, and a workflow with or without a schedule start alike, and the paused state stays as it is (016, B33; CLAUDE.md, “A pause stops the schedule only”). `[frozen: 016, B33]`
- ST10. The stub does not check the copy again: a seeded text that layer 1 refuses (156) starts like any other. `[shown]`

### `run_rerun`

- RR1. After CC1 the checks come in this order: RR2, RR3, RR4, RR5, the limit (LM1). Then the id is searched and the run is recorded. `[frozen: 013, B5]` for the order of the codes; `[shown]` for the order of two checks with one code.
- RR2. A workflow without a record in the space is `not_found` with M1, also when the run of the request exists (016, B32). `[frozen: 013, section 7]`
- RR3. An address at which the state has no run is `not_found` with M2: a run id that the workflow does not have, the run id of a run of another workflow or of another space, and an unusable address, which is no run for these commands as it is none for `run_show`. `[frozen: 013, section 7; 151, RH3]`
- RR4. A `from_step` that is no step of the accepted definition is `invalid` with M6, also when the copy of the base has that step. A step that the accepted definition has and the copy of the base has not is accepted. `[frozen: 013, section 7]` for the first sentence; `[shown]` for the second.
- RR5. A base whose status is `queued`, `running` or `needs_attention` is `conflict` with M8. A base whose `run_attempt` is `u32::MAX` is `conflict` with M9. `[shown]`
- RR6. Two points of RR5 that a later task keeps: a base that is `running` is `conflict`; and a base that is `success`, `failed` or `cancelled`, has an `ended_at` and a run attempt below `u32::MAX` is accepted when RR2 to RR4 and the limit refuse nothing. `[default: 5.7]`
- RR7. The new run: its copy, `workflow_version` and `workflow_hash` are those of the accepted version, not of the base; the trigger is `rerun` with `based_on` the run id of the base and `from_step` of the request; `started_by` is CC3; the interval is the interval of the base; `run_attempt` is that of the base plus 1; `vars` is as ST5 says; the state is as ST7 says and there is no step state, as ST8 says. The base is not changed. `[frozen: 013, section 7; the concept, “Rerun from a step”]`, with the tags of ST7 and ST8 for what they say.
- RR8. `params` of the new run has the default of every parameter that the accepted definition declares, and `overridden` is empty, whatever the base had. `[shown]` `source_root` is absent, as ST8 says. `[default: 5.7]`

### `run_resume`

- RE1. After CC1: RE2, then RE5. `[frozen: 013, B5]`
- RE2. An address at which the state has no run is `not_found` with M2, as RR3 says, with its tags. The command needs no record of the workflow: a run of a deleted workflow is resumed. `[frozen: 013, section 7; 016, B32]`
- RE3. For a run whose status is `needs_attention` the command adds `RunRequest { kind: Resume, by, at }` at the end of its requests, with `by` of CC3 and `at` the clock. Nothing else of the run changes: the status stays `needs_attention` (CG8). The answer is the summary of the run. `[frozen: 013, section 7]`
- RE4. That holds for a run that has a cancel request, whose answer keeps `cancel_requested` true. `[frozen: 013, section 7]` A second resume of the same run is recorded as the first was. `[shown]`
- RE5. A run whose status is anything but `needs_attention` is `conflict` with M10. No request is `invalid`. `[frozen: 013, section 7]`

### `run_cancel`

- CA1. After CC1: CA2, then CA6, then CA5. `[frozen: 013, B5]`
- CA2. An address at which the state has no run is `not_found` with M2, as RR3 says, with its tags. The command needs no record of the workflow. `[frozen: 013, section 7; 016, B32]`
- CA3. For a run that is `queued`, `running` or `needs_attention` and has no cancel request, the command adds `RunRequest { kind: Cancel, by, at }` at the end of its requests. Nothing else of the run changes: the status stays (CG8). `[frozen: 013, section 7; 020, A19]`
- CA4. The answer is the summary of the run, with `cancel_requested` true. `[frozen: 013, section 7]`
- CA5. A run that is not finished and already has a request of the kind `cancel` is answered as CA4 says, and nothing is recorded: the requests, their callers and their times stay, whoever calls and whenever (013, A21). `[frozen: 013, A21]`
- CA6. A run that is `success`, `failed` or `cancelled` is `conflict` with M11, with or without a cancel request. No request is `invalid`. `[frozen: 013, section 7]`

## 7. What the stub keeps of each rule, and where it does less

| Rule | What the stub does |
| --- | --- |
| 013, section 7, the four rows | Kept for every cell (section 4). The three rules that 013 leaves to 203, 210 and 211 are models: RR5 and RR8, ST6, LM1 |
| 013, B5 and B6 | Kept: ST1, RR1, RE1, CA1, CG3 |
| 013, A21 (a second cancel) | Kept: CA5 |
| 016, B31 to B33 | Kept: ST5, ST2, ST9 |
| 154, Q10; 021, note 151.7 | Kept: CG6. No case expects a run that appears between two answers of a walk to be present or absent (`test-cases.md`) |
| 110, section 12 (the run exists before the answer; a taken id gives a new id) | Kept in memory: CG4, CG7, ID1. There is no state store, no file and no marker of an active run |
| 140, section 1 | Kept: CC3 |
| 101, section 10; 011, D10 | Kept: ST3, ST4 |
| 020, A9 | Followed for every workflow: ST6. Less than the daemon for a workflow with a schedule, which gets the last completed interval there |
| 020, A19; 200, C8 | Kept for the command: CA3, RE3. What follows a resume or a cancel is not modelled |
| 200, R3 (the copy is checked at the start) | Not done: ST10 |
| 200, R4 (parameters) | Kept, as a model until 200 and 304 are merged: ST3, ST4 |
| 200, R5 (the context) | Kept but for `source_root`, which is absent: ST8 |
| 200, R6 (a `waiting` state for every step) | Not done: no step state, ST8. `run_show` answers the same |
| 200, R7 (the id) | The bound and the count are kept; the clock is read once and not for every try, and the entropy comes from the seed and not from `getrandom`: ID1 to ID3 |
| 200, R9 and 211 (the limit) | A count inside the stub: LM1 |
| 200, section 7; 203; 204 (what a cancel stops, what a resume runs, `reused` states) | Not done: CG8, D9 |
| The concept, “Rerun from a step” | The new run, the unchanged base, the current version and the interval are kept (RR7). No step is marked `reused`, and limits apply as LM1 says |
| The concept, “Audit” (who started) | `started_by` of the context and `by` of a request (CC3). There is no history file |

## 8. The unit tests of `pero-api`

- UT1. In `crates/pero-api/src/tests/stub.rs` the list `NOT_SERVED` and the two tests that hold 154, N1 and N2 for it are removed, and the list `SERVED` holds the nineteen commands in the order of `COMMANDS`, each with a request that reads and that an administrator of the seed of those tests is answered 200 for while the walk goes through the list in that order. The seed of those tests gets what the four requests need: a finished run for `run_rerun`, a run that needs attention for `run_resume`, and for `run_start` a workflow that has no unfinished run and is not the workflow of the rerun. The walk asserts that every command of `COMMANDS` is answered 200 and that the names are those of `SERVED`; the two counts become 19 and 0.
- UT2. The unit tests that this task adds stand in a new file, `crates/pero-api/src/tests/stub_run_changes.rs`, with one `mod` line in `crates/pero-api/src/tests.rs`. They wait for nothing: they call `Handle::handle` or `Commands::dispatch`, poll the future once and use no socket (151, RU2). None calls `until`, `rest` or `exchange`.
- UT3. The search of the source (151, RU3) gets the new files in its list, so that the list is again every `.rs` file of `crates/pero-api/src/stub/`. `.now()` and `clock.now()` stand five times each: the three places of today, one in the code that creates a run, which `run_start` and `run_rerun` share, and one in the code that records a request, which `run_resume` and `run_cancel` share; the test names the five in a comment. `pero_workflow::parse(` and `parse(` stay at two, and `check_bytes(` at one. `self.admit(caller, &request).await?` stands once for every command of `SERVED`, and `.await` once more than that, with no number written. The code of this task holds no `validate(` and none of the words of the list of that test. `list.rs`, `runs.rs` and `log.rs` still do not name the clock.
- UT4. `std::mem::size_of::<SeedError>()` stays below 128 (151, RU5; its unit case 59 is not changed). The unit case of the messages of `SeedError` is not changed: there is no new variant.
- UT5. Unit case 44 of 151, `a_run_that_no_daemon_would_write_is_accepted_and_shown` in `crates/pero-api/src/tests/stub_runs.rs`, is extended; nothing else of that file changes. Its list of runs gets two more: a run stated with `rerun("alice", …, 1)`, and a run with a step stated as `StepStatus::Success` whose one attempt has ended with `exit_code(3)`. Beside the comparison with `RunDetail::new` that it has, the test reads from the JSON of each answer, and compares with literals written in the test, the members that the comment of the run states. At least: for the unfinished run with an `ended_at`, `run.status` is `"running"` and `run.ended_at` is the text of the time that was given; for the rerun, `run_attempt` is `1` and `run.trigger.kind` is `"rerun"`; for the step, its `status` is `"success"` and `attempts[0].exit_code` is `3`. So a builder that raises a run attempt, sets a status from an end time, or derives the status of a step from its attempt fails the test (the faults `b-rerun-attempt-min-2`, `b-ended-sets-status` and `b-step-status-derived` of code review 1 of 151).
- UT6. The doc comment of the module and of the crate say that the stub serves every command.

## 9. Dependencies

None is added. The code of this task needs `pero-access` and `pero-contracts`, which `pero-api` has. `crates/pero-api/Cargo.toml`, the root `Cargo.toml` and `Cargo.lock` do not change, and the acceptance crate needs no change of its manifest. Nothing of this reaches the binary (154, M2).

Depends on merged work only: 154, 156, 151, 158, 155 and 032. 032 was merged while this design was written; the acceptance tests and the development start on a branch that holds it. 200 is read and not needed: no statement that is *frozen* rests on it.

## 10. Files this task may touch

The developer:

- `crates/pero-api/src/stub/mod.rs`: `RUN_ID_TRIES`, the entropy of `Seed` and of the state, `Seed::entropy`, the `mod` and `pub use` lines, the removal of `not_served!` and of what only it used, and the doc comment of the module.
- New files under `crates/pero-api/src/stub/`, for example `start.rs` for the two commands that create a run and `request.rs` for the two that record a request.
- `crates/pero-api/src/stub/runs.rs`: functions that are not public, for what a created run and a recorded request need of the private fields of `RunSeed`. No public function is added or changed, and `RunState`, `RunContext` and `RunRequest` are still built in one place each (151, case 56).
- `crates/pero-api/src/stub/list.rs` and `log.rs`: only to share the function that writes M2, if the developer moves it.
- `crates/pero-api/src/lib.rs`: the doc comment of the crate only, where it speaks of the stub.
- `crates/pero-api/src/tests/stub.rs`: UT1 and UT3, and nothing else.
- `crates/pero-api/src/tests/stub_runs.rs`: UT5, and nothing else.
- `crates/pero-api/src/tests/stub_run_changes.rs` (new), and its `mod` line in `crates/pero-api/src/tests.rs`.
- `tasks/159-api-stub-run-changes/notes.md`.

The acceptance test author:

- `tests/acceptance/tests/api_stub_run_changes/` (new): one test target with a `main.rs` that lists its modules and with helpers and values of its own. No file of it is taken from another target by a `#[path]`.
- `tasks/159-api-stub-run-changes/notes.md`.

Not touched: `crates/pero-api/Cargo.toml`, `crates/pero-api/src/server/`, `client.rs` and `cli.rs`; `crates/pero-api/src/stub/check.rs`, `change.rs`, `folder.rs` and `reload.rs`; `crates/pero-api/src/tests/server.rs`, `socket.rs`, `limits.rs`, `stub_log.rs` and `stub_reload.rs`, and every helper of `tests.rs`; every file of every other crate; `Cargo.toml` and `Cargo.lock`; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; and the frozen tests of every other task.

What changes in merged specifications and frozen tests: no text of either. Three statements are read with this task from its merge on:

1. 154, N1 and N2 hold for no command, as 154, N3 arranges; 151, RG1, 158, LG1 and 155, RL1 are read with CG1.
2. 154, S4 (when two seeds are equal) is read with CS1: the entropy is compared too. No frozen test calls `Seed::entropy`, so none sees the difference.
3. The note of 151, section 12 for 152 and 153, “the stub never answers `internal`”, is read with ID3.

No frozen line must change. How that was checked, at main 723da82:

- A search for the names of the four commands, of their request types, for `does not serve`, `unavailable`, `503`, `entropy` and `RUN_ID_TRIES` over `tests/acceptance/tests/api_stub`, `api_stub_apply`, `api_stub_runs`, `api_stub_log`, `api_stub_reload`, `dashboard_ui` and `contracts_attempt_log_stop` finds no line that calls one of the four commands on a stub or expects the answer of 154, N1. What it finds: a helper named `run_start` of `api_stub_log/seeds.rs`, which builds a seed; two comments on the statuses of other commands; in `dashboard_ui`, requests of `run_start` that `pero ui` itself refuses as not read-only and never forwards, its own answers 503 for a socket without a daemon, and the entropy of its keys; and in `contracts_attempt_log_stop`, a list of the run commands whose schemas are read.
- `contracts_run_source_root/stub.rs` of 032 (its case 29) builds `RunSeed` values through the builders and holds that `source_root` is absent; this task adds no public function to a builder (D10).
- Every frozen test that expects a refused seed names its variant; this task adds none.
- No frozen seed calls `Seed::entropy`, so every frozen answer is as before.

## 11. Split

None. The estimate: 400 lines of product code, 900 of unit tests with the three rewrites, and 4 000 to 4 500 of acceptance tests for 39 cases, which is the size of 151 and of 158 as they were merged, each as one pull request. The parts do not stand alone: the four commands share the callers, the address of a run, the two lists of the unit tests and the removal of `not_served!`, and a first half would leave the macro for two commands and rewrite the same unit tests twice.

## 12. Notes for other tasks

- **The main session.** 032 is on main at 723da82 and the task branch is at dcafbb5. The branch is updated with main before step 2a, so that the acceptance tests are written on the contract with `source_root`. No row of the board is asked for.
- **152 and 153.** The stub now answers every command. For a start: `queued`, the empty interval at the moment of the start (*default*), ids that a test fixes with `Seed::entropy` and its clock. A reliable `conflict` of a start: start the same workflow twice, or seed a `running` run (LM2). A reliable `internal`: `RUN_ID_TRIES` unusable addresses at the ids that the start would try. The stub never answers `internal` otherwise. A created run has no step state: `run_log` of its steps is `not_found` until the test puts a state in place with `set_run`.
- **160 and 161.** Nothing changes for a seed without a call of this task.
- **200, 203, 204, 304.** Section 7 lists where the stub does less. 304 answers what the engine returns; where the daemon’s rule differs from a *shown* statement, a later task of the stub follows the daemon, and no frozen test of this task breaks.
- **203.** Two questions that the stub answers with a model: which states make a run a base of a rerun (RR5), and which parameter values a rerun gets (RR8). The stub gives the defaults; the values of the base would keep a rerun on the same data, as the interval does.
- **210.** The interval of a manual run: 020, A9 for a workflow without a schedule, and the last completed interval for one with a schedule. The stub gives the first to both (ST6).
- **211.** The limit for a manual start and for a rerun (LM1), and whether a run that needs attention counts (200, A18).
- **The contracts owner.** No task is asked for. Every type that the four commands need is in the contracts as merged.

## 13. Assumptions

Each is also in `docs/open-questions.md`, section `159-api-stub-run-changes`, with its question.

- A1. A created run has no step state (D2).
- A2. A created run is `queued` (D3).
- A3. The entropy of the seed, counted up; `RUN_ID_TRIES` is 16; `internal` behind it (D4, D5).
- A4. The interval of a started run is the empty interval at its creation, with a schedule too (D6).
- A5. The limit is a count of unfinished runs, a run that needs attention among them (D7).
- A6. A finished run is a base of a rerun; a run attempt of `u32::MAX` is not (D8).
- A7. A rerun gets the defaults of the parameters and the variables of the moment (D9).
- A8. `source_root` of a created run is absent (D10).
- A9. A NUL in a text value is `invalid`; the order of the parameter checks is that of 200, R4 (D11).
- A10. A resume is recorded whenever the run needs attention, a second time too; a cancel for every unfinished run (D12).
- A11. An unusable address is `not_found` for a run command, takes its id and is no run for the limit (D13).
- A12. The texts of the twelve messages (5.5).
- A13. The copy is not checked at a start (ST10).
- A14. The unit tests: the list of nineteen, five places that read the clock, and the extension of case 44 (section 8).
- A15. One pull request, and the target `api_stub_run_changes` (D19, D21).
