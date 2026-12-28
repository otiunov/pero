Verdict: changes requested

# 012-contracts-state: design review 1

Reviewed at commit 4d1b891: `spec.md`, `test-cases.md`, `notes.md` and the entries under `## 012-contracts-state` in `docs/open-questions.md`. Read against `docs/concept.md`, `CLAUDE.md`, the merged specification and code of 010, and, at the request of the main session, the process part of the unreviewed 014 design.

No P0 and no P1 finding. One P2 finding is open: the step state holds the start of a process as a number, and the platform design produces a text that no number of that size can hold. The change is small: one member, four examples, and the statements and cases that name it. Everything else is sound: the nine documents agree with the concept, nothing of a later wave is built, the interface is exact enough to write the tests from, and the test cases cover every behaviour statement, failures included. The task stays inside `src/state/` plus the one manifest line, adds no crate and fits one pull request.

## What was checked

- The designer’s throwaway implementation in `target/design-012` builds on the pinned toolchain, offline, and its 56 tests pass, among them the tests that follow the numbers of the cases of kind A and U in `test-cases.md`.
- My own probes against it, in `target/review-012-1`:
  - F15 is right to keep these out of the contract: a nested struct given as a list (`"started_by":["user","alice"]`, `"trigger":["manual"]`, a process as `[1,2]`) and a plain enum given as an object with one member are read without error. The document itself is strict, as F8 says.
  - `kind` twice is rejected. A name twice in `overridden` is read as one. `format` twice is never read successfully, in either order.
  - The members of an object inside a parameter value are written in key order, so F4 holds for nested values too. That depends on the `preserve_order` feature of `serde_json` staying off: it is off in the lock file today, and `jsonschema` 0.67 and `schemars` 1.2 do not turn it on by default.
  - Floats: see finding 2.
- `Cargo.lock` already lists `serde_json` under `pero-contracts`, so the move of section 3 leaves it unchanged, as the specification says.
- `tests/acceptance/Cargo.toml` already lists what the tests need, and Cargo finds `tests/acceptance/tests/contracts_state/main.rs` without a manifest entry, as it finds the folder of 010.
- Each of A1 to A20 against the concept: none contradicts it. A8 has to change with finding 1.

Not checked again: the exact bytes of E1 to E9 and C1 to C20 by hand. The prototype reads them out of `spec.md` and its tests compare them.

## Findings

### P2

**1. The step state cannot hold the process start that the platform module produces.**
Specification: section 2, S12; section 5.5, `ProcessRef::start`; V6; examples E3, C8, C9 and C20; section 10, note for 014; A8. Concept: “Process tracking” (the daemon records the process start time next to the PID and compares both). `CLAUDE.md`, “Design rules” (the liveness check compares the PID and the process start time; steps survive a daemon restart).

`start` is a `u64`, and the note for 014 says that whatever the platform module returns must convert to one without loss. The 014 design (its D3, PS1 and PS4, and its note for 012) returns an opaque text of 1 to 80 characters, `^[a-z0-9:-]{1,80}$`: on Linux `linux:`, the boot id, `:` and the start in clock ticks; on macOS `macos:` and the start in microseconds. The Linux value holds a boot id of 128 bits, so no `u64` holds it without loss.

I checked the reasons of 014 and they hold. Ticks alone repeat after a reboot, and the run that fires at startup can get a similar process id at a similar tick on every boot, so a dead step could look alive and its run would wait for ever. A UTC time computed from the boot time moves when the system clock is stepped, so a live step would look dead and could be started twice. A hash down to 64 bits would serve equality, but it hides the value from the person or agent who reads the file, and many JSON tools do not read a number above 2^53 exactly.

Which form to use, so that both tasks agree: text. 012 changes; 014 keeps its form.

- `pub start: String`, plain data as S6 says: the start of the process as the platform module gives it, as text; opaque, compared only for equality, on the machine that wrote it. In a file: `"process": {"pid": 4242, "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}`.
- Do not copy the pattern of 014 into the contract. `pero-contracts` cannot use `pero_platform::ProcessStart`, because the dependency goes the other way; the pattern can still change in the review of 014; and a copied rule would then reject valid values. A plain string holds whatever 014 ends with, a decimal number included. 120 and 212 convert with `to_string()` and `parse()`, as the note of 014 says.
- `pid` stays a `u32`. It holds every id that `Pid` of 014 allows (1 to 2 147 483 647). The conversion back can fail for 0 and for larger numbers; that is for 120 and 212 to handle, and worth one sentence in the note.

