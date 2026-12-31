Verdict: approved

# 024-contracts-attempt-log-stop: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 024-contracts-attempt-log-stop` of `docs/open-questions.md`, at 7995300 (one commit on main 040a26c). Main is 666bd27. No P0, P1 or P2 finding. Seven P3 findings for the backlog, in the section “Findings”.

The design was not taken on its word. The change was built again from nothing in a scratch copy of main 666bd27, and every JSON text of the specification was checked by a probe that reads the texts out of `spec.md` itself. “Measured” below means measured there; the section “What was run” has the list.

## 1. The type change

**Ruling: right as designed, and `Attempt` is the right and the only place.**

- **Name, type, form.** `log_stop: Option<LogStopCause>` is the member of `StepResult` (019) with the same name, type and text, so the run folder and the answer use one word. It is an `Option` that is left out when empty, and `null` reads as absent: `CLAUDE.md`, “Contracts”. Measured: R1, R2, R3.
- **Position.** Declared last, after `process`. A value without the member is written with the bytes of before (measured: E3 is the 709 bytes of 012), and no member moves (012, S4).
- **JSON.** The texts A0, A1, A2, E3 (709 bytes), Y1 (743 bytes, and in one line), Y2, D1 (769 bytes), D0 (743 bytes), L and D2 are exact, byte for byte, and the copy of the workflow has 75 bytes. D1, D0, L and D2 were produced by the stub from the seed as section 6 describes it in prose.
- **Schema.** S1 to S4 hold: the member is not required, `additionalProperties` stays `false`, and of all 19 commands of `COMMANDS` only the answer schema of `run_show` names `log_stop` (the specification claims it for the seven run commands; the other twelve were checked too). The two shapes of section 10 are what `schemars` gives.
- **Why `Attempt`.** The concept, “Investigation commands”: showing a run gives “for each step, all attempts with times and the failure reason”; “State files”: the step state keeps the attempts, and the daemon is its only writer. The fact belongs to one attempt, and `RunDetail::new` passes attempts through unchanged (013, D12 and A8), so no API type changes. The four reasons of D4 for leaving `RunLogResponse` alone are sound.
- **Nothing a client must see is missing.**
  - `run_list`: `RunSummary` holds no attempts and no status depends on the member (M4). A list has nothing to show.
  - A command of a hook or of a notification has the same step state and the same step result as a step (012, S14), and `RunDetail::steps` shows it. E5 says so.
  - A hook or a notification as a reader: the member decides nothing and reaches no command (M4, E4). The concept fires a notification on a state change, and a log that was given up is none. Adding it would invent a feature.
- **One limit of what the member says,** for the client tasks: finding 3.

## 2. The format version stays 1

**Ruling: inside S2 of 012 as 019 reworded it, and inside the ruling of 019 design review 1 (A2).** The four conditions of the sentence are met: a contracts task; merged before 300-assembly; an optional member; every older document reads as the same value, and the specification says so (D5, F2, section 7).

- **300 is not merged.** `git cat-file -e main:tasks/300-assembly/spec.md` and the same on `HEAD` both fail (exit 128, “does not exist”), run at the end of this review. 300 waits for 024 through 200 to 203, so it cannot overtake. Finding 2 is about the missing case.
- **The question of F8 of 019 design review 2 does not arise.** The addition is to the step state, for which an older build answers as it would for a newer format. Nothing removes or replaces a step state that does not read: the cleanup of `pero-state` does not read step states.

**Compatibility, both ways, measured.** The old side was run with the unchanged types of main (a probe that depends on `crates/pero-contracts` of this worktree).

| Reader | Document | Result |
| --- | --- | --- |
| With 024 | Any step state or `run_show` answer from before | The same value, `log_stop` `None` |
| Before 024 | A step state or an answer without the member | The same value; the bytes are those the old build writes |
| Before 024, `StepState::from_json` | A step state with the member, also as `null` | `ReadError::Invalid { kind: "step state" }`: “unknown field `log_stop`, expected one of `number`, `started_at`, `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process`” |
| Before 024, a client | A `run_show` answer with the member | `ResponseError::Malformed { command: "run_show", status: 200, .. }` |

