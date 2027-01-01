# 201-engine-retries-check: notes

## Design, iteration 1

### What the design started from

- Main `630e6e6`, which holds the merged task 200. No product code and no test was written or changed.
- Read: the concept (steps, reliability, process tracking, logs, state files, resources, the build plan, the YAML draft); `CLAUDE.md`; `tasks/200-engine-core/` in full, above all section 8 of its specification, with its design reviews and code reviews; the code of `crates/pero-engine/src/`; the frozen targets `engine_core` and `engine_core_real` with both support files; the contracts for `Retries`, `StepSettings`, `ResultCheck`, `StepState`, `Attempt`, `FailureReason`, `StepResult`, `Duration`, `Timestamp` and the clocks; `pero-platform` (`open_walked`, `open_regular`, `WalkError`); `pero-state` (`step_result`, the files of an attempt); the note that 220 left for this task and its rules S1 and S3; the notes of 011, 012, 016, 110, 112, 113, 120, 137 and 151 that name 201.
- No frozen line of 200 must change. No workflow of the frozen targets has `retries` or `check`, none of their tests reads a sleep of the clock, and the stand-ins serve a second launch of the same step as they are: the launcher keys an open attempt by run and step and frees the place when the attempt ends; the store fails “the next write of this name”; the gate records every request.
- No contract task is needed. Every member that this task writes exists: `StepStatus::WaitingForRetry`, `StepState::retry_at`, `FailureReason::CheckFailed`, `Attempt::detail`.

### The two scratch crates

Both are in `target/design1-201/`, which git ignores, each with its own build folder. Every command was `cargo run --offline --manifest-path … --target-dir …` on that crate alone; nothing was built in the worktree itself, and no test of the workspace was run.

`proto/`: `jsonschema` 0.67 with default features off and `serde_json` 1.0.157 with `float_roundtrip`, the versions of the lock file of main. What it showed:

- **References.** With the retriever of the library and with a retriever that refuses everything alike: a `$ref` to an `https:`, `http:`, `file:` or `urn:` URL, to `other.json`, to a part that the document does not hold, a `$schema` that the library does not know, and an `$id` with a relative `$ref` all fail when the validator is built, with the kind `Referencing`. A `$ref` to a part or an `$anchor` of the same document builds. `true`, `false`, `{}`, and documents with `$schema` of the drafts 4, 7 and 2020-12 build.
- **Found while the test cases were written:** a `$ref` to the URL of a meta-schema that the library carries (`https://json-schema.org/draft/2020-12/schema`, `http://json-schema.org/draft-07/schema#`) builds and judges, without a call of the retriever. The `schema_path()` of a mismatch below it is a place in that meta-schema (`/properties/type/anyOf`). The specification says so in CR7, point 5, and K8.
- **Documents that are no schema** fail at the build with another kind, and `instance_path()` is the place in the schema document: the empty text for `5`, `"text"`, `null` and `[]`; `/type`, `/pattern`, `/properties/rows/minimum` for a keyword with a wrong value.
- **Schemas that refer to themselves** (`{"$ref":"#"}`, through `allOf`, `not`, `anyOf`, `if`, two definitions that name each other, `$dynamicRef`) build and judge in microseconds.
- **The texts of an error.** `Display` quotes values of the result (`"hunter2-not-real" is not of type "object"`). The masked form hides values and still shows member names (`Additional properties are not allowed ('hunter2-not-real' was unexpected)`). `schema_path()` is the place of the keyword in the schema, without the `$ref` steps: `/required`, `/additionalProperties`, `/$defs/row/properties/id/type`. So the `detail` takes the place of the keyword and no text of the library.
- **The pairs of schema and result that the test cases name** were run through the steps of CR6 to CR8, and the tables of the cases 26, 27, 33 and 37 to 48 hold what came out. A few rows were not run letter for letter: they differ from a pair that was run only in a text inside the result (`x` where the run had `tok-201-not-real`, and the other way round), in the type that a schema asks for (`array` in the cases 31 and 49, where the run had `object`), or in the file that a `file:` URL names.
- **`serde_json`.** An empty text is `Eof` at line 1, column 0; a text that is cut is `Eof`; text after the document, a byte order mark, bytes that are no UTF-8, `1e999` and 200 open arrays are `Syntax`, the last at column 128; of a member that is named twice the last is kept; a whole number of 30 digits reads as a floating-point number; a line feed after the document is accepted.
- **Time.** An ordinary check takes microseconds. Nested `anyOf` with the same reference twice doubles the time of `validate` per level for a result that does not match: 2.9 ms at 12 levels, 45 ms at 16, 0.86 s at 20. `is_valid` stays at microseconds, but gives no place of the fault. A pattern that backtracks, `^(a+)+$` on 40 letters, took 0.9 ms with the default pattern engine; the other engine of the library refuses look-arounds, so the default stays.
- **Depth.** A result nested 127 levels is judged on a stack of 2 MiB; a schema nested 120 levels builds on it.
- **Memory, resident, macOS on Apple silicon.** A process that does nothing: 2.1 MiB. After one small check: 5.9 MiB, and about 3.4 MiB of that stay for the life of the process. A result of 256 KiB: about 3 MiB more for the parsed value; 1 MiB: about 11 MiB; 8 MiB: about 86 MiB. So the bound of 262 144 bytes.
- **Size of the program, release build, not stripped:** 570 880 bytes with `serde_json` alone, 8 781 312 bytes with the smallest check.
- **The delay.** `checked_pow` and `checked_mul` answer at once for every input; the table of DL2 is what came out, except that the prototype answered `u64::MAX` for a delay of zero with a power that does not fit, which the specification defines as zero.