What has to change with it: S12; A8, in section 11 and in `docs/open-questions.md`; `ProcessRef` in section 5.5, which is then no longer `Copy`, so also the “Derives” list and case 51; V6 and case 22, where the range of `start` goes and a `start` given as a number becomes an error; the four examples; the note for 014 in section 10.

### P3, for the backlog

**2. The exception of F6 depends on which crates are in the build.**
Specification: F6, A11. `CLAUDE.md`, “Technical decisions”, “Dependencies”. A11 says that `serde_json` is built without `float_roundtrip`. `jsonschema` 0.67 of the decided set (010, D7) asks for `serde_json` with that feature, and Cargo unifies features. So from the task that first uses `jsonschema` (201, by the board), the workspace build and the binary read floats exactly, while `cargo test -p pero-contracts` alone does not. Measured with the declared features: of 200 000 values `k × 0.001 + 0.1`, 19 285 came back different after one write and one read, the first being `0.10200000000000001`, read as `0.102`; with the feature, none. No test relies on it either way, so nothing breaks. Resolve: correct the reason in A11. Better: ask the main session whether `pero-contracts` may turn the feature on in the line that K3 lets this task move; then F6 needs no exception and a context file reads back the same in every build.

**3. The note for 011 promises more than holds.**
Specification: section 10, note for 011; S17, F12, A11. Concept: “Parameters, context and variables” (the types are string, number, boolean and a choice from a list). “The JSON does not change” holds for strings and booleans. For a number it holds only if the later type writes it as `serde_json::Number` does: a type that keeps an `f64` writes the `250` of E1 as `250.0`, which a step that reads the context file sees as another type. Also, F12 and case 26 freeze that `null`, lists and objects are read, which no parameter type of the concept has; when the typed value comes, that acceptance test needs a test-change review. Resolve: put the condition on numbers into the note for 011, and say in F12 that the wider values are read only until the workflow types exist.

**4. A run does not record the source root it started with.**
Specification: section 5.4, `RunContext`; section 5.6, `AcceptedWorkflow::source_root`. Concept: “Run folder” (a run finishes on the YAML version it started with), “Spaces and sources” (the source root of an applied workflow), “Process tracking” (after a restart the daemon reads the markers and the folders of those runs). If a workflow is applied again from another clone while a run is in progress, and the daemon restarts, the run folder holds the YAML copy but not the root that its `./` working directories belong to; only the new root is on disk. The concept does not decide which root such a run uses. Resolve: record the question under `## 012-contracts-state` with the assumption taken, either “left to 200 and 221” or an optional `source_root` in `RunContext` now, which costs less than a format version later.

**5. A notification sent by the gate on reload has no run.**
Specification: S14, A9, A20; section 10, note for 222. Concept: “Notifications”, last bullet (a workflow that fails the check on reload sends the space’s default failed notification). `StepState` and `StepResult` need a `run_id`, so these commands cannot be recorded with the types of this task. Resolve: add the case to the list of A20 and to the note for 222, which decides where such a command leaves its trace.

**6. Small gaps in the statements.**
Specification: F7, F9, F13, V5, S3, K4. (a) A name that occurs twice in `overridden` is read as one; F9 and F13 are silent on it. (b) `kind` twice is rejected; V5 does not list it. (c) F7, step 2, says the rest of the document “may hold anything”; it means any JSON, because a document that is not JSON fails in step 1. (d) The pattern of S3 admits positions above 4294967295, such as `always.9999999999`, which K4 rejects; say in one clause that the schema is wider there.

**7. `format` has one valid value and every writer fills it in by hand.**
Specification: section 5.1; F5; S6. A wrong value is found only when `to_json` runs. This is workable. A sentence in the notes for 110, 111 and 120, to write `format: <Type>::FORMAT` and never a literal, keeps the next format version from being missed in one of the writers.

**8. The proposed task 015 does not say where its code lives.**
Specification: section 10, the proposed task. Rules K1, K2 and K4 of the 010 specification. See “The proposed task 015-contracts-log” below. Resolve: one sentence in the proposal on the folder and on the one line in `src/lib.rs`, for the main session to decide.

## Answers for the main session

### The two open questions of the concept

