# 012-contracts-state: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 012-contracts-state` of `docs/open-questions.md` with the assumptions A1 to A20.

What goes beyond the literal board line, each as an assumption:

- A command of a hook or of a notification gets a step state and a step result like a step, under a key such as `on_failure.0` (`StepKey`, assumption A9).
- The run state lists the accepted cancel and resume requests, with who and when (A14).
- The accepted workflow record also says through what the workflow was accepted and which file it was read from (A18).

Values that stay plain because their type belongs to a task that is not merged, or to no task yet:

- `RunContext::params`: the values are `serde_json::Value` and the names plain strings, until 011 defines a type for a parameter value.
- `Invocation::command` is the text of the command, and `CommandList` names the hooks and the notification events on the state side; neither uses a type of 011.
- `ProcessRef::start` is an opaque `String` (a `u64` in iteration 1): 014 decides the form of the text, and this crate does not check it.
- `Actor::User::name` is the name of the identity as a plain string; the access tasks decide what an identity is called.
- The workflow version is a plain `u32`.

Proposed new task, in `spec.md`, section 10: `015-contracts-log`, the format of a step log line, which the wrapper writes and the state store reads.

### How the behaviour was checked

Every statement of section 6 and every case of kind A or U in `test-cases.md` was run against a throwaway implementation of the whole interface, on the pinned toolchain, offline. The check reads the examples E1 to E9 and C1 to C20 out of `spec.md` itself, so the texts in the specification are the texts that the implementation wrote.

Three things the checks found, all recorded in the specification:

- `serde`’s derive ignores extra members next to the tag of a variant without members, also with `deny_unknown_fields` (section 8, first note; statements F9 and V5).
- A derived reader of the format version also accepts a list, so `[2]` would be reported as a newer format (section 8, second note; statement F8).
- A documentation comment on a variant of an enum without members changes the shape of its JSON Schema (section 8, third note; statement S4 allows both shapes).

### Scratch files

The throwaway implementation is the package in `target/design-012/` of this worktree: `src/lib.rs` and the tests in `tests/`, of which `tests/cases.rs` follows the numbers of `test-cases.md`. `target/` is ignored by git, so nothing of it is in a commit. It is not a leftover that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with everything in it. Its own build output was removed with `cargo clean` inside that folder.

To run it again: `cargo test --offline` in `target/design-012/`.

## Design, pass 1, iteration 2

After `design-review-1.md`: changes requested, with one P2 and seven P3 findings. The main session confirmed the resolution of the P2 and decided two points: this task turns on no feature of a dependency, and `015-contracts-log` stays a separate proposed task whose own design decides where its code lives, whether 013 depends on it and which task defines a position in a log.

Changed: `spec.md`, `test-cases.md`, and the section `## 012-contracts-state` of `docs/open-questions.md`.

### How each finding was resolved

| Finding | Level | Resolution |
| --- | --- | --- |
| 1. The step state cannot hold the process start that the platform module produces | P2 | Resolved, as the review and the main session say. `ProcessRef::start` is a plain `String`: the text that the platform module gives, kept as it is. The contract does not repeat the pattern of 014 and checks nothing in the text. `pid` stays a `u32`. Changed in `spec.md`: decision S12; the “Derives” list (`ProcessRef` keeps `Hash` and is no longer `Copy`); `ProcessRef` in section 5.5; statement V6, which loses the range of `start`; the new statement V7, which says what `start` reads and rejects, a number included; one sentence in S2 on the schema of `start`; the examples E3, C8, C9 and C20 and one sentence before them; the notes for 014 and for 120 and 212 in section 10, the second with the sentence on the conversions back that can fail; assumption A8, in section 11 and in `docs/open-questions.md`. Changed in `test-cases.md`: case 21 (a `start` given as a number or as `null`, a `pid` given as a string, inside a document), case 22 (the range of `start` is gone), case 45 (the schema of `start`), case 51 (`ProcessRef` is `Hash` and not `Copy`), the new case 57 for V7, and the coverage table. The other case numbers are unchanged |
| 2. The exception of F6 depends on which crates are in the build | P3 | Left for the backlog, by decision of the main session: no feature of `serde_json` is turned on here, and the exception of F6 stays as it is. Still open: A11 in `docs/open-questions.md` gives as the reason that `serde_json` is built without `float_roundtrip`, which holds for `pero-contracts` built alone and not for a build that holds `jsonschema` |
| 3. The note for 011 promises more than holds | P3 | Resolved in the note for 011, section 10, which this iteration changes anyway: it now gives the condition on numbers, and says that a typed value reads less than F12 and that acceptance case 26 then changes through a specification review. F12 itself is unchanged |
| 4. A run does not record the source root it started with | P3 | Recorded as a question at the end of the section in `docs/open-questions.md`, with the assumption “not decided here; 200 and 221 decide it”. No member was added |
| 5. A notification sent by the gate on reload has no run | P3 | Left for the backlog. It needs A20 in two files and the note for 222 |
| 6. Small gaps in the statements, (a) to (d) | P3 | Left for the backlog. They are clauses in F7, F9, F13, V5 and S3, statements that this iteration does not otherwise change, and (a) and (b) would each need a test case |
| 7. `format` has one valid value and every writer fills it in by hand | P3 | Resolved with one note at the head of the notes for existing tasks, section 10: fill `format` from `<Type>::FORMAT`, never with a literal |
| 8. The proposed task 015 does not say where its code lives | P3 | Resolved by the decision of the main session. Section 10 now calls the task a proposal only, and lists as not decided here: where its code lives, whether 013 depends on it, and which task defines a position in a log. The function pair is gone from the proposed scope, and the dependencies read “010 at least” |

### How the behaviour was checked

The throwaway implementation in `target/design-012/` was changed to the text form and run again, offline, on the pinned toolchain: 57 tests pass, 43 of them in `tests/cases.rs`, which follows the case numbers and reads E1 to E9 and C1 to C20 out of `spec.md`. So the four changed examples are the bytes the implementation writes. Checked for the new statements: a derived `String` member reads the empty string, a text with spaces at both ends and a letter outside ASCII, and 1000 characters, and writes each back unchanged; it rejects a number, a boolean, `null`, a list and an object; `schemars` gives the member `"type": "string"` and no `pattern`, `minLength` or `maxLength`.

### Scratch files

As in iteration 1: the package in `target/design-012/`, ignored by git, removed with everything else in `target/` by `cargo clean` at the root of the worktree. Its own build output was removed again with `cargo clean` inside that folder. `target/review-012-1/` belongs to the design reviewer and was not touched. Nothing needs `rm`.
