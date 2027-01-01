Verdict: changes requested

# Design review 1 of 201-engine-retries-check

Reviewed: `spec.md` and `test-cases.md` of design iteration 1 (commit `9c01fc1`), with `notes.md` and the section `## 201-engine-retries-check` of `docs/open-questions.md`, against `docs/concept.md`, `CLAUDE.md`, `tasks/200-engine-core/spec.md` and its reviews, the merged code of `crates/pero-engine/src/`, the frozen tests of 200, the contracts, `tasks/220-preflight-layers/spec.md`, `tasks/028-platform-link-walk/spec.md` and the specification of 035 on main.

The two halves of the design come out differently.

- **Retries** (5.1 to 5.4, 5.7 to 5.9, sections 6 and 7): sound. A prototype in a scratch copy proves that they fit into 200 without a wider bound and without a new trait method, that the frozen tests of 200 pass unchanged, and that a new target can take the frozen support file in. No P0, P1 or P2 finding is open on this half.
- **The result check** (5.5, 5.6): one P0 and one P2. As designed, one small and ordinary pair of files takes the daemon down.

One P0 and one P2 are open, so the design is not approved.

## Findings

### F1. P0: a result check inside the daemon can end the daemon, with ordinary documents

*Statements:* CR8 (`Validator::validate`), CR7 point 2 (“a schema that refers to itself builds and judges without exhausting the stack”), CK2 and D16 (one blocking task in the process of the daemon), CK4, K1, K2, section 6, first row of the second table. *Against:* `CLAUDE.md`, design rule on the lightness budget (30 MB, one daemon for every run); concept, “Reliability” (“If the check fails, the step counts as failed”: a result that does not match must cost a step, not the daemon).

Measured with `jsonschema` 0.67.0, built as the specification says (`options().with_retriever(refuse).build`), release build, on a thread with a stack of 2 MiB. That is the stack of a Tokio blocking thread: Tokio 1.55.1 gives 2 MiB by default, and `crates/pero/src/main.rs` sets no other size.

| Schema | Result | Call | Outcome |
| --- | --- | --- | --- |
| A tree, 450 bytes, written below | A chain of 12 nodes whose innermost has a wrong kind, 264 bytes | `validate` | 17 ms, 27 MiB of heap |
| The same | A chain of 16 nodes, 348 bytes | `validate` | 1.84 s, 489 MiB of heap |
| The same | The same | `is_valid` | 11 µs |
| The shape of K1 with 20 levels, 1 647 bytes | `1` | `validate` | 1.09 s, 1.27 GiB of heap (16 levels: 75 MiB) |
| A ring: 64 definitions, each `{"allOf":[{"$ref": the next}]}`, and one more, `{"type":"array","items":{"$ref": the first}}`; 2 689 bytes | 127 nested empty arrays, 254 bytes, which match | `validate` | Stack overflow: the process is aborted. It passes on a stack of 8 MiB, and `is_valid` passes on 2 MiB |
| A chain of 7 000 such definitions that ends in `{"type":"string"}`, 259 048 bytes, inside `MAX_CHECK_BYTES` | `"x"`, which matches | `validate` | Stack overflow: the process is aborted. `is_valid` passes |
| 400 levels, each naming the next twice under `allOf` with `unevaluatedProperties: false`, 45 330 bytes | none | the build alone | Stack overflow: the process is aborted. 150 levels (16 830 bytes) build in 40 ms with 33 MiB of heap |

The tree schema is not written to hurt. A node is one of two kinds, and either kind may hold a child:

```json
{"$ref":"#/$defs/node","$defs":{
  "node":{"anyOf":[{"$ref":"#/$defs/a"},{"$ref":"#/$defs/b"}]},
  "a":{"type":"object","required":["kind"],"properties":{"kind":{"const":"a"},"child":{"$ref":"#/$defs/node"}}},
  "b":{"type":"object","required":["kind"],"properties":{"kind":{"const":"b"},"child":{"$ref":"#/$defs/node"}}}}}
```

The result is `{"kind":"a","child":{"kind":"a","child": … {"kind":"c"}}}`. From 12 to 16 nodes the memory of `validate` about doubles with every node and its time about triples: for a failed `anyOf` the library builds the errors of every branch, and every branch descends into the child again. A chain of 20 nodes would need several GiB. This is the case the concept names for the check: a result that is wrong.

What is wrong in the specification:

1. CR8 judges with `validate`. For a result that does not match, its memory and time have no bound that the size of the two files gives, and the memory gives out before the time does. For a result that matches, its depth on the stack has none either (the ring and the chain). K1 names only the time (“0.86 s … twice that for every level more”) and says “such a schema holds its own run and one blocking thread; other runs go on”. That is not so: the process runs out of memory, and every run of the daemon with it. K2 (“about 3 MiB for its time”) is off by orders of magnitude for a result that does not match.
2. CR7 point 2 is refuted by the ring above: a schema that refers to itself through 64 definitions exhausts the stack of a blocking thread with a result of 254 bytes. `MAX_CHECK_BYTES` does not help: the ring is 2 689 bytes.
3. CK4 suggests a containment that is not there. `CheckError::Unfinished` is what a panic of the blocking task gives. A stack overflow and an exhausted memory are no panics: the process is aborted or killed, and nothing is written.
4. Section 6, first row: after such an end the attempt is open with its result on disk, and the row has a later daemon make the same check again “from what is on disk”. With 203 the daemon would end again at every start, for as long as the two files lie there.

What would resolve it. The specification has to say where a check is contained, and carry a case that a check with `validate` in the daemon cannot pass. Two ways; the choice is the designer's, and the second needs the board.

- **Decide with `Validator::is_valid`, and call neither `validate` nor `iter_errors`, `evaluate` or `apply` in the daemon.** In every shape I ran, `is_valid` stayed bounded: the tree above (11 µs); 2 000 levels that name the next twice under `anyOf`, under `oneOf` with `not`, under `if`/`then`/`else` and through `$dynamicRef` (0.8 to 2.2 ms each); a ring of 5 500 definitions against 127 nested arrays (9.4 ms, on 2 MiB). That is measured, not proven. The price is the keyword in `detail`: D19, A13, K8, `CheckError::Mismatch::keyword`, and the cases 26, 29, 31 to 33, 36, 37, 44 to 48, 50 and 54 change. The build stays unbounded for a schema that is written to hurt (last row of the table); that would be a known limit, and it needs the person's word.
- **A process of its own for the check, with a time limit**: the wrapper of the attempt, or a short-lived `pero` process. It holds for every row of the table, it answers K1 and A17, and it takes the memory of K2 out of the daemon. It cannot be done inside `pero-engine`: see “For the board”.

The ring is such a case, and it cannot harm the test machine: with `validate` the test program is aborted, with `is_valid` the answer is `Ok(())`. The tree is not: a check with `validate` passes it, slowly, so it belongs in a reading case (no call other than `is_valid` judges a result) and, if it is also run, with no more than 16 nodes. All of this was measured in release builds; the tests run a debug build, where the stack gives out sooner.

### F2. P2: the cost of a check is measured for the result only, and the bound of the schema file rests on it

*Statements:* D15 (“the parsed result took about eleven times its size”), D17, CR10, K2, A9, A10, U4. *Against:* `CLAUDE.md`, lightness budget, and “The lightness budget is the first criterion”.

Measured with an allocator that counts live bytes, in addition to the resident size that `notes.md` reports:

| What | Measured |
| --- | --- |
| Live heap that stays after the first check of a process | 224 KiB |
| Live heap that 15 000 further checks with different schemas add, on one thread, on a second thread, and on a thread each | 0 bytes |
| Resident size: a process that does nothing, after the first check, after a check in each of the five drafts | 2.1 MiB, 5.4 MiB, 6.5 MiB |
| Heap at the peak of one check, by the result: 6 000 small objects in 234 KiB; 87 000 empty arrays in 256 KiB; members `"kN":1` in 256 KiB | 5.1 MiB; 4.3 MiB; 2.8 MiB |
| Heap at the peak of one check, by a schema of 256 KiB: one object with plain members; many small definitions, each used once; a chain of references | 8.6 MiB; 13.1 MiB; 29.9 MiB |

So D17 and CR10 hold: nothing is kept from one check to the next, and no cache of the library grows. What stays once is small in live bytes; the 3.4 MiB of K2 are mostly pages of the library's code and heap that was freed, and they become about 4.4 MiB once schemas of all five drafts were seen (the library keeps one validator of the meta-schema per draft, and one schema can name several drafts).

What is wrong: K2 gives one number for “a check of a result of 256 KiB” and none for the schema. An ordinary schema of 256 KiB costs 9 to 13 MiB at the peak of every check, two to four times what a result costs, and a third or more of the whole budget of the daemon. D15 sets the same bound for both files from the measurement of one. And nothing says how many checks can be at their peak together: every run that ends a checked attempt has its own blocking task.