`texts/`: path dependencies on `pero-contracts`, `pero-platform` and `pero-workflow` of the worktree. What it showed:

- Every workflow text of `test-cases.md` passes `pero_workflow::check_bytes`, with the attempts, the delay and the multiplier that the cases expect, the text of case 14 with its own `defaults` included.
- `213503982334601d` is the largest delay in days that reads, 18 446 744 073 709 526 400 s, and T0 plus it, saturating, is `9998-12-31T23:59:59.999Z`.
- `open_walked`: nothing at the path and a link to nothing are `cannot walk the path <path>: No such file or directory (os error 2)`; a folder, and a link to a folder, are `<path> is a folder, not a regular file`; a link to a file opens; a link on the way opens, with a relative and with an absolute target; the names `...` and `a..b.json` open; a path that does not start with `/` is refused.

### How the open points were decided

The specification has the decisions in section 2, each with its source, and the assumptions in section 14; `docs/open-questions.md` has them with the choices, under `## 201-engine-retries-check`. Three that took the longest:

- **One write, not two.** The board says “the retry decision after the end write”. Two writes would put a step on disk as `failed` that is going to run again, for every reader of the state and for a daemon that dies between them. The decision is taken after the end is known and written with it (D1, section 12).
- **The engine checks, not the wrapper.** The concept and three earlier specifications put the check in the engine. The cost of the schema library in the daemon was measured and is in K2, and the other choices are laid before the person (A9).
- **`open_walked`, not `open_regular`.** The note of 220 names `open_regular`, which 135 had then. Since 028 the product opens a path that may run through a deploy link with `open_walked`, which itself ends in `open_regular` with a refused last link, and `LastLink::Follow` has no caller left in the product (D14).

### What is not verified

Section 15 of the specification has the list. In short: nothing was built into the engine; the new targets were not compiled; nothing ran on Linux; the lightness budget with `jsonschema` in the binary is first measured by 300.

### The test cases

80 cases: 52 acceptance in-process (36 through the engine, 16 on the three functions), 4 acceptance with a real wrapper, 9 unit, 8 reading, 7 command.

### The findings of 200 that were open in code this task changes

- Taken, as unit cases 60 and 61: the result of an attempt is read once (code review 1, point 6); the twin of the third test of `halted.rs` for a broken run (code review 2, finding 1), with the comment that finding 2 asks for.
- Left: an attempt whose `process` write is refused (code review 1, point 4), which this task does not touch; a unit test that waits for an event that never comes (point 9), which would need a watchdog on real time inside the crate.

### Leftovers

Nothing was removed with `rm`. Both build folders of the scratch crates were cleared with `cargo clean`.

- `target/design1-201/` in the worktree: the sources of the two scratch crates, their lock files and the output files of the runs. Ignored by git.
- One empty folder named `opens201.49bMx0` in the temporary folder of the session, outside the repository, made by mistake and never used; the hand-back names its path.

## Design review, iteration 1

The findings are in `design-review-1.md`.

### Leftovers

Nothing was removed with `rm`. Both build folders of the review's scratch builds were cleared with `cargo clean`.

- `target/dr1-201/` in the worktree, ignored by git: `proto/` (the sources and the lock file of the measurement crate), `ws/` (a scratch copy of the tracked tree with the prototype of point 2 of the review in `crates/pero-engine/` and `tests/acceptance/tests/engine_retries/main.rs`) and five small output files.

## Design, iteration 2

### What it did

