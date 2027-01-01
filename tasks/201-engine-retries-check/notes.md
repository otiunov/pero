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