What would resolve it: K2 restated with both files measured, in live bytes and in resident size; a bound for the schema file that follows from it, or the reason why 256 KiB is needed; and either a statement that one engine makes one check at a time, or the reason why the peaks may add up. If F1 is resolved with a process of its own, this finding becomes a statement about that process.

### P3, for the backlog

- **F3.** CK6 (“from the read of the result to the write of 200 E6 the engine does nothing else for the run”) has no case in `test-cases.md`; every other statement of section 5 has one. A reading case is enough. *Rule:* role checklist, “the test cases cover every behaviour statement”.
- **F4.** A14 (D12, K12): a fault of the schema file, which no rerun of the command can heal, makes the step wait and run its command again, although the command succeeded. The rule is simple and the concept allows it (“If the check fails, the step counts as failed”), but it changes what a user sees: a command with side effects runs `attempts` times because of a typo in a schema. A14 should carry “For the person”.
- **F5.** A7, K6, case 30: allowed by the letter of the concept (“the file exists and matches a schema”), recorded and marked for the person. K6 should name the consequence in the concept's own example: attempt 1 writes a good result file and then fails; attempt 2 is the agent that “exits with code zero after doing nonsense” and writes nothing; the check passes on the file of attempt 1, and the step is `success`. With that sentence the person decides knowingly.
- **F6.** Section 7: 200 C11 asks this task to say how C2 and C3 apply to the wait it adds. CN1, CN2, CN5 and CN7 are that. CN3, CN4 and CN6 decide what 204 writes (`failed` for a waiting step, and the cancel request as an input of the decision); they are sensible, but they are 204's to confirm, and the section should call them proposals. A16 is rightly marked for the person.
- **F7.** `CheckError::Unfinished` is a variant of the error of `check_result` that `check_result` never returns (4.3, CK4). An answer of the engine that is not a `CheckError`, or a fixed `detail` text as `DETAIL_NO_RESULT` is one, would keep the type to what its function can answer (`CLAUDE.md`, “Errors”).
- **F8.** K5, WT4: after a start failure of a later attempt before its launch, `StepState::invocation` is that of an earlier attempt, while its contract comment reads “What the latest attempt was started with”. Recorded as a known limit; the comment of the contract is the place to say it. See “For the board”.
- **F9.** Case 44, last row, pins a place inside a meta-schema of the library (`/properties/type/anyOf`), and TH8 exists because the first error of the library depends on an order that the library does not promise. Both bind frozen tests to internals of a dependency. With the first way of F1 both fall away.
- **F10.** U5 can be closed by reading: `SystemClock::sleep_until` in `crates/pero-platform/src/clock.rs` waits for the time that is left, but for no more than `MAX_TIMER_WAIT` (30 s), and then reads the time again, so a sleep until `Timestamp::MAX` (K4) sets no timer that far.

## The ten points