**Can a reader that exists on main meet a document with the member before 300? No.** A step state is written by the stub engine of `crates/pero/src/engine.rs`, whose one literal gets `log_stop: None` and which K2 forbids to copy the member, and by `backend.rs`, which writes no attempt. The readers are the file store of `pero-state` and the clients of `run_show`. The only other source is the stub of `pero-api`, in memory, in a test of the same build. So the two losing rows need an assembled Pero on the writing side and a development build from before 024 on the reading side.

## 3. The frozen tests of six merged tasks

This review is the specification review of these changes. Each line was applied in the scratch copy of main 666bd27; the file, the line numbers, the line above and the indentation are as section 9.1 gives them.

| # | File | Old | New | Ruling |
| --- | --- | --- | --- | --- |
| 1 | `tests/acceptance/tests/contracts_state/examples.rs` (012), in `e3_filled()`, after line 399, `process: Some(process(4242, "8412345")),` | Nothing | `log_stop: None,` with twelve spaces | Approved. The compiler names the literal at line 391. No expected value changes |
| 2 | The same file, in `attempt()`, after line 591, `process: None,` | Nothing | `log_stop: None,` with eight spaces | Approved. The compiler names the literal at line 583 |
| 3 | `tests/acceptance/tests/contracts_state/schemas.rs` (012), case 45, after line 102, `"process",` | Nothing | `"log_stop",` with twelve spaces | Approved. The one expected value that changes. Case 45 tests D1 and S2 of 012, and T5 amends D1. Without the line the case fails and nothing else does; with it `contracts_state` has 50 passed |
| 4 | `tests/acceptance/tests/state_runs/step_state.rs` (110), case 43, after line 30, `process: None,` | Nothing | `log_stop: None,` with eight spaces | Approved. Literal at line 22 |
| 5 | `tests/acceptance/tests/state_logs/support.rs` (112), in `att()`, after line 338, `process: None,` | Nothing | `log_stop: None,` with eight spaces | Approved. Literal at line 330 |
| 6 | `tests/acceptance/tests/state_prune/support.rs` (113), in `attempted()`, after line 870, `process: None,` | Nothing | `log_stop: None,` with twelve spaces | Approved. Literal at line 862 |
| 7 | `tests/acceptance/tests/ops_prune/support.rs` (230), in `attempted()`, after line 1652, `process: None,` | Nothing | `log_stop: None,` with twelve spaces | Approved. Literal at line 1644 |
| 8 | `tests/acceptance/tests/ops_wire_prune/support.rs` (233), in `attempted()`, after line 301, `process: None,` | Nothing | `log_stop: None,` with twelve spaces | Approved. Literal at line 293 |

Each is exactly what the type forces and nothing more: seven times a field that Rust asks every complete literal to name, once the name of a property that the generated schema now has. Lines 1, 2 and 4 to 8 build the values they built before.

**The list is complete at 666bd27.**

- `cargo check --workspace --all-targets` named fifteen sites in two rounds, 4 and then 11, and passed in the third with no warning: the eight of section 11 and the seven of the table.
- The search of section 9.4 has 33 hits in 13 files at 666bd27, classed as the specification says. The branches of 117 and 137 add no site.
- The targets that main gained since 040a26c hold no literal and pass unchanged: `apply_versions` (98) and `api_stub_reload` (83).
- `cargo test --workspace` with the member and the fifteen lines: 3 777 tests, 3 776 passed, one failed, case 45 of 012. With line 3 and everything else of the design: 3 783 passed, none failed (the 3 777 and the six tests of my probe).
- The acceptance tests of the scratch copy differ from main by these eight lines and nothing else (compared with `diff -ru`).