- **The wrapper’s result file (A1, S13).** Sound. The concept asks for “exit code and time”, the build plan lets the wrapper enforce the timeout, and only the wrapper knows that it stopped the command for the timeout, so `stop` belongs in the file. The `attempt` member is needed, not extra: “a result file exists: the step finished” would take the file of an earlier attempt for the result of a retry. Measurements and the “still running” exit code are later waves and are left out. One writer, as the design rule says.
- **The format of state files (A2, S1 to S5).** Sound. JSON and the member `format` were fixed by 010 (D5, A12) and by `CLAUDE.md`, “Serialization” and “Contracts”. Strict reading is that same rule. Checking the version before the content gives a file of a newer Pero the right error, which serves “a newer daemon can read older files”. One version per kind of document is the simplest choice that lets the step result grow without touching the others. The fixed layout costs nothing and helps whoever reads a run folder directly, which the concept allows. The only soft spot is finding 2.

### The values that stay plain

- **Parameter values as JSON values, names as strings.** They can take the type of 011 later without a change of the file format, with the condition of finding 3 for numbers. The reader only gets stricter, for values that no writer produces, so no new format version is needed. The 010 specification allows exactly this (section 9, note for 012).
- **Commands and names as strings.** Yes. A command is a JSON string whatever type 011 gives it. The texts of `CommandList` belong to the state side and are the file format; a type of 011 for hooks and events converts to it in the engine.
- **The process start as an opaque number.** No, as written: finding 1. As text the answer is yes and final: the contract can never use the type of 014, because `pero-platform` depends on `pero-contracts`, so the string stays and 120 and 212 convert.
- `Actor::User::name` and the workflow version are a string and a number in JSON whatever 140 and 221 decide.

### The three additions beyond the board line

- **A9, step state for hook and notification commands.** Follows from the concept; keep it here. Hooks “are ordinary steps”, every hook and every notification event is a list of commands, and every step runs through the wrapper, which writes a result. Such a command has no id in the YAML, so a key of list and position is the simplest one, and a step id cannot hold a dot. Without it, 202 would start with a contracts change.
- **A14, cancel and resume requests in the run state.** Follows from the concept; keep it. The list of run statuses has no “being cancelled”, a stop can take a minute, and after a restart the daemon reads only the markers and the folders of those runs, so the run folder must say that a cancel was accepted. Resume is “on the caller’s responsibility”, which means nothing unless the caller is recorded. The list can also let the engine tell, after a restart, how often the run entered needs attention, which decides whether the failure hook is still due.
- **A18, `through` and `source_file`.** Keep both. `source_file` is needed: in a folder-managed space the name of a workflow is inside the file, so for a file that no longer parses the daemon can only know which workflow it was from the recorded path. Without it, “the file is broken, keep the last valid version” and “the file is gone, the workflow is deleted” look the same after a restart. `through` can mostly be derived from the management mode of the space and from who accepted, but the concept names the two ways itself, the built-in definition is a third, the audit event uses it, and it costs one word per record.

### The shared line in `Cargo.toml`

Sound. Rule K3 allows exactly this move, two branches that make the same edit merge without a conflict, and `Cargo.lock` does not change.

### The proposed task 015-contracts-log

Sound, and its dependencies are right. The wrapper writes the log and the state store reads it, both depend on the contracts only (build plan, step 1), so the format of a line is a contract and neither 112 nor 121 can own it. It needs `Timestamp` from 010 and nothing from 012. It is not a state file in the sense of this task, and 012 is large enough without it.

Three things to settle when the task is placed:

- Where the code lives. Rules K1 to K4 of 010 give folders to 011, 012 and 013 only, and `src/lib.rs` is a base file that later tasks do not edit. Either 015 owns a new folder and the one `pub mod` line in `src/lib.rs`, which the board row must then allow, or its code goes under `src/state/` after 012 is merged, and 015 then depends on 012 as well.
- Whether 013 depends on it. If the answers of the log commands carry lines with their parts, 015 comes before 013; if they carry the lines as text, it does not.
- What a position is for “following from a position”. The wrapper drops the middle of a log that passes the cap, so a position that is a plain offset can move. 015 or 013 should say which task defines it.

## Scratch files

My probes are the package `target/review-012-1/` in this worktree: `Cargo.toml`, `Cargo.lock`, `src/lib.rs` and `tests/probe.rs`. `target/` is ignored by git. The build output of that package and of `target/design-012/` was removed with `cargo clean` inside each folder. Nothing is left that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with both folders.