1. **One write or two: one write is right, and allowed.** 200 section 8, “201”: “where this task makes a failed attempt a failed step, 201 may make the step `waiting_for_retry`”, which is the status of that write and not a second write. 200 E6: “The engine writes the step state once with all of this”. The contract: `StepStatus::Failed` is “The step failed and has no attempt left”, so a first write with `failed` for a step that is retried would put a false document on disk, for every reader and for a daemon that dies between the two writes. 200 N1 and CN3 are keyed to the write of `failed`; with two writes they would have to tell the two apart. 200 T3 and Z1 hold with either form. No frozen test forbids it, and that is proven, not reasoned: the 72 cases of `engine_core`, the 8 of `engine_core_real` and the 44 unit tests of `pero-engine` pass against a prototype that takes the decision in the one write. The reason of section 12 is sound. The wording of the board row should follow (“For the board”).
2. **200 section 8 and the frozen stand-ins: proven by building.** In a scratch copy of the tracked tree I added to `run.rs`: the decision of RT4 inside the write of the end, the wait as a droppable request of the pending set around `Clock::sleep_until(retry_at)`, the request of a due retry in the order of the file, `retry_at` cleared at 200 A5, and the check as one `spawn_blocking` call between 200 E2 and E3; and `jsonschema` and `pero-platform` as dependencies of `pero-engine`. No type parameter, bound, trait or member of 200 changed. The frozen targets pass as above. A new target `tests/acceptance/tests/engine_retries/main.rs` took `../engine_core/support.rs` in with `#[path]` and `#[allow(dead_code)]`, with no harness file and no manifest entry, and ten tests written from the texts of the cases 1, 2, 3, 4, 15 (both forms), 18, 20, 22, 25 and 26 all passed the first time the target ran. Two notes for the acceptance test author, neither a finding: the frozen file does not pass on the trait `pero_contracts::state::StateFile`, so the new target imports it for `to_json`; and “attempt n ends” (TH4) is the public `launches()` for the result file of the n-th launch, one rename, and the public `end_without`, which ends any attempt. U1 and U2 of the specification are closed by this.
3. **A restart in the middle of a wait: holds.** The attempt count, the end and `retry_at` are in one document; the next number comes from the state; the wait is until a recorded moment. Before 203 nothing reads the state after a restart: the run keeps its marker and is not driven, as every run of 200 until 203 and 212, and the specification says so. Section 8, “203”, with the second table of section 6, gives 203 what it needs. The one row that does not hold is the first, by F1.
4. **The check and the lightness budget.** “Nothing kept between checks” is true (F2, first two rows). There is no cheaper use inside the library: the switch that skips the check of the schema against its meta-schema, `without_schema_validation`, is private to the crate. The designer's measurement is sound as far as it goes, and it stops too early: the resident size only, one draft, the result side only, and for K1 the time without the memory. `spawn_blocking` is the right place for reading two files and judging off the thread of the runtime, and 200 W1 has the same form; but it gives neither a limit nor a containment, a blocking task cannot be ended, and its 2 MiB stack is the one that overflows. A17 is a finding as the design stands, as a part of F1: with `validate` neither time nor memory is bounded, for ordinary documents. With `is_valid` alone I found no slow shape, and A17 can then stand as an assumption for the person. The simple bound is `is_valid`; the bound that holds for every schema is a process with a deadline.
5. **Security and secrets.** The retriever: verified. With the refusing retriever a `$ref` to `https://example.invalid/…`, `file:///…`, `other.json`, `../other.json`, `/etc/hosts` and an unknown `$schema` are refused with the kind `Referencing`, and nothing is opened. The library answers by itself, without the retriever, only documents that it carries: the meta-schemas of the drafts 4, 6, 7, 2019-09 and 2020-12 and their vocabulary documents, 19 in `referencing` 0.67.0. I tried ten of them, the four of 2020-12 `meta/core`, `meta/applicator`, `meta/validation` and `meta/format-annotation` among them; `https://json-schema.org/draft/next/schema` and the OpenAPI dialects are refused. U6 is narrowed by this. `open_walked` against `open_regular`: D14 is right. It is the function that 028 added for a path through a link that a deploy replaces, it answers with the old file, the new file or a named refusal (`WalkError::Changed`), and 035 on main changes no answer of it. Following links for the result file gives a step nothing it does not have: the step runs as the user of the daemon. `detail`: as designed it holds no byte of the result (CR9, cases 33 and 47), and `error_line` replaces control characters. The size bound is right for the result; for the schema see F2.
6. **A1 agrees with the concept**, which names no reason that retries leave out; `lost` stays with `safe_to_restart` (concept, “Process tracking”), and `stopped` is a cancel. A14 is F4. A7 is allowed by the letter and is a question for the person: F5.
7. **A6 agrees with the concept** (“extra steps wait in a queue”: a step that does not run holds no place) and with design review 1 of 200. That a retry queues again, and can start later than `retry_at`, is K11.
8. **What other tasks are told.** 202, 203, 211, 210 and 212 can build on section 8. 204: F6. 300: see “For the board”.
9. **Size.** By volume it fits one pull request: it is smaller than 200. I hold that the split is needed now all the same, for another reason: F1 cannot be resolved inside this task without either giving up a part of what the check reports or reaching into other crates, and the retry half, which 202 to 204 wait for, is ready. See “For the board”.
10. **Test cases.** For the retry half: every statement has a case except CK6 (F3); each case names something a wrong engine gets wrong; the acceptance cases use the public interface only; no case waits for real time or depends on a permission; the numbers and kinds add up (52 + 4 + 9 + 8 + 7 = 80). I recomputed the moments of the cases 1, 2, 4 to 6, 9 to 12, 14 to 16, 18 to 24 and the sizes and columns of 41, 42, 48 and 52, and found no contradiction of the kind of the cases 37 and 38 of 200. `ManualClock::pending_sleeps`, `next_deadline` and `wait_for_pending` exist and count as TH5 expects, and the sandbox can move its clock file for case 56. The cases of the check stand or fall with F1.