- It follows `design-review-1.md` (`Verdict: changes requested`) and the split that the review made and the board now has: 201 keeps retries, and the result check is the task `205-engine-result-check`.
- `spec.md` and `test-cases.md` are cut to retries. Everything of the result check was moved, unchanged, into the new file `for-205.md`, which names F1 and F2 at its top and says what 201 leaves for 205.
- `docs/open-questions.md`, section `## 201-engine-retries-check`: the entries of the check left for `for-205.md`; A1, A7 and A16 were reworded; A19 is new.
- No statement of the retry half changed its meaning. No scratch build was made: the iteration adds no claim that a build would prove. The moved text was compared line by line with iteration 1 (`git show 9c01fc1:…` into a scratch file, then one `grep` of whole lines): every statement, row, case and entry in part 5 of `for-205.md` is a line of the old files. Three things were read: `crates/pero-platform/src/clock.rs` for F10, the code of `crates/pero-engine/src/` for what the merged engine does with a `check` (nothing), and the manifest of the reviewer's prototype, which differs from main by the two crates of the check and by nothing else.

### Answers to the findings of design review 1

- **F1 (P0).** Not resolved in this task, by the split: the check left 201, which has no code of a check and no `jsonschema` (NC1, NC2, D23), and `for-205.md` names F1 at its top with the two ways that the review gives.
- **F2 (P2).** The same: it left with the check. `for-205.md`, part 1, has what the review asks to be restated: the cost with both files measured, a bound for the schema file, and how many checks may be at their peak together.
- **F3.** CK6 left with the check; `for-205.md`, part 2, says that it needs a case. In what stayed, DS3 and DS4 had no case either: the reading cases 34 and 35 hold them now.
- **F4.** D12 and A14 left with the check, and `for-205.md` marks A14 for the person. RT2 keeps `check_failed`, so A1, which is for the person, and K12 now name the consequence, and the entry A1 of `docs/open-questions.md` has the choice (d).
- **F5.** A7 stays, because the output folder is kept by WT5. K6 and A7 carry the sentence that the review asks for, in the example of the concept, and the entry A7 of `docs/open-questions.md` has the choice (c). Case 30 moved to `for-205.md`.
- **F6.** Section 7 has two lists: CN1, CN2 and CN7 bind 204; CN3, CN4 and CN6 are proposals to it. D21 and A16 say the same. CN5, which the review lists among the binding ones, is about a check that runs: it went to `for-205.md`.
- **F7.** `CheckError::Unfinished` left with the check; `for-205.md`, part 2, lists the finding.
- **F8.** A note only: K5 quotes the comment of `StepState::invocation` and names the contracts backlog. No member changes.
- **F9.** It left with the check; `for-205.md`, part 2, lists the last row of case 44 and the second sentence of TH8.
- **F10.** U5 is closed by reading: the sleep of the system clock sets a timer for the time that is left, but for no more than `SystemClock::MAX_TIMER_WAIT`, 30 s, and then reads the time again. K4 says so.

### What changed in the statements

The ids of what stayed are those of iteration 1.

- Letter for letter as in iteration 1, checked by comparing the lines of the two versions: RT1, RT3 to RT9, DL1 to DL3, WT1 to WT9, HL1 to HL4, GT1 to GT3, LG1, DS2, DS4, TH1, TH2, TH5 to TH7, TH9, TH10, CN1, CN2, CN6, K3, K10, K11, A2 to A6, A8, A15, and the bodies of the cases 1 to 24 except the one sentence added to case 6.
- Reworded without a new meaning for retries: RT2 (a sentence on why `check_failed` is in the list before anything writes it); DL4 (it names the time between the end of an attempt and its write, where it named the check); LG2 and DS3 (without their sentence on the check); FR1 (the task adds no reason); DS1 (200 Y3 holds unchanged: two places, and no `check` is read); TH3 and TH4 (the two notes of the review for the acceptance test author); TH8 (its first sentence only); CN3, CN4 and CN7 (as the two lists of section 7 need them; CN3 and CN4 are proposals now); D21 and A16 (the same split); D1, D2, D6 and D20 (a source added); K4 (F10), K5 (F8), K6 and A7 (F5), K12 and A1 (F4); U3 (without its sentence on the check).
- Gone to `for-205.md`: D10 to D19, CK1 to CK7, CR1 to CR12, FR2, DS5, CN5, K1, K2, K7 to K9, A9 to A14, A17, A18, U4, U6, U7, and the sections 4.3, 5.5 and 5.6 as they were.
- New: D22, D23, NC1, NC2, TH11, K13, A19, U8, and the paragraph “205” of section 8.
- Closed: U1 and U2, by the build of the review; U5, by F10.

### The case numbers

46 cases: 25 acceptance in-process (24 through the engine and one on `retry_delay`), 2 acceptance with a real wrapper, 6 unit, 5 reading, 8 command.

