Verdict: changes requested

# 013-contracts-api: design review 1

Reviewed: `spec.md` and `test-cases.md` at commit 3aff017, `notes.md`, and the section `## 013-contracts-api` of `docs/open-questions.md` (A1 to A19 and the entry passed to 016), against `docs/concept.md`, `CLAUDE.md`, the specifications of 010, 011, 012 and 015 and the code of `crates/pero-contracts`. `docs/later.md` was read only for compatibility.

Findings: P0 none, P1 none, P2 one (finding 1), P3 seventeen (findings 2 to 18).

The design is sound. One thing blocks it: a sentence that the developer is to insert into `CLAUDE.md` word for word is not true as written. The change is a few lines of the specification. The P3 findings are for the backlog; the small ones can be taken along in iteration 2.

## Findings

### 1. P2: the sentence for “Contracts” in `CLAUDE.md` is wrong for a merged type and does not cover this specification

- Specification: section 3, the second sentence (“A list or a map is never wrapped in an `Option`: in a workflow file and in an API request it may be left out and then reads as empty, and it is left out when empty; in a state file and in an API answer it is always written, and reading requires it.”); D18; A15; X4; Q2, Q3 and R7 for `active`. Test case 93 checks the sentence word for word.
- Rules: `CLAUDE.md`, “Technical decisions”, “Contracts” (“a field that may be absent is an `Option` that is left out when empty”), and “Code rules”, last bullet (a shared decision is recorded once, in that file). Task 011: statements R4, J4 and S2, and design review 1, finding 3, which asked for this one reading.

The sentence becomes a rule that every later session follows exactly, so it has to be true on the day it is written. It is not, in three ways:

- `Workflow.steps` is a list in a workflow file that may not be left out and is written when empty (`crates/pero-contracts/src/workflow/definition.rs`, the one list of the module without `default` and `skip_serializing_if`; 011, R4: `steps` is a required field). The sentence says the opposite for every list of a workflow file, so the next review that applies it finds the merged code in conflict with `CLAUDE.md`.
- The rule is stated by kind of document, and types are shared between kinds. The show command of 016 answers “with the parameter definitions” (section 11, D14), which is `workflow::ParamDef`; its `choices` is left out when empty, against “in an API answer it is always written”. 016 would have to break the rule or copy the type.
- This specification adds a third form that neither the old rule nor the new sentence names: `RunListRequest.active` is a `bool` that may be left out, reads as false and refuses `null` (Q2, Q3, R7). No merged contract type has a member that may be absent and is neither an `Option` nor a list or a map (every member with a serde default is one of the three, and the `bool` members of the merged documents, `paused` of the paused state and `continued` of a log line, are required and always written), and A15 does not record it.

Resolved by rewording the sentence so that it speaks of the types and not of the documents, for example: a list or a map is never wrapped in an `Option`; one that may be absent is left out when empty and reads as empty when missing (the lists and maps of a workflow file other than `steps`, and those of an API request); one that is always there is always written and reading requires it (`steps`, the state documents, the answer types); a type keeps its form wherever it is embedded. And by either making `active` an `Option<bool>` or naming the boolean form in the sentence and in A15. Section 3, D18 and A15 (also in `docs/open-questions.md`) change, and, if `active` changes its type, the statements that name it (Q2, Q3, R7) with their cases; case 93 keeps its form.

### 2. P3: “a number is kept as it was written” is too wide

- Specification: Q4, D14. Rule: the interface must be exact enough to write tests from it.

A number is kept by value, with whole numbers and numbers with a fraction told apart: `1e3` is written back as `1000.0`, `1.50` as `1.5` and `-0` as `-0.0`, and a whole number beyond 64 bits, such as `18446744073709551616`, comes back as a number with an exponent (probe). No case depends on it. Resolved by saying exactly that in Q4.

### 3. P3: the exact messages of P4 and P5 do not hold for every target

- Specification: P4, P5, E3, A19.

Both messages are built with `ApiError::new`, which cuts at 512 characters. A target of 64 characters that `{:?}` writes as `\u{10ffff}` gives more than 512 (probe), so the message is not “the first 64 characters in the form that `{:?}` writes”. Resolved by the clause that R5 already has: “where `ApiError::new` cuts nothing”.