## Also checked

- The assumptions A1 to A18 are in `docs/open-questions.md` under `## 201-engine-retries-check`, each with its choice, and none contradicts the concept. F4 asks for one more mark “For the person”.
- Nothing of the second or third wave is built: no `when`, no start and poll steps, no measurements.
- The task stays inside `pero-engine` and the two new test folders. Both new dependencies are in `[workspace.dependencies]`; `jsonschema` is the crate that `CLAUDE.md`, “JSON Schema”, names for this check, with its default features off, and `tests/acceptance` has it already, so the lock file gets no new package.
- Main has moved by 159 and 035 since the branch was cut. Neither touches `crates/pero-engine`, and 035 says of `open_walked` that no answer of it changes.
- D20 holds as written: the prototype of point 2 needed no member in `StepLaunch` and no variant in an error enum of 200.

## For the board

- **201 goes back to design, iteration 2.**
- **Split now.** 201 keeps retries: 5.1 to 5.4, 5.7 to 5.9, sections 6 and 7 without their statements on the check, and the cases that need no check. `check_failed` stays in the list of the retried reasons (RT2), so that the task of the check changes no decision. A new row **`205-engine-result-check`**, crate `pero-engine`, depends on 201, and 300 depends on it: 5.5, 5.6, the cases of the check, and the two dependencies `jsonschema` and `pero-platform`, with F1 and F2 to resolve in its design. This is the cut that section 11 of the specification names. The chain 201 → 202 → 203 → 204 does not wait for 205.
- **If the design of 205 chooses a process of its own**, it needs tasks outside `pero-engine`: where the verdict is recorded (contracts), and who judges (`pero-wrapper`, or a command of `crates/pero`). They are opened when that design asks for them, not by this review.
- **Row 201, wording:** “the retry decision in the write that records the end of the attempt (one write)”, in the place of “after the end write”.
- **Row 203:** as section 11 of the specification lists, and: a check that is made for an open attempt after a restart is contained as 205 decides (F1, point 4).
- **Row 204:** CN1, CN2, CN5 and CN7 bind; CN3, CN4 and CN6 are proposals that the design of 204 confirms or changes (F6).
- **Row 300 and the lightness budget tests:** measure the daemon also after one run with a result check, on Linux and on macOS. Measured here, on macOS: about 3.4 MiB of resident size after the first check, about 4.4 MiB once all five drafts were seen.
- **Contracts backlog:** the comment of `StepState::invocation` (F8).
- **Backlog:** F3 to F10.

## For the person

- **Where a result check may run (A9, A13, A17).** In the daemon it can report only that a result does not match, not at which keyword, and a schema that is written to hurt can still end the daemon. In a process of its own it can report the keyword and cannot hurt the daemon, at the price of one more process per checked attempt and of work outside the engine.
- **A7.** The output folder is kept between attempts, so a later attempt that writes nothing can pass the check on the file of an earlier one.
- **A14.** A fault of the schema file runs a command again that succeeded.
- **A1, A4, A6, A16**, as the designer marked them: which reasons are retried; no largest delay and no largest number of attempts; a waiting step holds no place of a pool; a cancel makes a waiting step `failed`.

## What was built and run

All on macOS, in scratch under `target/dr1-201/` of the task worktree, each with a build folder of its own; nothing in the worktree's own files, nothing in the main checkout.

- A scratch crate with `jsonschema` 0.67.0 (default features off) and `serde_json`, release build, with an allocator that counts live bytes: the rows of F1 and F2; the list of point 5; and, as checks that found nothing, `uniqueItems` over 26 000 objects (6 ms), 14 000 `patternProperties` against 14 000 members (9 ms) and a backtracking pattern with a lookahead (2 ms).
- A scratch copy of the tracked tree with the prototype of point 2: `cargo test -p pero-acceptance --test engine_retries` (10 passed), `--test engine_core` (72 passed), `--test engine_core_real` (8 passed), and `cargo test -p pero-engine --lib` (44 passed).
- Not run: anything on Linux; `scripts/check.sh`; the whole acceptance crate; clippy on the prototype.

## Leftovers

`target/dr1-201/` in the task worktree: the sources of the scratch crate, the scratch copy of the tracked tree with the prototype, and five small output files. The build output of both was cleared with `cargo clean`. The folder is ignored by git and can only be removed by hand.