| Iteration 1 | Now |
| --- | --- |
| 1 to 24 | 1 to 24, unchanged; case 6 got one sentence on `check_failed` |
| 25 to 51 | `for-205.md` |
| 52 | 25 |
| 53 | 26 |
| 54, 55 | `for-205.md` |
| 56 | 27 |
| 57 | 28 |
| 58, 59 | `for-205.md` |
| 60 | 29, without its two rows on the check; the old text is in `for-205.md` |
| 61 | 30 |
| 62 | 31, without its part on the check |
| 63 | 32 |
| 64, 65 | `for-205.md` |
| none | 33, new: a step with a `check` is not checked (NC1, NC2) |
| 66 | `for-205.md`; what it said of the file system is in 38 |
| 67 | 34, with DS3 |
| 68, 69 | `for-205.md` |
| 70 | 35, with D23 and DS4 |
| 71 | 36, without its part on `spawn_blocking`, which is in `for-205.md` |
| 72 | 37 |
| 73 | `for-205.md` |
| none | 38, new: no `check` is read, and nothing writes `check_failed` |
| 74, 75, 76 | 39, 40, 41 |
| 77 | 42, written anew: the task adds no dependency; the old text is in `for-205.md` |
| 78, 79, 80 | 43, 44, 45 |
| none | 46, new: no workflow text of the two targets has a `check`, a hook, `notify` or `safe_to_restart` (TH11) |

Two more changes to the command cases: 41, 42 and 44 compare with `main...HEAD`, the change of the branch since it left main, because main has moved since the branch was cut; and 44 no longer lists `Cargo.lock`.

### For the acceptance test author

From design review 1, point 2, which built a target of this form; neither is a finding.

- A new target takes the frozen support file of 200 in with `#[path = "../engine_core/support.rs"]` and `#[allow(dead_code)]` on that `mod` line, with no harness file and no manifest entry. The frozen file does not pass on the trait `pero_contracts::state::StateFile`: the new target imports it for `to_json`.
- “Attempt n of `x` ends” (TH4) is built from public items of that file. Its helpers `end`, `end_with` and `end_bytes` write to the result file of the first launch of a step, so they serve attempt 1 only. For attempt n: take the `StepLaunch` of `x` with `attempt == n` from `launches()`, build the result with `result(x, secs, exit)` and set its `attempt` to n, write it next to `result_file` and rename it onto that path, then call `end_without(x, secs)`, which sets the clock and ends the wait of whichever attempt of `x` is open.
- `launched(x)` waits for the second `x running`, the first launch. A later launch that follows attempts which all came to a launch is the `x running` number 2n, through `seen_times`; where an earlier attempt failed before its launch (the cases 10 to 12) the case text gives the list of events to count from.
- `at_launch(x)` answers for the first launch. What the store held and whether the output folder was there at a later call of the launcher (the cases 1 and 17) is in the members `held` and `output_dir` of the `Start` events of `events()`.
- No workflow of the two targets has a `check`, a hook, `notify` or `safe_to_restart` (TH11): the frozen tests of this task must stand when 205, 202 and 203 are merged.

### For a person

The assumptions of the retry half that change what a user sees: A1 (which reasons are retried; with 205 a failed check too, also for a fault of the schema file), A4 (no largest delay and no largest number of attempts), A6 (a step that waits holds no place of a pool), A7 (the output folder is kept, so a check of 205 can pass on a file of an earlier attempt) and A16 (a cancel drops the wait; that it makes the step `failed` is a proposal to 204).

### Leftovers

Nothing was removed with `rm`. No build was made, so there is no build output.

- `target/design2-201/` in the worktree, ignored by git: two text files. `old-all.md` is the specification, the test cases and the open questions of iteration 1 as `git show` gave them, and `spec-diff.txt` is the list of the lines of the new specification that are not in them. They were used to check that `for-205.md` holds the moved text letter for letter and that the statements listed above did not change.
- What iteration 1 and the review left is listed above and is still there.

## Design review, iteration 2

The findings are in `design-review-2.md`.

### Leftovers

Nothing was removed with `rm`.

- `target/dr2-201/` in the worktree, ignored by git: `ws/` (a scratch copy of the tracked tree at `1826a33` with the retries-only prototype in `crates/pero-engine/src/` and the two prototype targets `tests/acceptance/tests/engine_retries/main.rs` and `tests/acceptance/tests/engine_retries_real/main.rs`), the specification and the test cases of iteration 1 with three diffs, a copy of the board for reading, and eleven small output files. Its one build folder was cleared with `cargo clean`.
- **A correction to the note of iteration 1 above.** It says that both build folders of the review's scratch builds were cleared. A third was left: `target/dr1-201/ws/target`, about 0.8 GiB. The harness builds `pero` for a real-wrapper target with a cargo command of its own, which follows `CARGO_TARGET_DIR` and not the `--target-dir` of the command that started the test, so that build landed in `target/` of the scratch copy. It was found and cleared with `cargo clean` in iteration 2. `target/dr1-201/` now holds sources and five output files only.
- For a later session that runs `engine_core_real` or `engine_retries_real` in a scratch copy: set `CARGO_TARGET_DIR` for the command, and look for `target/` inside the copy afterwards.