### 4. P3: no general rule for a command whose `space()` is `None`

- Specification: section 5.2 (`Command::space`, `Command::LEVEL`), B2, B3, B9, the note for 140. Concept: “Access to spaces” (the daemon acts only within the spaces the identity has access to; an administrator has all spaces and the daemon settings).

B2 and B3 speak only of `Some(space)`. What `LEVEL` means without a space is said once, for `run_list` in B9. 016 has several such commands. Resolved in 016 by one rule in the form of B2 and B3, and by a line in the note for 140 that the access crate must also give the spaces in which an identity has a level.

### 5. P3: nothing keeps one of twenty `Handle<C>` implementations from leaving out the check

- Specification: D7, A4, H3, B1 to B3, B5; the notes for 020, 150 and 300; the row of B1 to B3 in the coverage table of `test-cases.md`. Rule: `CLAUDE.md`, “Design rules” (identity and permission checks go through the two interfaces).

D7 is right (see “The points that were asked”), but its reason, “the server then cannot forget a check”, has a second side: each implementation can. Resolved by notes: 300 puts every command through one guard and owes a test that walks `COMMANDS` with a caller that has no level and with one whose level is too low; 150 owes a test that every entry of `COMMANDS` has an arm in its `match`; and the note for 020 says what the backend of the skeleton does about B1 to B3 before 140 exists.

### 6. P3: `ApiError` departs from the letter of the “Errors” decision

- Specification: D5, sections 5.3 and 5.4 (`route` and `decode_request` return `ApiError`). Rule: `CLAUDE.md`, “Technical decisions”, “Errors” (error enums with the failing value in the fields and the cause kept as `#[source]`).

`ApiError` is a struct with a code and a message; the `serde_json` error of R5 becomes text and is not kept as a source. D5 gives a good reason, the error crosses the wire, and `ResponseError` follows the rule. The exception is recorded only in D5. Resolved by one clause in A3, so that the person sees it, and, if the person wants it, a sentence in “Errors”.

### 7. P3: C4 freezes the number of run commands

- Specification: C4; test case 11. `docs/later.md` and concept “API and MCP” (statistics and comparing two runs are run commands of the second wave).

“The entries whose name starts with `run_` are exactly seven” breaks a frozen test when a later wave adds a run command. Resolved by keeping only “the first seven entries are these, in this order”.

### 8. P3: the run views share the member types of the state documents

- Specification: D12, D21, V6, A8. Concept: “API and MCP” (file formats can change without breaking clients).

`StepView` and `RunDetail` hold `Attempt`, `Invocation`, `RunRequest`, `Trigger` and `Actor` of 012 as they are, so a change of one of them in a later state format is a change of the API, and the process id and the start text of the liveness check become part of an answer. With A16 this is acceptable for the first version. Resolved by saying so in A8, as a choice that was made knowingly.

### 9. P3: no rule for a log that cannot be read

- Specification: B7, B13, B19; the note for 112. Task 015: section 10, the note for 112 (“one damaged line should not fail a whole request”).

Section 7 says what a missing file and a file without its header give, and not what a line that does not decode or a header that is `Malformed` or `Unsupported` gives. Resolved by one sentence in B13 or in the note for 112: a line that does not decode is passed over, which is the one exception to B19, and a header that cannot be read is `internal`.

### 10. P3: B6 cannot hold for `internal`

- Specification: B6, B7.

“A command that is answered with an error has changed nothing” cannot be promised when the daemon fails in the middle of its writes. Resolved by excluding `internal` in B6.

### 11. P3: rules of section 7 that are decisions and not recorded as assumptions

- Specification: the table of the run commands (a second cancel succeeds and records nothing), B12 (the attempt 0 and a step that has not started give `not_found`), B13 (a missing log file is an empty log before the end of the attempt and `not_found` after it), B5 (the order of the checks). Rule: `CLAUDE.md`, “Source of truth” (what the concept does not define is recorded as an assumption).

Each is sensible and none contradicts the concept. Resolved by adding them to the section of the task in `docs/open-questions.md`.

### 12. P3: a client and a daemon of different builds fail without saying why

- Specification: D2 (`v1`), D18, A16, N4, N5.

