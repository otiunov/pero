Verdict: approved

# 013-contracts-api: design review 2

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 013-contracts-api` of `docs/open-questions.md` at commit 522a9ef, and what iteration 2 changed (`git diff 9007666 HEAD`), against `design-review-1.md`, `docs/concept.md`, `CLAUDE.md`, the specifications of 010, 011, 012 and 015 and the code of `crates/pero-contracts`.

Findings: P0 none, P1 none, P2 none, P3 five new (findings 19 to 23; the numbers continue those of review 1). The one P2 of review 1 is closed. The last section lists every P3 that is open after this iteration.

## The earlier findings

**Finding 1, P2: closed.** Its three points:

- `Workflow.steps`. The passage names it as a list in the required form, which is what statement R4 of 011 and the code say.
- Types shared between documents. The passage speaks of fields and not of kinds of documents, and its last sentence says that a type keeps its forms wherever it is used. The prototype shows `ParamDef` inside an answer type of its own: `choices` stays left out. The note for 016 says so.
- The third form. `RunListRequest.active` is an `Option<bool>`. No member of the five tasks is left that may be absent and is neither an `Option` nor a list, a set or a map: the crate has 51 `serde(default` attributes, 40 on an `Option` and 11 on a list or a map, and this specification adds none outside the two forms.

**The P3 findings.**

| Finding of review 1 | State after iteration 2 |
| --- | --- |
| 2. Q4, what a number keeps | Closed. One clause has no case: finding 21 |
| 3. The messages of P4 and P5 | Closed. The numbers hold: 630, 512, 48 times and `\u{` for P4; 269 and 213 for P5 |
| 4. A command whose `space()` is `None` | Passed to 016 and 140 by notes. Open until 016 writes the rule |
| 5. An implementation of `Handle<C>` can leave out the check | Passed to 020, 150 and 300 by notes |
| 6. `ApiError` and the “Errors” decision | Recorded in A3. Open for the person: a sentence in “Errors”, or not |
| 7. C4 froze the number of run commands | Closed |
| 8. The views share the member types of the state documents | Closed: A8 records the choice |
| 9. A log that cannot be read | Closed for the header (B13). A line that does not decode is left to 112 by a note |
| 10. B6 and `internal` | Closed |
| 11. Decisions of section 7 that were not recorded | Closed: A20 to A22. See finding 22 for A22 |
| 12. A client and a daemon of different builds | Passed to 152 and 016 by notes |
| 13. The names `Command` and `Handle` | Open, left on purpose |
| 14. The cost of one page of the run list | Passed to 110 and 111 by a note |
| 15. Three wordings | Closed |
| 16. 111, 131 and 132 do not reach 016 | Passed to 016 by a note |
| 17. Two notes of 015 | Closed: the notes for 112 and for 151 to 153 |
| 18. A developer session edits `CLAUDE.md` | Paragraph in section 3. Open for the main session: show the person both insertions |

## The two insertions, judged sentence by sentence

The passage for “Contracts”. “True” means: true of every type with a serialized form that 010, 011, 012 and 015 define in `crates/pero-contracts`, and of the types of this specification.

| # | Sentence | True | Checkable |
| --- | --- | --- | --- |
| 1 | A list, a set or a map is never wrapped in an `Option` | Yes. No field of the crate or of section 5 is an `Option` of one | By reading a type |
| 2 | One of two forms, named by the specification | Yes. 11 members of 011 and `params` of a start request have the optional form; `steps`, six members of 012 and nine of this task have the required form. 011 names the form of `steps` in R4 and says the opposite in its section 5.3 (finding 23) | By a design review |
| 3 | The optional form | Yes, in JSON and in YAML | By a test |
| 4 | The required form | Yes | By a test |
| 5 | `null` is an error in both forms and reads as absent for an `Option` | Yes. Probe: in YAML, nothing after the colon, `~` and `null` fail for each of the 11 members and for `steps`, and read as absent for each of the 26 `Option` members of 011; the workflow schema says the same. 012 says it in F9 and F10. See finding 19 for the second half | By a test |
| 6 | What the optional form is for | Yes. Every member in the optional form belongs to a workflow type or to a request | By a design review, together with sentence 7 |
| 7 | What the required form is for | Yes. No list, set or map of a state type or of an answer type has a `serde` default | By reading a type |
| 8 | A type keeps its forms wherever it is used | Yes, and the prototype shows it for `ParamDef` | By a test |

No sentence contradicts another sentence of “Technical decisions”, and none contradicts a statement of a merged specification that the code keeps. Sentences 6 and 7 say what a form is for and are still rules a reviewer can apply: a list in a type that only Pero writes may not have the optional form, and a list that a person may leave out can have no other.

The sentence for “Serialization” is true and stands as review 1 found it: the feature is in the workspace list, so every crate that takes `serde_json` with `workspace = true` has it, and statements X2 and X3 with cases 88 to 90 check it.

The edit is exact. Each anchor occurs once in `CLAUDE.md` (“with `serde_json`.” and “so that files come out in a stable order.”), nothing is replaced, the spacing is given, the passage has eight sentences, and case 93 names its first and its last words. The frozen tests of 010 read only the headings of `CLAUDE.md` and `default-features` of the manifest.

## Findings

### 19. P3: the passage makes “`null` reads as absent for an `Option`” a workspace rule

- Specification: section 3, the second insertion, the fifth sentence; D18; A15, in section 12 and in `docs/open-questions.md`.
- Rules: `CLAUDE.md`, “Source of truth” (a decision that the concept does not make is recorded as an assumption) and “Technical decisions” (“A task does not reopen them”). Task 011: decision D7, assumption A8, and design review 1, finding 4 (“for the person to confirm”), which stands on the board under “For the person”.

The sentence is true, and for a request it is the right choice: an agent sends `null` for what it leaves out. But until now it was an assumption of single tasks, and for a workflow file it is the lenient one of two readings, on which the person has not answered. After the insertion, a strict reading of `pool:` or `timeout:` needs a contracts task that also changes `CLAUDE.md`, and A15 records only the half about lists. Resolved without a design iteration: the main session shows this clause to the person together with the insertions and the open question of 011.

### 20. P3: four loose wordings in the passage

- Specification: section 3, the second insertion, sentences 1, 2 and 8.
- Rules: `CLAUDE.md`, “Technical decisions”, “Serialization” (“Pero never writes YAML”) and “Contracts” (“maps are `BTreeMap`”).

None changes what a session does with the rule. “The specification that defines its type”: the type of the field is a `Vec`, and meant is the type that holds the field. “Is written as in a workflow file”: Pero never writes a workflow file, and meant is that the fields keep their form, so `choices` stays left out. The passage does not say that it speaks of types with a serialized form (`ParamValueError::NotAChoice` has a `Vec` that has neither form), as the sentence before it does not. It speaks of a set, while the sentence before it orders only maps. Resolved when a contracts task next changes “Contracts”.

### 21. P3: one clause of Q4 has no case

- Specification: Q4, the last clause (a whole number outside the range of 64 bits). Test case 59.
- Rule: the test cases cover every behaviour statement.

The eleventh body of case 59 checks `1e3`, `1.50` and `-0`. Nothing checks a whole number beyond 64 bits; in the probe `18446744073709551616` is written back as `1.8446744073709552e+19`. Resolved by one more body in case 59, or by the acceptance test author taking the value from Q4.

### 22. P3: B13 relies on the writer of the log, and no note tells it

- Specification: B13, B20, A22; section 11 has no note for 121.
- Rules: task 015, statement F7.1 and the note for 121 in its section 10 (“Write the header in the first write to the file”); concept, “Logs” (“Each attempt has its own file”).

A missing log file of an ended attempt is answered `not_found`, “because the log was then removed” (A22). That is true only when every attempt has a file by its end, and 015 does not say when the wrapper creates it. If that is at the first output, a command that writes nothing leaves no file: a follower gets empty answers and then `not_found`, not the answer with `ended` true that B20 promises. An attempt that ended before the wrapper ran has no file either. Resolved by a note for 121 (the wrapper creates the file and writes the header when the attempt starts, also when the command writes nothing) and one line for 112 and 151 (the message of this `not_found` is true of a log that was removed and of one that never was, as B2 asks for a space).

### 23. P3: stale lines around the passage

- Specification: `notes.md`, “Design, iteration 1”, the second bullet (“two sentences in “Technical decisions””); the board says the same under “For the person”. Section 3 now has one sentence and a passage of eight.
- Rules: `CLAUDE.md`, “Source of truth”. Task 011: assumption A20 in `docs/open-questions.md` (“a list or a map in a contract type … is left out when empty”) and section 5.3 of its specification, against its statement R4.

The developer follows section 3, so nothing breaks. Resolved by the main session quoting section 3 to the person and not the board line. A20 and section 5.3 of 011 are wording for the backlog of 011: the passage now decides, and the designer’s note names the second one already.

## The other changes of iteration 2

- **`active` and `active_only()`.** Review 1 did not ask for the function. It follows `Schedule::is_enabled` of 011 (decision D11 there), has a statement (Q6) and a case (63), and B9 and the note for 110 and 111 use it. No place of the specification still treats `active` as a `bool`: D18, the “Derives” list, R7, Q1 to Q3, K4, B9, `Ex7`, cases 58, 63, 80 and 83 agree.
- **Cases 6, 7, 11, 58, 59, 63, 80, 83 and 93.** Each agrees with its statement. The values of cases 6, 7, 58, 59, 63 and 80 are asserted by the eight tests of `tests/iter2.rs` in the prototype, which pass.
- **A3, A8 and A15** say the same in section 12 and in `docs/open-questions.md`, and none contradicts the concept. **A20 to A22** record B5, the row of `run_cancel`, B12 and B13; no rule changed with them.
- **The notes of section 11.** The citations of 011, 012 and 015 name the right statements (P3 and D11 of 011; V6 of 012; F7.1, H3 and F6.8 of 015). The advice for 020, a backend that checks no level until 140 exists, is marked as advice and as “not the access check”; the design review of 020 weighs it against the design rule on identity and permission checks.
- **Review 1 missed nothing of level P0 to P2** that this review could find. What it confirmed stands: the split, the dependency changes, the access check on the engine side, `not_found` for a hidden space, the log limits and `float_roundtrip`.

## P3 findings open after this iteration

For the backlog, in one place.

| Finding | For whom | What is left |
| --- | --- | --- |
| 4 (review 1) | 016 | One rule, in the form of B2 and B3, for a command whose `space()` is `None` |
| 5 (review 1) | 020, 150, 300 | The interim backend of the skeleton; the walk over `COMMANDS` in 150; the one guard and its walk in 300 |
| 6 (review 1) | The person | Whether “Errors” in `CLAUDE.md` gets a sentence about `ApiError` |
| 9 (review 1) | 112 | What a log line that does not decode gives |
| 12 (review 1) | 152, 016 | Saying that the daemon may be of another build; whether a daemon command reports the version |
| 13 (review 1) | Backlog | The names `Command` and `Handle`; a rename is a contracts task |
| 14 (review 1) | 110, 111 | A page of the run list chosen from folder names alone |
| 16 (review 1) | 016 | Whether 111, 131 and 132 need 016 in “Depends on” |
| 18 (review 1) | The main session | Show the person both insertions of section 3 in full, with the clause of finding 19 |
| 19 | The person | `null` as absent for an `Option` is now a workspace rule; the open question of 011 belongs with it |
| 20 | Backlog | Four wordings of the passage, for the next contracts task that changes “Contracts” |
| 21 | The acceptance test author | A whole number beyond 64 bits, from Q4 |
| 22 | 121, 112, 151 | The wrapper creates the log file for every attempt; the message of the `not_found` of B13 |
| 23 | The main session; backlog of 011 | Quote section 3 and not the board line; the wording of A20 and of section 5.3 of 011 |

## How this was checked

- Read: the four files of the task and the word-level diff from 9007666; the concept sections “API and MCP”, “Investigation commands”, “State files”, “Process tracking”, “Logs”, “Access” and the build plan; in the code, every struct and enum with a serialized form, with its `serde` attributes (no `flatten`, no `untagged`; one `deserialize_with`, on `format` of a workflow); of 011: D6, D7, D11, R4 to R6, P3, A8, A20, section 5.3; of 012: F9, F10, V6; of 015: F7.1, H3, F6.8 and section 10; the board, read-only (`git show board:tasks/board.md`).
- Ran the designer’s prototype in `target/design-013/`: `cargo test --offline` with a time limit, 30 tests, all pass.
- Probes written for this review in `target/review2-013/`, offline and with a time limit, three tests, all pass: every list, set and map and every `Option` of the workflow types read from YAML when missing and as null in three spellings; the workflow schema with `null` for the same members; numbers at the edge of 64 bits; the `{:?}` form of U+10FFFF, which has ten characters.
- By hand: the counts of P4 and P5; the 40 `Option` members and the 18 lists, sets and maps of the merged types against the table of section 3; that each anchor of section 3 occurs once in `CLAUDE.md`; what the frozen tests of 010 read from `CLAUDE.md` and the root manifest.

## Scratch files

`target/` is ignored by git. The build output of the prototype and of the probes, about 850 MB in `target/design-013/target`, was removed with `cargo clean` there. The sources of the probes stay in `target/review2-013/` (44 KB) and go with a `cargo clean` at the root of the worktree, as the prototype and the probes of review 1 do. Nothing was written outside the worktree, and nothing needs `rm`.