**The class approval of section 9.4 is approved, narrowly.** A complete literal of `pero_contracts::state::Attempt` that reaches main in a frozen file before 024 is merged gets one added line `log_stop: None,` after the last line of its `process` member, with that indentation. Nothing else is covered: a second expected value, or a frozen test other than case 45 that fails, comes back to specification review.

## 4. The crates touched, and the setter

**The member with the fifteen lines is the smallest set that builds.** Measured without the setter: the whole workspace builds with no warning. Outside `pero-contracts` that is one line of product code in `pero-api`, one in `pero`, and five lines in unit tests of `pero-state` and `pero`. 019 needed lines of the same kind in `pero-wrapper` and `pero`, and these are held to K1.

**The setter `AttemptSeed::log_stop`: it stays in this pull request.** One answer, with its limits:

- **It is not forced, and 200 does not need it.** It is the one change outside the crate of this task that the compiler does not ask for. `CLAUDE.md`, “Roles and the loop” (“Work inside the crate your task owns. If you need a change elsewhere, record it as a task”) is the rule it has to answer.
- **Why it is admitted.** The specification of the crate that owns the file asks this task for it, and that specification was approved: 151, section 12, “024”: “add the member there and a setter to `AttemptSeed`”; 151, section 5.7 lets a later task add functions to the builders; 151, D2 and RS5 give every member of `Attempt` one function. It is additive, seven lines, in a file the compiler touches anyway, and no task of `pero-api` is in flight.
- **Not a precedent.** A contracts task that wants a change in another crate that the compiler does not force, without such a note in the approved specification of that crate, records a task.
- **What can be cut, said plainly.** Without losing anything that 200 needs, the setter can leave with: section 4.2; I2; B1 to B4; the stub answers of section 6 (D0 and D1 as answers of the stub, L, D2); acceptance cases 33 to 39; unit cases 51 and 52; the `pero-api` half of case 54; A7. That is seven of the 39 acceptance cases. Cutting it now costs one more design iteration on the critical path, because V1 and V4 would lose their only cases (finding 5), which is more than the seven cases cost. That is why it stays.
- **If the person chooses (b) of A7 after all:** 159-api-stub-run-changes takes the block, since it is the next task in `pero-api` and already changes both files; 152 and 153 get it through 159, and 161 then waits for 159.

## 5. The rule for 200

**Ruling: E1 to E6 are complete and testable, and contradict neither the concept nor 120 to 123.**

- The wrapper writes the member once, with the result, when the command has ended (019, M1 to M5; 123). The daemon is the only writer of the step state (concept, “State files”) and copies the member in the write that sets `ended_at` (E1). The reworded texts of 121 (D15, LIM13, A13) name both conditions, the merge of 024 and the copy by the engine, and stay true.
- E6 names four tests that 200 owes; each has an input and an expected value.
- E5 covers the commands of hooks and notifications. E4 keeps the member out of every decision, which Y2 shows: a step whose first attempt lost its log succeeds at the second.
- **An attempt whose result is lost** keeps `None` (E2), and nothing else is possible: the daemon has no other source. For such an attempt absence says nothing about the log. The likeliest cause of a failed log write, a full disk, also fails the write of the result in the same folder, so the member will often be absent exactly then. A10 says this in its last sentence; the client notes do not (finding 3).
- E3 has a wording point for the designer of 200 (finding 7).

## 6. The test cases