Answers are read strictly and the protocol carries no build version. After the binary is replaced and before the daemon is restarted, a command fails with `Malformed` and the text of a `serde_json` error. Resolved by a note for 152 (say that the daemon may be of another version) and for 016 (whether a daemon command reports the version).

### 13. P3: the names `Command` and `Handle`

- Specification: sections 5.2 and 5.6.

The trait `Command` meets `std::process::Command`, `tokio::process::Command` and `clap::Command` in the crates of the engine side and of the CLI, and `Handle` reads as a noun in Tokio and as a verb here. A rename after the acceptance tests are frozen is expensive, so it is named now; keeping the names is a valid answer.

### 14. P3: what one page of the run list costs

- Specification: B9 to B11, V2, D13, the note for 110 and 111. Rule: `CLAUDE.md`, “Design rules” (lightness budget; never the whole history).

A `RunSummary` needs two documents, so a page of 500 runs is up to 1 000 file reads, and the list without `space` has to merge the folders of every workflow of every space by run id. Resolved by adding to the note for 110 and 111: the page is chosen from the names of the run folders alone, which sort by time, and only the runs of the page are read.

### 15. P3: three small wordings

- Specification: B2, B17, Q5 and K2.

B2 asks for “the same message in both cases” and does not say that the message must not claim the space is missing when it is only hidden. B17 says “the whole log is searched” for the tail, while the search stops when the budget is full. `attempt` allows 0, which B12 always answers with `not_found`; `limit` and `max_bytes` start at 1.

### 16. P3: tasks that will keep rules of 016 and do not depend on it

- Specification: section 11, “Split”, the row of 016.

The row names 210, 211 and 220 to 222. The list and the show command of the workflow group read what 111 stores, and secret names and space variables come from 131 and 132; none of the three reaches 016 on the board. Whether they need it is for the design of 016 to decide; it is named here so that it is checked there.

### 17. P3: two notes of the second design review of 015 are not passed on

- Specification: section 11, the notes for 112 and for 152. Task 015: design review 2, findings 2 and 3.

The three tests that 112 owes (a file replaced between two reads of one request; a file without its header; a position taken before a drop) are covered by B13, B18 and B19 as rules and are not named in the note for 112. The sentence for 151 to 153, that bytes held back by the mask can leave a prompt cut short for a follower, is missing.

### 18. P3: the edit of `CLAUDE.md` is made by a developer session

- Specification: section 3, X4, section 10. Rule: `CLAUDE.md`, “Technical decisions” (“Changing one is a contracts task”).

The route is the one `CLAUDE.md` names, and 010 used it. It still changes the instructions of every later session. Resolved outside the specification: the main session names the two sentences to the person when the task is published, and a developer session that is refused the edit blocks the task and does not look for another way.

## The points that were asked

**The split.** Sound. The cut follows the one line that 020 needs: the frame and the run group are enough to serve `run_start` and `run_show` end to end, and nothing in 013 refers to a type of 016. The dependency changes are right and complete against the board as it stands: 150 and 161 use types of 016; 210 and 220 had no path to it; 152 and 153 reach it through 150, 211 through 210, 221 and 222 through 220, 300 through 153; 020, 140 and 160 need only 013. 151 needs only 013 by its types and waits for 016 through 150, which costs nothing. Finding 16 names three tasks for 016 to look at. 013 fits one pull request: the prototype is under 1 000 lines with its comments, and the size is that of 012 and 015.

**The engine-side interface and who checks.** Agrees with the rules. The build plan gives the API part only the contracts as a dependency and puts both interfaces into the access part, so the server cannot call them; it passes what the transport knows and the engine side authenticates and authorizes through 140, which is what the design rule asks. `Handle<C>` is an `async fn` in a trait used through generics, with no `Send` bound, no `async-trait` and no trait object. A probe compiled a function with the bound `B: RunBackend` over a backend that holds an `Rc<RefCell<…>>` and polled it once with `std::task::Waker::noop()`: no runtime is needed, and `pero-contracts` stays without Tokio and without input or output. The risk is finding 5.

