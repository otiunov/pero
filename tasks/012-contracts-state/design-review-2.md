Verdict: approved

# 012-contracts-state: design review 2

Reviewed at commit 158e0ab: `spec.md`, `test-cases.md`, `notes.md` and the entries under `## 012-contracts-state` in `docs/open-questions.md`, and the whole difference to a27ee60, the commit of design review 1. Read against `docs/concept.md` (“Process tracking”, “State files”), `CLAUDE.md`, the merged specification and code of 010, and the process part of the 014 design, which is still in review (its commit 982d17d: D3, section 5.3, PI1, PS1, PS4, and its note for 012).

No P0, P1 or P2 finding is open. The one P2 finding of review 1 is resolved. Five P3 findings are listed for the backlog: three are carried over from review 1, two are new and are one clause each.

## The findings of review 1

| Finding | Level | State |
| --- | --- | --- |
| 1. The step state cannot hold the process start that the platform module produces | P2 | Resolved. See the next section |
| 2. The exception of F6 depends on which crates are in the build | P3 | Open, for the backlog. The main session decided that this task turns on no feature of a dependency. Finding 1 below |
| 3. The note for 011 promises more than holds | P3 | Resolved in section 10. One clause in `docs/open-questions.md` still says the old thing. Finding 4 below |
| 4. A run does not record the source root it started with | P3 | Resolved: the question and the assumption are recorded, and no member was added |
| 5. A notification sent by the gate on reload has no run | P3 | Open, for the backlog. Finding 2 below |
| 6. Small gaps in the statements, (a) to (d) | P3 | Open, for the backlog. Finding 3 below |
| 7. `format` has one valid value and every writer fills it in by hand | P3 | Resolved by the first note for existing tasks in section 10 |
| 8. The proposed task 015 does not say where its code lives | P3 | Resolved by the decision of the main session: section 10 calls it a proposal and lists what its own design decides |

## Finding 1 of review 1: resolved

`ProcessRef::start` is a `String` and `pid` stays a `u32`. The change is complete and the same in every place: decision S12; the “Derives” list (`ProcessRef` keeps `Hash` and is no longer `Copy`); section 5.5; V6 without the range of `start`; the new V7; the sentence on `properties.start` in S2; the examples E3, C8, C9 and C20; the notes for 014 and for 120 and 212; A8 in section 11 and in `docs/open-questions.md`; the cases 21, 22, 45, 51 and 57 and the coverage table. No example and no case still gives `start` a number as a valid value, and nothing still asks `ProcessRef` to be `Copy`.

Whether it holds whatever 014 produces:

- The contract checks nothing in the text: V7 reads every string, the schema has no `pattern`, `minLength` or `maxLength`, and case 57 reads the Linux form, the macOS form, a plain number as text, the empty string, a text outside the rule of 014 and 1000 characters. So a change of the pattern, of the length limit or of the parts of the text in the review of 014 changes nothing here. The rule of 014 (PS1) is not copied anywhere in `spec.md` or `test-cases.md`.
- `pid` as `u32` is the type of `Pid::new` and `Pid::get` of 014, so 120 and 212 need no cast, and it holds every id from 1 to 2 147 483 647.
- The examples use the Linux form of PS4, and section 7 says that this is an illustration. The acceptance tests will freeze those bytes; they stay valid when the form changes, because the contract takes any text.
- Two places name a detail of 014, and no statement and no test depends on either: the Linux form in the examples, and the range of `Pid` in the note for 120 and 212. Not a finding.
- One outcome of the 014 review would still reach this task: if 014 ended with a UTC timestamp for the start, the rule of `CLAUDE.md`, “Contracts”, on base types would ask for `Timestamp` here. The 014 design gives the reason against it in D3, review 1 checked that reason, and the change would be a contracts task. Nothing to do now.

The statements agree with the concept: “Process tracking” asks that the start of the process is recorded next to the PID and that both are compared, and it does not fix the form.

## What was checked

- The designer’s throwaway implementation in `target/design-012` builds on the pinned toolchain, offline, and its 57 tests pass, 43 of them in `tests/cases.rs`.
- My own probes, in `target/review-012-2`. They read the examples out of `spec.md` with a reader of their own, and check V7 and S2 on a struct written from section 5.5 alone, next to the prototype:
  - V7 and case 57: the six strings are read, kept as they are and written back as the text they were read from. The seven values that are not a string, and a missing `start`, give eight errors.
  - S2 and case 45: `schemars` gives `properties.start` `"type": "string"` and a `description`, and none of `pattern`, `minLength` and `maxLength`; `required` is `pid` and `start`.
  - E3 is read and written back to the same bytes, with the member on the line `        "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"`. C8, C9 and C20 are read and written back to the same line. Every start in the four examples fits the rule of 014, and the tick counts are consistent with the start times of the attempts at 100 ticks a second.
  - Case 21, the three new inputs inside E3 (`start` as `8412345`, `start` as `null`, `pid` as `"4242"`): `Invalid` each time. Case 18, E3 without `attempts[0].process.start`: `Invalid`.
  - Case 22: `pid` 0 and 4294967295 are read and the second is written back as the same text; 4294967296, -1, `1.5` and `"1"` are errors.
  - Case 57, last part: the line `        "start": " Boot 7, tick 42: é "` with eight spaces before the name, and an equal value after reading.
  - Beyond the listed cases: a NUL character, a line feed, a tab, a quote, a backslash, U+2028 and a character outside the basic plane come back as the same string, so F6 holds for any `String`. One JSON string is not read: see finding 5.