- **Exact and writable from the specification.** Every acceptance case names its input and its expected value. My probe was written from `spec.md` and `test-cases.md` alone and passed at the first run: six tests that cover the texts of section 6, R1 to R10 (the sixteen values, the member twice, the four names, the formats, the 742 prefixes, 100 000 brackets), S1 to S4, case 27, and the stub answers D1, D0, L and D2.
- **No case sleeps,** moves a clock, uses the network or starts a process.
- **Counting.** Case 14 and case 19 loop over named inputs and assert each one; that is not passing by counting. Case 34 has a count where the value is known (finding 4).
- **Coverage.** Every statement of section 5 has a case, with the exceptions the coverage table names itself: M1 to M5 (200 owns them), F2 (finding 2) and F4 (no older client exists in the workspace; measured here with the types of main).
- **Numbers at 666bd27,** for the integration tester: the workspace has 3 777 tests before this task adds its own; the unit tests of `pero-api` are 102, not 91. The numbers of cases 42 and 43 hold: 50, and 76, 67, 73, 93, 47.

## 7. Assumptions and open points

All ten are recorded in `docs/open-questions.md`, each is the simplest decision, and none contradicts the concept. The section stands after that of 019, which it continues, and not at the end of the file. That is no finding; the main session reports the trial merge with main as clean, and I did not repeat it.

**For the person:**

1. **A2.** The step state keeps format version 1. It is the second use of the sentence that 019 put into S2 of 012 and that the person has still to confirm, together with the event that ends the window (the merge of 300-assembly). If the person refuses, the step result and the step state go to version 2 through a contracts task; the member itself stays as designed.
2. **A10.** What is lost if the task is struck: no command of the API can tell a log that the wrapper gave up from a complete one, and the engine of 200 has nowhere to record it. The honest size of the gain: the case is rare, and when the disk is full the result is often lost with the log, and then the member is absent too.
3. **A7.** The setter of the stub is part of this pull request by the ruling of section 4. Choice (b), a task of `pero-api`, stays open to the person.
4. **A3.** After 300, a build from before 024 cannot read a step state that has the member. Such a build is a development build; no rule is added.

## 8. Board lines

No new task. Proposed changes:

- **159-api-stub-run-changes:** add 024 to its dependencies. It changes `crates/pero-api/src/stub/runs.rs` and `crates/pero-api/src/tests/stub_runs.rs`, which 024 changes too, and it keeps B1 to B3 of 024.
- **161-dashboard-pages:** add 024 to its dependencies; its type of an attempt gets the member (section 14 of the specification). 152 and 153 get 024 through 159; if 159 does not get the dependency, 152 does.
- **200-engine-core:** its design may start now, from sections 4 and 13; no finding here changes either. With it go finding 7 and the last point of section 5 above.
- **Before the merge of 024:** the main session repeats the two commands of case 39 of 019 (finding 2).
- **The frozen rows** of 012, 110, 112, 113, 230 and 233 get the commit of the acceptance step of 024 for the seven files.
- The three notes of 221, section 12 stay with 022 or 025, as the design says.

## Findings

All P3.