**The error format, and `not_found` for a space the caller may not see.** Agrees with the concept: “the daemon acts only within the spaces that identity has access to”, and for the later tokens “the other spaces are invisible”. `forbidden` is kept for a caller who sees the space, so it gives nothing away. The eleven codes separate what a client acts on differently: `bad_request` comes from the bytes alone, `invalid` needs the state of the daemon, and `unknown_command` and `not_found` share the status 404 and differ in the code. Findings 3, 6 and 10 are small.

**The log command.** Answers the note of 015 in full: the tail, the search, following by `after` and `next`, the attempt, a position on every entry, `invalid` for a position that is not one of the log, `ended` from the step state, and limits in entries and in bytes. The bytes are counted as in the file, the first entry is always taken, and the bound of L7 was computed again: 63 lines of 16 384 control characters are 1 034 082 bytes in the file and at most 6 204 620 as JSON. Findings 9 and 17 are what is left of the two findings of 015’s second review.

**`float_roundtrip` and the two files outside the crate.** Justified. `cargo tree` on this workspace shows that `jsonschema` already turns the feature on wherever it is linked: the acceptance tests have it today, the product binary gets it with the result check of a step, and `pero-contracts` built alone does not have it. So the decision adds no package and nothing to the finished binary, and it makes every build read numbers the same way. The loss without it was reproduced: 20 697 of 200 000 random floats read back different. The edit of the root `Cargo.toml` is exact, and the frozen tests of 010 do not constrain the feature list or the text of `CLAUDE.md`. 014, merged since the branch point, changed other lines of both files, so the update with main does not conflict. The insertion points in `CLAUDE.md` exist once each. The first sentence is right; the second is finding 1.

**The notes passed to 013.** None is lost. The workflow schema command is decided (D22, A17) and named in the row of 016 on the board; who turns option text into a value is decided (D14) and passed to 152; the notes of 012 and 015 are answered in the table of section 1. The one that is not yet answered well is the reading for lists and maps: finding 1.

**Later waves.** Nothing is built. A start request rejects `interval` and `run_id`, a rerun request rejects `params`, there is no token, no port and no level beyond the three, and section 11 shows where each later feature attaches without a change of the frame.

**Checkable rules, examples and cases.** Every statement of section 6 has a case, every case has an expected result and a kind (85 A, 1 U, 4 C, 4 R), and the rules of section 7 are handed to named tasks. The one U case, 88, says what the unit test must show and why it cannot be an acceptance test; case 89 runs it in the build it is about. Every JSON form has an example, and the examples are exact: the prototype writes `Ex1` to `Ex7`, the first value of `Ex8` and `Ex9` to `Ex11` byte for byte from the inputs of section 8, and the schemas have the shapes that K1 to K3 state. The acceptance cases can be written from the specification alone; `Probe`, `Plain`, `Stub`, `serve` and `block_on` are defined in the conventions.

**The assumptions.** A1 to A19 are each the simplest choice that the concept allows, and none contradicts it. A15 is the subject of finding 1. Finding 11 lists the small decisions that are not recorded.

## How this was checked

- The designer’s prototype in `target/design-013/`: `cargo test --offline`, 22 tests, all pass.
- Probes written for this review in `target/review-013/`, on top of the prototype, all with a time limit and offline: the shapes and sizes of the generated schemas (all seven commands with their answers are 46 KB, generated on call); what `serde_json` keeps of a number; the texts of the examples against section 8; the message of `route` for a long target; a `RunBackend` without a runtime; case 88 with and without the feature.
- `cargo tree -e features -i serde_json` for `pero-contracts` alone and for the workspace.
- By hand: the numbers of L7, cases 68, 76 and 77, the positions of `Ex10`, the two insertion points in `CLAUDE.md`, and the lists and maps of every merged contract type with their serde attributes.
- Read-only: the board (`git show board:tasks/board.md`), and what main changed in `CLAUDE.md` and the root `Cargo.toml` since b67fbc8.

## Scratch files

`target/` is ignored by git. The build output of the prototype and of the probes, about 1 GB in `target/design-013/target`, was removed with `cargo clean` there. The sources of the probes stay in `target/review-013/` (136 KB) and go with a `cargo clean` at the root of the worktree, as the prototype does. Nothing was written outside the worktree, and nothing needs `rm`.