- The three one-line resolutions and the two additions change no behaviour beyond what the findings asked:
  - Finding 3: only the note for 011 in section 10 changed. F12 and case 26 are as in iteration 1.
  - Finding 4: only an entry in `docs/open-questions.md`. `RunContext` and `AcceptedWorkflow` are unchanged.
  - Finding 7: only a note. `StateFile`, F1 and F5 are unchanged.
  - V7 says what a derived `String` member does and adds no code. Case 57 tests exactly that. The case numbers 1 to 56 are those of iteration 1.
  - The proposal for 015 lost the pair of functions and the dependency of 013, as the main session decided; A20 still names the proposal.
- The difference to a27ee60 touches four files: `spec.md`, `test-cases.md`, `notes.md` and `docs/open-questions.md`. Local main is still 5e4c55b, so what review 1 found about the merged code of 010, the manifest line of section 3 and `tests/acceptance/Cargo.toml` still holds.

Not checked again: the statements and examples that iteration 2 did not change, beyond the run of the prototype’s tests.

## Findings

No P0, P1 or P2 finding.

### P3, for the backlog

**1. The exception of F6 depends on which crates are in the build.** Carried over from review 1, finding 2.
Specification: F6, A11 in section 11 and in `docs/open-questions.md`. `CLAUDE.md`, “Technical decisions”, “Dependencies”. A11 still gives as the reason that `serde_json` is built without `float_roundtrip`; that holds for `pero-contracts` built alone and not for a build that holds `jsonschema`, which asks for the feature. No test relies on it either way. Resolve: correct the reason in A11 when the entry is next touched; whether the feature is turned on for the workspace is a decision at the level of 010.

**2. A notification sent by the gate on reload has no run.** Carried over from review 1, finding 5.
Specification: S14, A9, A20; section 10, note for 222. Concept: “Notifications”, last bullet. `StepState` and `StepResult` need a `run_id`, so these commands cannot be recorded with the types of this task. Resolve: add the case to the list of A20 and to the note for 222, which decides where such a command leaves its trace.

**3. Small gaps in the statements.** Carried over from review 1, finding 6.
Specification: F7, F9, F13, V5, S3, K4. `CLAUDE.md`, “Technical decisions”, “Serialization”. (a) A name twice in `overridden` is read as one, and F9 and F13 are silent on it. (b) `kind` twice is rejected, and V5 does not list it. (c) F7, step 2, means “any JSON” where it says “anything”. (d) The pattern of S3 admits positions above 4294967295, which K4 rejects. Resolve: one clause each; (a) and (b) each with a test case.

**4. A11 still promises that the type of 011 comes in “without changing the JSON”.** New; the rest of finding 3 of review 1.
Specification: section 10, note for 011; A11 in `docs/open-questions.md`. `CLAUDE.md`, “Source of truth” (assumptions are recorded in `docs/open-questions.md`). The note for 011 now gives the condition for numbers and says that a typed value reads less than F12; the recorded assumption still says, without the condition, that a later contracts task may put the type in without changing the JSON. Resolve: the same condition in one clause of A11.

**5. V7 reads a little less than “a JSON string whatever its text is”.** New.
Specification: V7, F15. `CLAUDE.md`, “Technical decisions”, “Serialization”. A JSON string that holds one half of a surrogate pair on its own, `"\ud800"`, is a string by the JSON grammar, and `serde_json` rejects it for every `String` member, `start` included (measured: “unexpected end of hex escape”). No writer produces it and case 57 does not use it. Resolve: say “any Unicode text” in V7, or name the case in F15.

## Answers for the main session

- **The contract with 014.** Yes: what 012 states holds whatever 014 ends with as the text of a process start and as the range of a process id. 014 needs no change for it. Its note for 012 names its own pattern and range and then says that the contract “holds a string and a number”, which is what 012 does.
- **The two decisions given to the designer.** Followed as given: no feature of `serde_json` is turned on, and 015 stays a proposal whose own design decides where its code lives, whether 013 depends on it and which task defines a position in a log.
- **The acceptance tests.** Section 9 is unchanged: one new folder, `tests/acceptance/tests/contracts_state/`, and no other file under `tests/acceptance/`.

## Scratch files

My probes are the package `target/review-012-2/` in this worktree: `Cargo.toml`, `Cargo.lock`, `src/lib.rs` and `tests/probe.rs`. `target/` is ignored by git. The build output of that package and of `target/design-012/`, which I built to run the designer’s tests, was removed with `cargo clean` inside each folder. `target/review-012-1/` of review 1 is still there. Nothing is left that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with the three folders.