1. **P3. R4 and the first sentence of S2 say more than the type does.** `spec.md`, R4 (“Any other value of the member is an error”) and S2 (“What the schemas admit for the member is what the reader admits”), against 012, F15, 019, V2 and section 4.1 (`LogStopCause` is unchanged). Measured: Y1 with `"log_stop":{"write_failed":null}` reads as `Some(WriteFailed)`, and the schema refuses it. Resolved by wording R4 as V2 of 019 does: an object in the place of the text is not part of the contract. Until then both statements are read with F15 of 012: the sixteen values are the whole list, no test gives an object, the developer writes no reader by hand, and it is no fault of the code.
2. **P3. No case runs the two commands of case 39 of 019.** `test-cases.md`, the coverage row of F2, against 019 design review 2, F9 and its note for later tasks (“it runs the two commands of case 39 in its own cases”). Resolved by one case of kind C with `git cat-file -e main:tasks/300-assembly/spec.md` and the same on `HEAD`, both failing. If one succeeds, the task goes back to design for version 2.
3. **P3. The notes for the clients say what presence means and not what absence means.** `spec.md`, section 14 (152, 153, 161) and T7, against M3, M5 and E2. A client must never call a log complete because the member is absent: before 300 no build sets it, and an attempt without a usable result (reason `lost`) never has it. Resolved by one bullet in section 14 and half a sentence in T7.
4. **P3. Three cases could be sharper.** `test-cases.md`: case 32 examines the text D1 of the specification and no code, so no fault of the code fails it (V2 rests on 28, 36 and 37); case 34 expects “`Some` of two entries” where the two entries are known from the seed; three of the four parts of case 27 read a struct that the test defines.
5. **P3. The sentence on what leaves with the setter is not exact.** `spec.md`, section 2 (“leave as a block and nothing else of this specification changes”) and the head of “The stub” in `test-cases.md`. V1 and V4 have their only cases in 36 and 38, and I2, B1 to B4, unit cases 51 and 52 and half of case 54 go too. It matters only under choice (b) of A7.
6. **P3. Case 39 freezes what the stub does with a seed that no daemon writes.** `spec.md`, B4 and D2, against 151, RS10 and FS2: 151 tags the acceptance of a run that no daemon would write *shown*, checks it by unit cases only and lets a later task of `pero-api` refuse it. The seed of D2 is of that kind, with a member that 151 could not list. B1 to B4 carry none of the tags of 151, FS1. Resolved by tagging the first sentence of B4 *shown* and making case 39 a unit case; R10 stays covered by case 22.
7. **P3. E3 says two things about a result that is found later.** `spec.md`, section 13, E3: “set at no other time and is never changed afterwards”, and then a later task that “records the end of an attempt from a result that it found afterwards”. Resolved in the specification of 200: the member is written in the one write that records the end of the attempt, whichever task makes it, and an attempt already recorded as ended is not written again for it.

## Notes for the next roles

- **Acceptance test author.** The eight lines of section 3 above and no other line of a frozen file. No object as a value of `log_stop` (finding 1). The texts of section 6 can be copied as they stand.
- **Developer.** K1 holds to the letter: outside `step.rs` and the setter, the diff of `crates/` is eight single lines and the import of `LogStopCause` in `stub/runs.rs`. `step.rs` needs no new import. The anchors of T1 to T7 each occur once at 666bd27.
- **Code reviewer.** Finding 1 is the reading of R4. The setter is admitted by section 4 above.

## What was run

All in a scratch copy of main 666bd27 (`git archive`), under `target/dr1-024/` of the worktree, on macOS. No `pero` binary was started by hand.

- `ls -d ~/.pero`: does not exist at the start, after the first full test run, and at the end.
- `cargo check --workspace --all-targets --locked --keep-going`, three rounds: 4 sites, then 11 more, then a clean build with the member and fifteen lines and no setter.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed. The crate `pero` differed from main by four lines `log_stop: None,`.
- `cargo test --workspace --locked --no-fail-fast`, twice: 3 776 passed and 1 failed (case 45); then, with line 3, the setter and the probe, 3 783 passed and none failed.
- `cargo test -p pero-acceptance --test contracts_state` with line 3: 50 passed.
- My probe target, six tests: passed. The probe with the types of main: the old-reader rows of section 2.
- `cargo fmt --all --check`: differences only in my probe file. `cargo clippy --workspace --all-targets --locked -- -D warnings`: exit 0.
- The search of section 9.4 at 666bd27 and on the branches of 117 and 137; the two `git cat-file` commands; `diff -ru` of the scratch copy against main.

**Not run:** `scripts/check.sh` as a whole (the dashboard build was not run); anything on Linux; the edits T1 to T7 on a copy (their anchors were counted); a comparison of the new schemas with those of main keyword by keyword (S1 to S4 and the two shapes of section 10 were checked).

## Leftovers

`target/dr1-024/` in the worktree, 45 MB after `cargo clean` in both scratch workspaces: the archive `ws.tar`, the unpacked sources `ws/` with the probe, `probe-old/`, a copy of the board and the output files. It is ignored by git and goes with the worktree. The designer's `target/design1-024/` was read and not changed.
