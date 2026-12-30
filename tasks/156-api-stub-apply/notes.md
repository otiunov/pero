# 156-api-stub-apply: notes

## Design 1

This section is the record of iteration 1 and is left as it was written. Where it differs from “Design 2” below, Design 2 holds: the limits of the stub (GE6 now names the time zone database), the errors (`too_large` is in 5.5), the reason of D3, the visibility of `Seed::removed` and `APPS_ROOT`, the number of assumptions (sixteen) and the entries for the person.

### What was written

- `spec.md`: the scope, the decisions D1 to D15, the twelve cells, the interface (one constant and two functions of the seed, no new type and no new error), the messages, the errors of each command, the numbered statements (F1 to F4, SE1 to SE4, GE1 to GE7, CK1 to CK10, AP1 to AP10, DL1 to DL8, UT1 to UT4), what the stub keeps of each rule, the files, the notes for other tasks and the assumptions A1 to A15.
- `test-cases.md`: 62 cases. 38 of kind A in a new acceptance target, `tests/acceptance/tests/api_stub_apply/`; 14 of kind U; 5 of kind C; 4 of kind R; 1 of kind I.
- `docs/open-questions.md`: the section `156-api-stub-apply`, with the same fifteen assumptions and four entries for the person.

### The answers to the questions of the task, in short

1. **Frozen against shown.** Every statement of section 6 of the specification carries a tag. *Frozen* restates a rule of 013, 016 or 154, or is the interface of this task, and has an acceptance case. *Shown* is the model of something that 220, 221, 134 or 111 decides, and has unit cases only. F2 lists what no acceptance case may assert; F3 says how a case meets a message of the model. `workflow_check` runs `check_bytes` as layer 1, and a model as layers 2 and 3: the three kinds of names of the seed, the working directory as a text, and probes that end as the seed says. Folders, programs and schema files are never a finding.
2. **Apply.** The order of 016: a folder-managed space is `conflict` (B24); layers 1 and 2 without probes, and `invalid` with `refusal()` (B29); `base_version` (B30); then a new version or the same file (B31). The version is one more than the accepted one, and 1 for a new name; the record has the time of the clock, the caller and the source root of the request. Everything is in memory: the stub of 154 writes no file and this task adds none. The level is `member`. There is no audit trail.
3. **Delete.** The record, the text and the definition go; every other workflow, the same name in another space and every value of a space stay. `not_found` changes nothing, also not a paused state without a record. A folder-managed space is `conflict` whether or not the workflow exists. The stub has no runs: a workflow with active runs is 151’s.
4. **The seed.** Two functions are added, `probe_exit` and `removed`; 154, 5.6 allows a later task to add functions. The format that 154 froze does not change: `Stub::new` keeps its seven checks, `SeedError` its seven variants, and no frozen case of 154 changes.
5. **Errors.** `spec.md`, 5.5: `bad_request`, `unauthenticated`, `not_found` for the space (hidden and missing alike), `forbidden`, then `conflict`, `invalid`, `conflict` for an apply, and `conflict`, `not_found` for a delete. A check has none of its own.
6. **What the stub must not do.** GE6: no file, no process, no thread, no connection, no environment variable, no time but the clock. It stays a public module without a feature, and no file of the crate `pero` names it (cases 55 and 58).
7. **Merged specifications and frozen tests.** No text of either changes. 154’s N1 and N2 stop holding for the three commands, as its N3 arranges, and the second sentence of its V3 is read with GE5, as its 5.6 arranges. The unit cases 60 to 62 of 154 are rewritten for eight and eleven commands.

Nothing of this task touches the reload rules 016, B38 to B41, so 023 may come before or after it (D15).

### The notes that earlier tasks left, and what became of each

- **102, integration 1, item 5** (the seed reads with `parse` only, so a schedule that never fires or names an unknown zone is shown as active). Checked against the code: `Stub::new` calls `pero_workflow::parse`. Decision D3, assumption A7: the seed check stays, because every frozen seed of 154 names `Europe/Warsaw` and would otherwise depend on the time zone database of the machine. The rule “never accepted” is kept at the apply (AP2, cases 5 and 21). What a daemon shows for such a workflow is left to 210 and 131 (`spec.md`, section 12), and it is an entry for the person.
- **154, section 12, the note for 156.** Followed: layer 1 through `check_bytes`, a finding of layer 1 compared with what `check_bytes` returns in the test (F3), and nothing of 220, 221 or 134 frozen (D2).
- **154, code review 1, findings 1 to 3** (waits without a bound in the bodies of unit tests; the skip for the user id 0 written with `eprintln!`; a comment that says one place alone prints). Checked against the code: `crates/pero-api/src/tests/socket.rs` has the helper `skipped_for_root` with `eprintln!` and three callers, and `crates/pero-api/src/tests/server.rs` has a fourth skip with its own `eprintln!`. Closed by UT1 to UT3 and the cases 51, 52, 57 and 60.
- **133, design review 1.** `157-api-connection-share` follows this task; nothing of it is here.

### What the prototype showed

A scratch crate under `target/design1-156/proto/`, outside the workspace, with `pero-contracts` and `pero-workflow` as path dependencies. It was built offline into `target/design1-156/proto-target/` and run under an alarm. It is not committed.

- Every text of the test cases that is meant to pass layer 1 passes `check_bytes` on this Mac, and every text meant to fail fails: `UNREAD` with one finding without a step, `INVALID` with three findings about its two steps, `NEVER` and `NOZONE` with one each. The hashes in `test-cases.md` are what it printed.
- A model of layers 2 and 3 of about 200 lines gives, for the example file of 016 in `sandbox` with the source root `/home/bob/portal`, exactly the first report of 016, `Ex19`, when the apps root is `/srv/pero/apps`. That is where the constant comes from.
- The reports and answers of the unit cases 39 to 41, and the answers `REPLACED` and `DELETED`, were written by it with the types of the contracts (`CheckReport`, `WorkflowApplyResponse::new`, `AcceptedVersion::new`).
- The empty text and the text `x` do not read (`the workflow file is empty: it has no fields`; `a workflow file is a mapping of fields, and this one is a single value`), and a name twice in `vars` or in `secrets` is already a fault of layer 1, so layer 2 never meets one.

No stub was built in the prototype, and no part of `pero-api` was compiled for it.

### What was run, and what was not

- Run: the two builds and the two runs of the prototype, all with exit code 0 (`target/design1-156/build-1.log`, `build-2.log`, `run-1.txt`, `run-2.txt`).
- Not run: `scripts/check.sh` and the tests of the workspace. This step changes documents only.
- Nothing was run on Linux and nothing as root. The texts that name a zone (`NOZONE`, and `YML` of 154 with `Europe/Warsaw`) were judged against the time zone database of this Mac; the cases compare them with what `check_bytes` says on the machine of the test, so they do not depend on it.

### For the acceptance test author

- The target is new: `tests/acceptance/tests/api_stub_apply/` with its own `main.rs`. Copy the helpers and the values that you need from `tests/acceptance/tests/api_stub/support.rs`; do not include a file of that target with `#[path]`, and change none of its files.
- F2 and F3 of the specification are the rule for every assertion: no literal of section 5.4, no whole `workdir`, no count of the findings of layer 2, no version after a delete, no `Seed::removed`, no `APPS_ROOT`.
- Cases 1 to 36 need no runtime: poll the future of `dispatch` once, as `now` of the target of 154 does, and fail when it is pending.
- Cases 37 and 38 seed the user id of the test under the name `me`. When that user id is one of 1001 to 1005, `user(me, "me")` takes the place of a user of `BASE`; the two cases call as `me` only, so nothing else depends on it.
- A body is built with `serde_json`, so that the line breaks and the quotes of a workflow text are escaped.

### For the developer

- The three request types leave the list of `not_served!`, and the doc comment of the module names eleven served commands.
- `spec.md`, section 12 names three private pieces that 155 reuses: the report without probes, the removal of a workflow without the forgetting of the paused state, and the same-file case of an apply. Keep them as functions of their own.
- The texts of section 5.4 are copies of `pero_config::WorkdirError` and `pero_state::ChangeWorkflowError`; `pero-api` gets no dependency on either crate.
- Section 8 touches three test files that this task otherwise leaves alone; measure the passes again as 154, T3 asks, and write the largest number here.

### Proposed tasks and the split

- No split: one pull request, about 450 lines of product code, 450 of unit tests and 1 500 of acceptance tests, with no new dependency.
- No new task for the board. One suggestion for later, which is no task yet: when 220 and 221 are designed, a small task of `pero-api` brings the wording and the order that the stub shows into line with them. It changes unit tests only.

### For the person

The same four entries are in `docs/open-questions.md`.

1. A delete forgets the paused state of its workflow (A6). This is the open question of 111, A5; the stub follows that assumption, and one line with one unit test turns it.
2. A seed may still hold a file that layer 1 refuses today (A7), so the lists of the stub can show a schedule as active that cannot run, until 210 and 131 decide what a daemon shows. The other choice, a seed check with `check_bytes`, would make the frozen cases of 154 depend on the time zone database of the machine.
3. The texts of the environment and probe findings and of the conflicts are the stub’s copies of existing wording (A4). Clients tested against the stub show them until 220 and 221 decide.
4. The stub never reports a missing folder, a missing program or a missing schema file (A1, A2). A client test that needs one waits for 220.

### Left under `target/`

Scratch files of the prototype, ignored by git. Nothing was deleted, because no session runs `rm`; `cargo clean` in the worktree removes them with the rest of `target/`.

- `target/design1-156/proto/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/bin/texts.rs`)
- `target/design1-156/proto-target/` (the build output of the prototype)
- `target/design1-156/build-1.log`, `target/design1-156/build-2.log`
- `target/design1-156/run-1.txt`, `target/design1-156/run-2.txt`

No process was signalled, nothing was pushed, and no file outside `tasks/156-api-stub-apply/` and the new section of `docs/open-questions.md` was changed.

## Design 2

Design review 1 (`design-review-1.md`) asked for changes: two P2 findings and ten P3. Both P2 are closed by wording. What the stub answers is as in iteration 1. The one change of the interface is finding 6: `Seed::removed` and `APPS_ROOT` are `pub(crate)`. No case was added or removed, and no prototype was run.

### Finding 1 (P2): `conflict` answers compared byte for byte

- Cases 20 and 30: each request is now “→ conflict naming `team`” (or `archive`), which is the status 409, the code `conflict` and a message of the contract’s form that holds the name of the space. Both cases say “No answer is compared with another”.
- AP1 takes the words of 016, B24: “the answer is `conflict` also for a text with faults, for a workflow that does not exist, and with any `base_version`. The message names the space.” That part is *frozen*. That the text is the first of 5.4 whatever the request holds is a second sentence, tagged *shown*; DL1 is split the same way. Unit case 43 holds the equality of the six texts.
- F2 has a new rule: no acceptance case compares two answers of the stub with each other, as bytes or as values, except where a rule says that they are equal. It names four: 016, B26 (two reports of the same text against the same state); 016, B29 (the error of an apply and `refusal()` of the report of the check); 154, V4 (a stub and the stub made from its snapshot); and an answer of one of the eight commands of 154 before and after a command of this task that changes nothing it reads. An answer that a contract fixes whole is compared with the value that the contract gives. `test-cases.md`, “What an acceptance case may check”, repeats the rule with the cases under each of the four, and case 59 lets the code reviewer check it.

### The second pass over the kind A cases

All 38 were read again for an assertion on a whole answer where the contract fixes only the code and what the message names.

- Found and removed, besides cases 20 and 30: the `not_found` of a delete in cases 29, 31 and 38. They compared the answer with `no_workflow(…)`, which is the message that 154, W5 freezes for `workflow_show`, `workflow_pause` and `workflow_resume` and not for a delete: 016 fixes the code of the delete alone. They now read “→ not found naming `<workflow>`”: the status 404, the code, and a message of the form of 013, 5.3 that holds the name of the workflow. The space is not asserted, because 013 asks a message for the offending value only. DL2 is split accordingly, 5.4 has the text as a row of its own (*shown* for the delete), F2 names it, and unit case 43 holds the exact text.
- Reworded, with no change of what is asserted: cases 3, 21 and 22 said “the same bytes” where the contract gives the value. They now compare each answer with that value: `L1(text)` in case 3, `refusal(L1(text))` for every `base_version` in case 21, `refusal(R)` in case 22.
- Kept, each under a rule that F2 names: cases 7 and 10 (016, B26); cases 9, 21 and 22 (016, B29); case 36 (154, V4); case 28 (three answers of commands of 154 before and after a delete).
- Kept as whole answers, because a contract or merged code of the daemon fixes them whole: `no_user`, `no_space` and `low` in case 1, which are the texts of `pero_access::admit` and are held whole by the cases of 140 and 154 (GE2 now says so); the errors of `decode_request` in case 2; `no_workflow` for `show`, `pause` and `resume` in cases 6, 16 and 29 (154, W5); and `CREATED`, `REPLACED`, `SAME` and `DELETED`, which are values of the contract types.
- No other kind A case holds a text of 5.4, a whole `workdir`, a count of the findings of layer 2 for one command, or a version or a paused state after a delete.

### Finding 2 (P2): the time zone database

- GE6 now reads: 154, M1 and M2 hold as they stand, and M3 holds with one exception. The code of the stub starts nothing, reads and writes no file, reads no environment variable, opens no connection and takes the time only from its clock. The exception is the one call that layer 1 is, `pero_workflow::check_bytes`: for a text whose `schedule.timezone` is written and is not `UTC` it reads the time zone database of the system, which its library finds through `TZDIR` or in the standard folders and looks at again by a timer of its own (102, G2, X2 and Z6). For every other text layer 1 reads nothing but the text, and nothing else of the stub reads the database: `Stub::new` still uses `parse`, and the eight commands of 154 and the delete look no zone up.
- The exception is named wherever the opposite stood: section 2 (the bullets on `check_bytes` and on `resolve_workdir`), D1, D7, CK1, CK8, the row of 154, M3 in section 7, section 10 (M3 is the third statement of 154 that is read with this task, and the only one that no sentence of 154 arranges), assumption A1, and in `test-cases.md` “Safety and waiting”, case 5, case 58 (the reading covers the code of the module itself, and names `check_bytes` as the one call that reads beyond its arguments) and case 59.
- What a test may rely on: no kind A case and no hash depends on the database, and “Safety and waiting” gives the five reasons. No text that a case expects to pass layer 1 has a `timezone`. `NOZONE` is compared with what `check_bytes` says in the same process, and it has one finding with a database and without one. `NEVER` is a fault of the expression. A seed is read with `parse`, and no case checks or applies `YML`. A hash is SHA-256 over bytes.
- The warning is in section 12: 152 and 153 (a text that a test means to pass names no zone or `UTC`; `YML` of 016 names `Europe/Warsaw`), 155 (the same for a file of a reload) and the main session (M3 of 154 is read with GE6 from the merge of this task on).

### The P3 findings

- **3, taken.** CK7 says in so many words that every probe is looked at and each that fails gives one finding, and that this is a reading of 016. The note for 220 names it as frozen by cases 13 and 14 and asks 220 to go to the contracts owner before it decides otherwise; the last section of `test-cases.md` says the same.
- **4, taken.** A third tag, *default*, marks a choice of the stub that no contract fixes and that 5.6 keeps for a seed of today’s functions: CK2 (no default notifications), CK3, 1 (a folder exists) and CK5 (programs, schema files, the zone of the space). 5.6 lists the six points that the frozen cases rest on, first-poll completion among them. SE4 is split in three: the checks of 154; the sentence that cases 13 to 15 need, tagged as the interface of this task, with SE4 added to the tags of case 13; and the rest, *shown*.
- **5, taken.** The note for 152 and 153 carries F2 whole as a list, the zone caveat, and the corrected sentence on `refusal()`: the contract words the frame, the finding inside it is the model’s, so a client test computes it from the report that the stub answered. It says that the design reviewers of 152 and 153 check the kind A cases against the list.
- **6, taken.** `Seed::removed` and `APPS_ROOT` are `pub(crate)`. `Seed::probe_exit` stays public: the acceptance target of this task and the client tasks call it. No reader is added, so a test outside the crate can compare two seeds and nothing more.
- **7, taken.** The four tags and references are corrected: AP10 (the audit trail is *shown*, D7 and A8), CK3, 1 (the folder is a default, the path rule is 016, B27), DL7 (the codes of `probe_exit` are the interface of this task), F3 (016, B28 for a finding; the member `message` of `ApiError`, 013, 5.3, for an error).
- **8, taken, with no new case.** The five sentences got their checks in cases that exist: GE4 in unit case 49 (a clock that counts the calls of `now`), AP6 in unit case 44 (a record with a `source_file`), DL7 in case 32 and in unit case 45, `resume` beside `pause` in case 16, UT4 in case 60.
- **9, taken.** 5.5 has a row for `too_large`, 413, and says that the first two rows are the server’s and that the stub itself answers with the codes of the other rows and no other. Case 2 sends a body of `MAX_REQUEST_BYTES + 1` bytes to each command.
- **10, taken.** D1, A1 and A2 say that the seed has no folders against the note of 154 for this task, and give the reason that holds: 220 is not designed, and a seed format for folders written now would be a guess that client tests build on. 5.6 lets a later task add folders.
- **11, taken.** Section 12 has a note for 157 and a line for the main session: the two tasks change the same three test files and the signature of `skipped_for_root`, and whichever is merged second updates its branch.
- **12, taken.** The sentence on the frozen seeds of 154 and the database is no longer a reason of D3. It is a remark, which says that it adds no condition to `scripts/check.sh`. The two reasons that carry the decision stay, and A7 is reworded in `docs/open-questions.md`.

### What changed, and what is byte-identical to iteration 1

Compared block by block with the files of `ccfad9d` (the script is under `target/design2-156/`).

`spec.md`:

- Byte-identical sections: 1, 4, 5.3, 8, 9 and 11.
- Changed sections: the head, 2, 3, the opening of 5, 5.1, 5.2, 5.4, 5.5, 5.6, every part of 6, 7 (one new row), 10 (the last paragraphs), 12 and 13.
- Byte-identical statements: D5, D8, D10 to D15; F4; SE1, SE3; GE1, GE3, GE4, GE5, GE7; CK4, CK6, CK9, CK10; AP2 to AP9; DL3 to DL6, DL8; UT1 to UT4; and A3 and A7 to A15 of section 13.
- Changed statements: D1 to D4, D6, D7, D9; F1 to F3; SE2, SE4; GE2, GE6; CK1, CK2, CK3, CK5, CK7, CK8; AP1, AP10; DL1, DL2, DL7; and A1, A2, A4, A5, A6 of section 13. A16 is new.

`test-cases.md`:

- Byte-identical sections: “Seeds”, “Values”, “The stub as a value”, “Checks”, “Integration” and “The cells, case by case”.
- Changed sections: the head, “What an acceptance case may check”, “Safety and waiting”, “Conventions” (`form`, “→ conflict naming”, “→ not found naming”), the last section, and the sections of the cases below.
- Changed cases of kind A, fourteen: 2 (`too_large`), 3 (compared with `L1(text)`), 5 (a remark on `NOZONE`), 7 (the tags, and 016, B26), 13 (the tag SE4), 16 (`resume`), 20 and 30 (finding 1), 21 and 22 (compared with the value of the contract), 29, 31 and 38 (the `not_found` of a delete), 32 (a probe code that outlives two deletes).
- Changed cases of kind U, four: 43, 44, 45, 49. Changed cases of kind R, three: 58, 59, 60.
- Byte-identical cases, forty-one: 1, 4, 6, 8 to 12, 14, 15, 17 to 19, 23 to 28, 33 to 37, 39 to 42, 46 to 48, 50 to 57, 61, 62.
- Counts, as in iteration 1: 38 A, 14 U, 5 C, 4 R, 1 I; 62 cases.

`docs/open-questions.md`, the section of this task only: the opening paragraph; A1, A2, A4, A5, A6, A7 and A11 reworded; A16 new; the four entries for the person replaced by two, “to decide” and “for information”. A3, A8 to A10 and A12 to A15 are as they were.

### For the acceptance test author, beside the notes of Design 1

- `Seed::removed` and `APPS_ROOT` cannot be named in the target. Nothing of the cases needs them.
- Write “→ conflict naming” and “→ not found naming” as helpers that check the status, the code and `form(message, value)`, and never compare such an answer with another answer or with a text.
- The only comparisons of two answers of the stub are the ones that “What an acceptance case may check” lists by case.
- No text that a case expects to pass layer 1 gets a `timezone`.

### For the developer, beside the notes of Design 1

- `removed` and `APPS_ROOT` are `pub(crate)`; `removed` may be compiled for tests only when nothing else in the crate calls it (5.2). The value that it sets is part of every `Seed`.
- `check_bytes` is called in one place, on the text of a request, and `Stub::new` keeps `parse` (case 58).
- Unit case 49 needs a clock of the test that counts the calls of `now`; unit case 44 a record with a `source_file`; unit case 45 two probe codes that are still in the snapshot after a delete.

### For the person

One question with two halves, in `docs/open-questions.md` under “For the person, to decide”. Neither half is fixed by the concept or by 016; either answer costs one line and one unit case in the stub and no frozen case.

1. Does `workflow_delete` forget the paused state of its workflow (A6; open since 111, A5)? The stub forgets, as 111 assumes.
2. Does an apply that creates a workflow take over a paused state that was left under its name (A16; AP8)? The stub takes it over, as 111, AC11 does.

The rest is for information and waits for no answer: a seed may hold a file that layer 1 refuses today; the wording that the stub shows until 220 and 221 decide; that the stub never reports a missing folder, program or schema file; the time zone database of the machine; and `conflict` for a version without a successor.

### What was run, and what was not

- Run: `git` to read the state and the files of `ccfad9d`; `grep` over the documents, also to count the cases by kind, and over `crates/pero-api/src/stub.rs`, where the only call of `pero-workflow` is `parse`; and two small Python scripts that compare the sections, the statements and the cases with iteration 1.
- Not run: the prototype, any build or test of the workspace, `scripts/check.sh`. This step changes documents only. Nothing was run on Linux and nothing as root.

### Left under `target/`, beside what Design 1 lists

Scratch of this iteration, ignored by git and not removed, because no session runs `rm`; `cargo clean` in the worktree removes it with the rest of `target/`.

- `target/design2-156/spec-1.md`, `target/design2-156/test-cases-1.md` (the two documents of `ccfad9d`, written with `git show`)
- `target/design2-156/sections.py`, `target/design2-156/blocks.py` (the comparison scripts)
- `target/design2-156/spec-diff.txt`, `target/design2-156/cases-diff.txt`, `target/design2-156/spec-blocks.txt`, `target/design2-156/cases-blocks.txt`, `target/design2-156/compare-final.txt` (their output)

`target/dr1-156/` is the design reviewer’s. No process was signalled, nothing was pushed, main was not merged, and no file outside `tasks/156-api-stub-apply/` and the section of this task in `docs/open-questions.md` was changed.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 2 approved them (`8970d9c`), before any code of the task. The implementation of the stub was not read: its interface is taken from the specifications of 154 and of this task, and from the contracts crate.

### Files

Added, all under `tests/acceptance/tests/api_stub_apply/`, one new test target, `api_stub_apply`:

| File | Holds |
| --- | --- |
| `main.rs` | The rules of the target (F1 to F4 in short, “Safety and waiting”) and the list of its modules |
| `support.rs` | The conventions of `test-cases.md`: the users, `T(n)`, `start`, `call` polled once, `check`, `apply`, `delete`, `show`, `pause`, `resume`, `list`, the seeds `BASE`, `INHERIT` and `TWO`, `L1`, `refusal`, `keys`, `steps`, `form`, “→ conflict naming”, “→ not found naming”, `rec`, `ver`, `H`, `BIG`, “unchanged”, “as before”, “the rest is as seeded” |
| `values.rs` | The texts of the section “Values”, and `YML`, `YM2`, `YM3`, `AW`, `AA`, `AS` and `PP` of 154 |
| `callers.rs` | Cases 1 and 2 |
| `check.rs` | Cases 3 to 15 |
| `apply.rs` | Cases 16 to 27 |
| `delete.rs` | Cases 28 to 35 |
| `value.rs` | Case 36 |
| `socket.rs` | Cases 37 and 38 |

Changed: no existing file under `tests/acceptance/`. `tests/acceptance/Cargo.toml` is not changed, although the main session expected an entry there: the manifest lists no test target, Cargo finds `tests/api_stub_apply/main.rs` by its folder as it finds the other twenty-seven, and `spec.md`, sections 9 and 10, and case 54 say that the manifest stays as it is. `Cargo.lock` is not changed either: the target needs no new dependency. No file of another target is included with `#[path]`; the helpers and the values of 154 that the cases need are written again.

`values.rs` was written by a script from `test-cases.md` and from `tests/acceptance/tests/api_stub/values.rs`, and no text was typed by hand. The script checked the nine sizes, the five hashes that the test cases state, the hashes inside `AF`, `AX`, `CREATED` and `REPLACED`, and that no workflow text but `NOZONE` holds the word `timezone` (`YML` is copied from 154 and is only seeded).

### The tests

38 tests, one for every case of kind A. No case is left out, and none is changed.

| Case | Test |
| --- | --- |
| 1 | `callers::case_01_the_caller_the_space_and_the_level_come_before_the_command` |
| 2 | `callers::case_02_a_body_that_is_no_request_is_refused_whoever_calls` |
| 3 | `check::case_03_a_text_that_does_not_read_has_the_report_of_layer_1` |
| 4 | `check::case_04_a_text_with_faults_has_every_finding_of_layer_1_in_its_order` |
| 5 | `check::case_05_the_cron_and_zone_faults_of_102_are_findings_of_layer_1` |
| 6 | `check::case_06_a_file_that_passes_has_three_layers_and_a_folder_for_every_command` |
| 7 | `check::case_07_the_report_does_not_depend_on_the_caller_or_on_an_accepted_workflow` |
| 8 | `check::case_08_commands_are_the_steps_in_the_order_of_the_file_and_then_the_five_lists` |
| 9 | `check::case_09_a_directory_under_the_source_without_a_source_root_is_a_finding_of_its_command` |
| 10 | `check::case_10_findings_without_a_step_come_first_and_then_those_of_the_commands` |
| 11 | `check::case_11_layer_2_accepts_the_names_that_the_commands_of_154_show` |
| 12 | `check::case_12_the_check_works_alike_in_a_folder_managed_space` |
| 13 | `check::case_13_a_probe_that_fails_is_one_finding_of_its_step_and_refuses_no_apply` |
| 14 | `check::case_14_every_probe_is_looked_at_and_a_later_code_takes_the_place_of_an_earlier_one` |
| 15 | `check::case_15_no_probe_is_looked_at_when_an_earlier_layer_has_a_finding` |
| 16 | `apply::case_16_an_apply_creates_a_workflow_that_the_commands_of_154_then_answer_for` |
| 17 | `apply::case_17_an_apply_of_other_bytes_replaces_the_accepted_version` |
| 18 | `apply::case_18_an_apply_of_the_accepted_bytes_keeps_the_version_and_takes_the_source_root` |
| 19 | `apply::case_19_an_apply_of_the_accepted_bytes_changes_nothing_but_the_source_root` |
| 20 | `apply::case_20_an_apply_in_a_folder_managed_space_is_a_conflict_that_names_the_space` |
| 21 | `apply::case_21_a_text_that_fails_layer_1_is_invalid_whatever_the_base_version_is` |
| 22 | `apply::case_22_a_text_that_fails_layer_2_is_refused_with_the_report_of_the_check` |
| 23 | `apply::case_23_a_base_version_that_is_not_the_accepted_one_is_a_conflict` |
| 24 | `apply::case_24_a_base_version_guards_a_change_and_an_earlier_text_is_a_new_version` |
| 25 | `apply::case_25_the_workflow_of_an_apply_is_the_one_of_its_space_with_the_name_of_the_file` |
| 26 | `apply::case_26_a_built_in_workflow_is_replaced_like_any_other` |
| 27 | `apply::case_27_a_workflow_that_is_replaced_keeps_its_paused_state` |
| 28 | `delete::case_28_a_delete_removes_the_record_and_the_text_and_nothing_else` |
| 29 | `delete::case_29_a_deleted_workflow_does_not_exist_for_any_command` |
| 30 | `delete::case_30_a_delete_in_a_folder_managed_space_is_a_conflict_that_names_the_space` |
| 31 | `delete::case_31_a_delete_of_a_workflow_that_the_space_does_not_have_is_not_found` |
| 32 | `delete::case_32_a_delete_leaves_every_other_workflow_and_the_codes_of_the_seed` |
| 33 | `delete::case_33_a_workflow_whose_file_the_space_would_refuse_is_deleted_like_any_other` |
| 34 | `delete::case_34_a_built_in_workflow_is_deleted_like_any_other` |
| 35 | `delete::case_35_an_apply_after_a_delete_creates_the_workflow_again` |
| 36 | `value::case_36_a_stub_made_from_a_snapshot_answers_as_the_stub_does` |
| 37 | `socket::case_37_the_three_commands_are_served_by_the_real_server` |
| 38 | `socket::case_38_the_errors_of_the_three_commands_on_the_socket_change_nothing` |

### How the rules of the reviews are kept

- **F2, no text of the model.** No text of `spec.md`, 5.4 is a literal in the target, except its fifth row inside `support::no_workflow`, which is called for `workflow_show`, `workflow_pause` and `workflow_resume` only (cases 6, 16 and 29). A `conflict` (cases 20, 23, 24, 30, 35, 38) goes through `assert_conflict_naming`, and the `not_found` of a delete (cases 29, 31, 38) through `assert_not_found_naming`: the status, the code, `form` of the message and the values that it names, and nothing else. A finding of the layers `environment` and `probe` is checked for its layer, its step and, where the case names a value, `form(m, v)` of one finding with that step.
- **F2, two answers of the stub.** Compared as bytes only in cases 7 and 10 (016, B26), 28 (commands of 154 before and after a delete) and 36 (154, V4). Cases 9, 21 and 22 compare the error of an apply with `refusal()` of a report (016, B29). Case 11 relates the findings of a check to the names that `space_vars`, `secret_names` and `daemon_status` answered, by 016, B37, B42 and B43; this is finding 13 of design review 2, and the case is written as `test-cases.md` has it.
- **F2, the rest.** A `workdir` is looked at only for being there and for how it starts (cases 6 to 10, 13). The findings of layer 2 are never counted for one name or one command: `steps(R)` writes every run of equal neighbours once. The version after a delete is not looked at (case 35), and no test looks at a paused state after a delete. After a command that changed the state a test uses the three readers of the snapshot; the whole snapshot is compared only after an error, after a check and after an apply that changed nothing.
- **GE6.** No text that a case expects to pass layer 1 names a zone. `NOZONE` is compared with what `check_bytes` returns in the same process, never with a text.
- **No process, no signal, no waiting.** Cases 1 to 36 poll the future of `dispatch` once and fail when it is pending. Cases 37 and 38 wait only inside `Served::start`, `Served::stop` and `http_request`.
- The three P3 findings of design review 2 (13, 14, 15) were not acted on. None made a case ambiguous.

### Where a test says a little less or more than the words of a case

- **Case 4.** “Values” says that `INVALID` has three faults, each about a step. The test asserts of `L1(INVALID)` that it has more than one finding and that each has a step, and not the number three: the number is `pero_workflow`’s, and a later rule of validation would break a frozen test of this task for a reason that is not the stub’s. What the case asks, the report equal to `L1(INVALID)`, is asserted whole.
- **Case 6.** For the second request, with the source root `/home/bob/portal///`, the test also asserts the three layers, which CK7 gives for a report without a finding.
- **Case 9.** “Every finding has the step `load`” is asserted as `steps(R) == [load]`.
- **Case 19.** For the last request the test also asserts that the answer has a member `previous`, so that “`accepted` equal to `previous`” cannot hold for two missing members.

### Two things that the cases as written cannot catch

Not findings against the tests, and nothing was changed for them; for the main session and the code reviewer.

1. **Case 6, the source root that ends with `/` characters.** The case asserts that the `workdir` of `load` starts with `/home/bob/portal/`. A stub that keeps the `/` characters and answers `/home/bob/portal////loader` satisfies that too, and it also satisfies the frozen sentence of CK3, 1 read to the letter. What tells the two apart is the path rule of CK3, 2, which is *shown* and held by unit case 40. The stand-in below with the switch `root_slashes` passes all 38 tests.
2. **Case 2.** The answer comes from the server before the stub is asked (5.5, the first two rows), so nothing that a stub does can make this test fail. It holds that the three request types go through `decode_request`, for both callers, and that nothing changes.

### What was run, and how the tests were checked before the code exists

- **In the worktree.** `cargo fmt --all` (it formatted the new files only), then `cargo fmt --all -- --check`: exit 0. `cargo build --workspace --locked --offline`: exit 0. `cargo check --workspace --all-targets --locked --offline --keep-going`: exit 101, and the one target that does not compile is the new one, with six errors, all `E0599: no method named probe_exit found for struct Seed` (five in `check.rs`, one in `delete.rs`). That is the expected state before development: `Seed::probe_exit` is the one new public function of the task. Every other target of the workspace compiles. Until the developer adds the function, `scripts/check.sh` fails at its linter step for this reason alone.
- **A stand-in, under `target/acc-156/standin/`, not committed.** A scratch workspace of two crates outside the workspace of the repository. `api` has the library name `pero_api`: its module `server` is the real one, and its module `stub` wraps the real stub of 154 through its public interface (a seed of its own that it replays into `pero_api::stub::Seed`, and the sixteen other commands passed on) and adds `probe_exit` and the three commands, written from `spec.md`. `tests` builds `tests/acceptance/tests/api_stub_apply/main.rs` in place, by a path, against it; no test file was copied. It was built offline with the lock file of the repository, into `target/acc-156/standin-target/`.
- **Against the stand-in:** all 38 tests pass, three times in a row with the same list of 38 names. `cargo clippy --tests -- -D warnings` with the `clippy.toml` of the repository: no warning.
- **That each test can fail.** The stand-in has switches, one read from an environment variable for each run, that break one rule each. The test binary was run once for each, under an alarm (`target/acc-156/mutants-3.txt`):

  | Switch: what the stand-in does wrong | Tests that fail |
  | --- | --- |
  | The folder-managed space is looked at before the level | 1 |
  | A reader may check | 1 |
  | A text that fails layer 1 has two layers | 3, 4, 5, 12, 15 |
  | A check that passes accepts the workflow | 6, 7, 8, 11, 12, 14, 37 |
  | A check of a name that the space does not have is `not_found` | 6 to 15, 22, 32, 37 |
  | The lists of commands in another order | 8 |
  | `./` without a source root resolves under the apps root | 9, 10, 15 |
  | A finding of a pool after the findings of the later commands | 10, 12 |
  | The findings without a step come last | 10, 12 |
  | A message that starts with an upper-case letter | 10, 11 |
  | A check in a folder-managed space is `conflict` | 11, 12 |
  | A probe refuses an apply | 13 |
  | Only the first probe that fails is a finding | 14 |
  | Probes are looked at although layer 2 has a finding | 15 |
  | The record names another user than the caller | 16, 17, 24, 25, 35, 37 |
  | The record has another time than the clock’s | 16, 17, 24, 25, 35 |
  | The accepted bytes are a new version | 18, 19, 24, 27 |
  | The same file keeps the source root of the record | 18, 19 |
  | A `conflict` whose message has not the form and names no space | 20, 30, 38 |
  | `base_version` is looked at before the file | 21 |
  | The accepted bytes are not checked | 22 |
  | `base_version` is ignored for a workflow that does not exist | 23, 35 |
  | `base_version` is ignored for the accepted bytes | 23 |
  | A built-in workflow is refused | 26, 34 |
  | An apply forgets the paused state | 27 |
  | A delete removes the secrets of the space | 28, 32 |
  | The `not_found` of a delete does not name the workflow | 29, 31, 38 |
  | A delete looks for the workflow before the space | 30 |
  | A delete that is `not_found` forgets a paused state without a record | 31 |
  | A delete forgets the codes of `probe_exit` | 32 |
  | A delete removes the name in every space | 32 |
  | A delete checks the accepted file | 33 |
  | The snapshot loses the removed version | 36 |

  Every test but case 2 fails for at least one switch.
- **That the tests do not hold the model.** With each of these switches all 38 tests still pass: every text of 5.4 worded otherwise (the values still named); another apps root; the version of a returning name starts again at 1; a delete keeps the paused state; every finding of layer 2 twice; the findings of one command in the opposite order.
- **Not run:** `scripts/check.sh` (it cannot pass before development, see above), the tests of any other target, anything on Linux, anything as root.

No signal was sent and no child process was started by a test. No process of this session is left (`pgrep -f api_stub_apply-` finds none).

### Left under `target/`

Scratch of this step, ignored by git and not removed, because no session runs `rm`; `cargo clean` in the worktree removes it with the rest of `target/`. About 730 MB, nearly all of it the build output of the stand-in.

- `target/acc-156/values.py`, `target/acc-156/values.rs` (the script that wrote `values.rs`, and its output before `cargo fmt`)
- `target/acc-156/standin/` (the scratch workspace: `Cargo.toml`, `Cargo.lock`, `api/`, `tests/`)
- `target/acc-156/standin-target/` (its build output)
- `target/acc-156/mutants.sh`, `target/acc-156/mutants-1/` to `mutants-3/`, `target/acc-156/mutants-1.txt` to `mutants-3.txt`
- `target/acc-156/build-1.log` to `build-4.log`, `run-1.log`, `final-run-1.log` to `final-run-3.log`, `final-list-1.txt` to `final-list-3.txt`, `clippy-1.log`, `clippy-2.log`, `fmt-1.log`, `fmt-check.log`, `check-workspace.log`, `check-workspace-2.log`, `build-workspace.log`

## Development 1

Step 3, iteration 1, on the frozen tests of `707361d`. Everything is inside `crates/pero-api`; no other crate, no manifest and no lock file changed, and no file under `tests/acceptance/` was touched.

### What was built

- `workflow_check`, `workflow_apply` and `workflow_delete` of the stub, as `spec.md`, section 6 has them, and the two functions of the seed. The three request types left the list of `not_served!`; the stub serves eleven commands and answers eight `unavailable`.
- The module of the stub is now a folder, which `spec.md`, section 10 allows. `git` shows `stub.rs` as renamed to `stub/mod.rs`.

| File | Lines | Holds |
| --- | --- | --- |
| `crates/pero-api/src/stub/mod.rs` | 915 (was `stub.rs`, 830) | The seed with `probe_exit`, `removed` and `APPS_ROOT`; the state with `put`, `remove` and `folder_managed`; the eight commands of 154, unchanged |
| `crates/pero-api/src/stub/check.rs` | 258, new | The commands of a workflow in their order, the folder of a working directory as a text, layers 1 and 2 (`State::check`), layer 3, `workflow_check` |
| `crates/pero-api/src/stub/change.rs` | 178, new | The three refusals with their texts, `workflow_apply`, `workflow_delete` |
| `crates/pero-api/src/lib.rs` | 18 | The doc comment of the crate, where it speaks of the stub |
| `crates/pero-api/src/tests/stub.rs` | 1 402 (was 469) | The unit cases 39 to 50 |
| `crates/pero-api/src/tests.rs` | 842 (was 776) | Section 8: `skipped_for_root`, the bounded waits, unit case 51 |
| `crates/pero-api/src/tests/server.rs` | 864 (was 846) | Section 8: seven bounded waits and the skip |
| `crates/pero-api/src/tests/socket.rs` | 495 (was 493) | Section 8: the helper is the one of `tests.rs` |

Product code: the three files of the stub have 521 lines more than `stub.rs` had (540 added, 19 removed). The specification expected about 450.

### The interface

- `Seed::probe_exit` is public, with the signature of 5.2. `Seed::removed` is `pub(crate)` and compiled for tests only (`#[cfg(test)]`), as 5.2 allows: no code of the crate outside its unit tests calls it, because a delete records the value in the map itself. The value is a field of every `Seed` in every build, so `snapshot()` returns it and `Stub::new` takes it back. `APPS_ROOT` is `pub(crate)`.
- `SeedError` keeps its seven variants and `Stub::new` its seven checks. The codes and the removed versions are kept in two maps of their own, so neither names a space for 154, S6, step 1 (SE3).
- The three pieces that 155 reuses (`spec.md`, section 12) are functions of their own:
  1. `State::check(space, yaml, source_root)` in `check.rs`: layers 1 and 2 without probes. It gives the hash, the definition and the report of a file that passed, or the report of the layer that has a finding.
  2. `State::remove(key)` in `mod.rs`: the record, the text and the definition go together and the removed version is recorded (DL3, DL5). It does not touch the paused state; `workflow_delete` forgets that itself, in one line after the call (DL6).
  3. `State::follow(key, source_root)` in `change.rs`: the record of the same file takes the source root and keeps the rest (AP6). 155 adds the `source_file` there.
- `State::put(record, yaml, definition)` is the one function that adds or replaces the three together (GE7).

### How the rules are kept

- **GE6.** `pero_workflow::check_bytes` is called in one place, `State::check`, on the text of a request. `Stub::new` still calls `parse`. The module names no `std::fs`, `std::env`, `std::process`, `std::thread`, `std::net` and no `spawn`; the one read of time is `self.inner.clock.now()` in the apply that records a new version.
- **GE4.** Each of the three commands has one `await`, on `admit`, before it takes the lock, and none after. The clock is read once, and only for a new version: unit case 49 counts the reads.
- **GE7.** The apply builds the record and the answer before `put` or `follow`; the delete builds the answer before `remove`. The changes are insertions and removals of maps.
- **GE2 and 154, X5.** The three commands call `self.admit`, and the stub words no refusal of a caller (case 56 finds nothing).
- **5.4.** Every text of the table is written once: the three of the conflicts and the reuse of `no_workflow` in `change.rs`, the nine of the findings in `check.rs`. The five texts of a working directory are the characters of `pero_config::WorkdirError` today, and the two of a base version and the one of the last version those of `pero_state::ChangeWorkflowError`.
- No text under `crates/pero-api/src` holds `unsafe`, `target_os`, `todo!`, `unimplemented!` or `unreachable!`.

### Departures from the specification

None in what the stub answers. Four things a reviewer should know:

1. **A text that no request can reach.** `State::check` returns `Err(report)` only with a finding, so `report.refusal()` is always `Some` in the apply. The type does not say so, and the code rules allow no `expect` and no `unreachable!`, so the apply has a fallback: `ApiError::new(Invalid, "the workflow file fails the preflight check")`. It is not a text of 5.4 and no test reaches it.
2. **The size of the unit tests.** About 930 lines were added to `tests/stub.rs`, where the specification expected about 450. The whole reports of cases 39 and 40 are long literals, and `BASE` with the fourteen values of the test cases had to be written again in the crate. The values were copied by a script from `tests/acceptance/tests/api_stub_apply/values.rs`, not typed.
3. **`tests/limits.rs` is unchanged.** It has no wait on `Client::post`, `Client::call` or `cli::run`, and section 10 does not list it.
4. **A workflow with a record and no space** cannot be met: `admit` refuses a space that the seed does not define. Where the code looks a space up, a missing one gives no name and is not folder-managed, as in the commands of 154.

### The unit cases

Twelve tests in `tests/stub.rs` and one in `tests.rs`, for the 14 cases of kind U.

| Case | Test |
| --- | --- |
| 39 | `the_whole_report_of_a_check_and_the_refusal_of_its_apply` |
| 40 | `the_folder_of_a_working_directory_is_made_from_its_text` |
| 41 | `a_probe_ends_as_the_seed_says_for_its_space_its_workflow_and_its_step` |
| 42 | `a_program_a_schema_file_and_the_zone_of_the_space_are_never_a_finding` |
| 43 | `the_messages_of_the_refusals_of_an_apply_and_of_a_delete` |
| 44 | `a_version_without_a_successor_is_a_conflict_and_the_same_file_keeps_its_source_file` |
| 45 | `a_removed_version_is_kept_and_counted_on_from` |
| 46 | `a_delete_forgets_the_paused_state_and_an_apply_takes_over_one_that_was_left` |
| 47 | `the_codes_and_the_removed_versions_of_a_seed` |
| 48 | `a_seeded_file_that_layer_1_refuses_is_shown_and_deleted_and_never_accepted_again` |
| 49 | `a_command_changes_what_its_statement_says_and_reads_the_clock_for_a_new_version_only` |
| 50 | The three tests of 154, cases 60 to 62, rewritten: `a_command_that_is_not_served_is_unavailable_for_every_caller`, `a_command_that_is_not_served_still_reads_its_request_first`, `the_table_of_commands_is_the_served_and_the_unserved_commands` |
| 51 | `a_test_is_skipped_for_the_user_id_0_alone`, in `tests.rs` |
| 52 | No test of its own: the measurement below |

Where a test says a little more or less than its case:

- **Case 40** also checks the source roots `/home/bob/portal///` and `//`, which give the reports of `/home/bob/portal/` and `/`. This is the path rule of CK3 (2) that no frozen case can tell apart (“Acceptance tests”, the first of the two things).
- **Case 48.** `AN` is `AX` with the hash of `NEVER`. The expected error is built from the one finding of `check_bytes(NEVER)`, not from a text.
- **Case 49** starts one stub for each of the four commands, each with a clock that counts the reads of `now`. It also checks that three refused applies read no time.
- **Case 50** uses `BASE` of this task for the three tests, as the case says; the other tests of 154 in the file keep their small seed.
- No text that a unit test expects to pass layer 1 names a time zone. `YML` names `Europe/Warsaw` and is only seeded. Case 42 gives a space the zone `Mars/Olympus` and checks a file that names none.
- Every unit test of the stub polls `Commands::dispatch` once and fails when it is pending. None uses a socket, a file or a runtime (UT4).

### Section 8

- **UT1.** Every wait on `Client::post`, `Client::call` and `cli::run` is inside `bounded`, with a text that says what is waited for: ten in `tests.rs` and seven in `tests/server.rs`. The one `tokio::join!` of case 58 is bounded as a whole.
- **UT2.** `skipped_for_root(test, why)` is in `tests.rs`. It writes with `writeln!` to `std::io::stderr()` and panics when the write fails. The three tests of `tests/socket.rs` and the one of `tests/server.rs` call it first; the one of `server.rs` read the user id before, and now reads it after the skip.
- **UT3.** No `eprintln!`, `println!` or `dbg!` is left, and the comment that said one place alone prints is gone. Case 57: the first `grep` finds nothing, `grep -c "stderr()" crates/pero-api/src/tests.rs` prints `1`, the third finds nothing.
- **Case 52, the passes (154, T3).** Measured with a counter that was in `bounded` and `until` only for the measurement; `tests.rs` was put back from a copy afterwards, and its checksum is the one from before. In two runs on one thread, 143 waits a run: the largest number of passes of one wait is **258** (the three waits on `Client::post` with a body of about `MAX_REQUEST_BYTES`), then 255 (`send`, as 154 measured), then 6. `MAX_PASSES` is 100 000, 387 times 258, above the 20 times that T3 asks for, so it keeps its value. Three runs in parallel wrote lines over each other and are not used. The numbers are of macOS.

### What was run

All in the worktree, on this Mac, as the user id 502. Logs are under `target/dev1-156/`.

- `scripts/check.sh`: exit 0, “all checks passed”. 57 test results, 2 652 tests passed, none failed, none ignored (`check-1.log`).
- `cargo test -p pero-api`: 71 unit tests passed (59 before this task).
- `cargo test -p pero-acceptance --test api_stub_apply`: 38 passed, three times in a row after the check, with the same list of 38 names each time (`acc-run-1.log` to `acc-run-3.log`, `acc-list-1.txt` to `acc-list-3.txt`). A first run before the unit tests existed passed too.
- `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. The target is installed.
- The freeze: `git diff --exit-code 707361d -- tests/acceptance/tests/api_stub_apply` gives no difference, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the nine added files and nothing else.
- Case 55: `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`, and the count for `pero_api6server` is 816. The `grep` for `stub::` finds nothing.
- Case 56: the `grep` finds nothing.

Not run: anything on Linux (only the linter for the Linux target), anything as root, so the four skips were not seen to print.

No process was signalled and none is left (`pgrep -fl "api_stub_apply-"` finds none). Nothing was pushed and main was not merged.

### Left under `target/`

Scratch of this step, ignored by git and not removed, because no session runs `rm`; `cargo clean` in the worktree removes it with the rest of `target/`.

- `target/dev1-156/edit_mod.py`, `edit2.py` to `edit6.py`, `measure.py` (the scripts that made the edits and the measurement), `unit_tests.rs.in`
- `target/dev1-156/tests.rs.keep`, `tests.rs.sha`, `passes.txt`, `measure-1.log` to `measure-5.log`
- `target/dev1-156/build-1.log`, `acc-1.log`, `unit-1.log`, `unit-2.log`, `clippy-1.log`, `clippy-linux.log`, `check-1.log`, `acc-run-1.log` to `acc-run-3.log`, `acc-list-1.txt` to `acc-list-3.txt`

## Development 2

Step 3, iteration 2, after `code-review-1.md` (changes requested: three P2, eight P3, all three P2 in the unit tests). The three P2 are closed, and four of the P3 were taken. Product code: one comment of three lines in `crates/pero-api/src/stub/change.rs`, and no change of what the stub does. No new test showed the code wrong. Nothing under `tests/acceptance/` and nothing outside `crates/pero-api` and this file was touched.

### The three P2

| Finding | What was added, in `crates/pero-api/src/tests/stub.rs` | Faults that now fail |
| --- | --- | --- |
| 1: the definition of a replaced workflow (GE7, AP9, GE5) | In unit case 49, `a_command_changes_what_its_statement_says_and_reads_the_clock_for_a_new_version_only`: after the apply that replaces `adhoc-report` with `YM2B`, `workflow_show` has `yaml` equal to `YM2B` and `definition` equal to the JSON of `pero_workflow::parse(YM2B)`, which the test shows to differ from that of `YM2`; then a second replacement, back to `YM2`, with the same check. The helper `copied` of that test now compares, for the stub and the stub made from its snapshot, the bytes of `workflow_list` and of `workflow_show` of every workflow, after each of the four commands. The same `workflow_show` check follows the apply that creates `nightly-load` | m61 |
| 2: the entries of hooks and notifications (CK2, CK3) | A new test, `the_entries_of_the_five_lists_have_their_own_keys_and_their_own_folders`, with the text `HOOKS`: the five lists have one, two, three, four and five entries, and in the hooks and in the notifications one entry has a plain working directory and one a directory under the source. It compares the whole `commands` with a source root, and the whole `commands` and `findings` without one: four findings, each with the key of its own list | m02, m03, m04 |
| 3 (a): the order of the refusals of a working directory (CK3 (2)) | In unit case 40, `the_folder_of_a_working_directory_is_made_from_its_text`, a second text, `TWICE`: `/etc\tx` (a control character, not an absolute path), `/etc/../x` (an absolute path, not a part `..`), `a\t/../b` and `./a\t/../b` (a control character, not a part `..`), with and without a source root. `DIRS` and its expectations are as they were | m07, m08 |
| 3 (b): several missing secrets of one command (CK4 (3)) | A new test, `every_missing_secret_of_a_command_is_a_finding_in_the_order_of_the_file`, with the text `SECRETS`: a step with `[MID_KEY, ZED_KEY, PORTAL_TOKEN, ABC_KEY]` and a hook with `[NEXT_KEY, YET_KEY, REPORT_KEY, FIRST_KEY]`. Three findings for each, in the order of the file, which no sorting of the names gives; the secret that the space has is in the middle | m24, m81 |

How I know that the eight fail: the reviewer's script, run from a copy whose only difference is the folder of its logs (`target/dev2-156/mutate.py`; `target/cr1-156/` was not written to), on the committed tree `c6bc27d`, one fault at a time, with a clean tree before and after each. All eight are `CAUGHT`, each by exactly the unit test named above, and no acceptance test fails for any (`target/dev2-156/mutants-run-1.txt`, `mutants.tsv`, `mut/`). At the end `git status --porcelain` is empty.

### The P3 that were taken

Each is a line or two beside what was touched anyway.

- **4.** A comment at the fallback of the apply says why it is out of reach. It stands above the `Err(report)` arm, so the text that fault m58 looks for is unchanged.
- **6.** Unit case 44 applies `YM2B` over `AXF`: the new record has no `source_file`. Fault m51 is now caught.
- **7.** Unit case 45 deletes `adhoc-report` in `full().removed(sandbox, adhoc-report, 9)`: the removed version is 3 afterwards. Fault m79 is now caught.
- **8.** `TWICE` has a directory with U+0085, written in the file as the YAML escape `\N`; layer 1 lets it through. Fault m14 is now caught.

Not taken: 5 (the type of `folder`), 9 (one text three times, two seeds), 10 (for a specification review), 11 (the estimates).

### Beyond the three: the table of the review, statement by statement

Of the twelve faults that no test caught, eleven are caught now. The twelfth is m64, below. What the table shows as held by reading only, or by no unit case:

| Statement | Now | Why no more |
| --- | --- | --- |
| GE6, held by the reading of case 58 | A new test, `the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock`: the three source files of the module name no `std::fs`, `std::env`, `std::process`, `std::thread`, `std::net`, `std::time`, `std::os`, `tokio`, `spawn`, `Command::new`, `File::`, `Instant`, `SystemTime`, `jiff`, `Zone`, `Timetable` and no `validate(`; `.now()` stands in two places, both on the clock; `check_bytes(` in one, in `check.rs`; `parse(` in one; and every `.await` is the one on `admit` (eleven commands and the helper itself) | It is a search of the text, so it holds what the module names and not what it calls; the reading stays the check of that. A later task that adds an `await` or a read of the clock changes the count on purpose |
| GE7, a removal that leaves the definition (m64) | No test | No command can see it, as the review says: a list, a show and a pause need the record too, the next apply of the name puts a new definition in its place, and a stub made from the snapshot reads its definitions from the texts. The map of the definitions is private to the module of the stub, and the tests are not inside it. Run again: m64 is still `NOT CAUGHT`. Held by reading `State::remove` |
| GE5 and AP9 for a replaced workflow | Finding 1 | |
| AP10, no audit trail, held by reading | No new test | There is nothing to ask: the stub has no such state. Unit case 49 compares the whole snapshot after each kind of change with a seed built by hand, so a command records nothing that a seed cannot hold |
| GE2, CK2 (no default notifications), CK8, CK10, AP3: no unit case | No new test | Each is tagged *frozen* or *default* and is held by acceptance cases (1 and 2; 8; 7 and 10; 3, 4, 5, 7 and 12; 16 and 25). The new test of `HOOKS` adds to CK2 that the two notification lists are those of the file, entry for entry |
| CK3 (1) for the entries, CK3 (2), CK4 (3) | Findings 2 and 3, and P3 8 | |
| AP5 (`source_file`), DL5 (the last, not the greatest) | P3 6 and 7 | |
| DL7, held by unit case 45 alone (design review 2, finding 14) | No new test | One test holds it, and fault m56 fails it |
| UT2, the skip itself was not seen | No new test | It needs a run as the user id 0, which no session of this loop makes. Unit case 51 holds what the helper returns |
| UT1, UT4, held by the reading of case 60 | No new test | A search for a call outside `bounded` would be a test of the tests; the reading is the check |

### What was run

All in the worktree, on this Mac, as the user id 502. Logs are under `target/dev2-156/`.

- `scripts/check.sh` on the committed tree `c6bc27d`: exit 0, “all checks passed”. 60 lines `test result`, 2 655 tests passed, 0 failed, 0 ignored (before: 2 652). `pero-api` unit tests: 74 (before: 71; the three new tests). `api_stub_apply`: 38, as before (`check-1.log`).
- `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0 (`clippy-linux.log`).
- The twelve faults m61, m02, m03, m04, m07, m08, m24, m81, m51, m79, m14 and m64: eleven caught, m64 not, as said above.
- The freeze: `git diff --exit-code 707361d HEAD -- tests/acceptance/tests/api_stub_apply` gives no difference, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the nine added files and nothing else.

Not run: anything on Linux (only the linter for the Linux target), anything as root, the other 53 faults of the review, and the measurement of the passes of case 52 (no wait was added or changed).

No process was signalled and none is left. Nothing was pushed and main was not merged.

### Left under `target/`

Scratch of this step, ignored by git and not removed; `cargo clean` in the worktree removes it with the rest of `target/`: `target/dev2-156/edit1.py`, `mutate.py` (the copy), `mutants.tsv`, `mutants-run-1.txt`, `mut/`, `unit-1.log`, `clippy-1.log`, `clippy-linux.log`, `check-1.log`.

## Publish

The publish step, attempt 1. No product code and no test was changed.

- **The merge.** `git fetch origin`, then `git merge origin/main` at `d9be54a` (two merges after the `5fd30e1` that the branch held: 021 and 122). No conflict. The merge commit is `5222208`, on top of `dd23827`.
- **`scripts/check.sh` on the merged tree:** exit 0, “all checks passed”. 61 lines `test result`, 2 692 tests passed, 0 failed, 0 ignored (before the merge: 2 655; the difference is what 021 and 122 brought). `api_stub_apply`: 38. `api_stub`: 59. `api_server`: 48. `skeleton`: 43. Unit tests of `pero-api`: 74. Two lines say that a test did not run with a real name, both of `pero-config` and both because the file system of macOS refuses a name that is not UTF-8 (`config_sources`, case 26, part a; a unit test of the scan). Neither is of this task.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. `cargo build --workspace --locked`: exit 0.
- **The freeze.** `git diff --exit-code 707361dff75d61939427667670e3722eb21f1324 HEAD -- tests/acceptance/tests/api_stub_apply` gives no difference. `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the nine added files of `tests/acceptance/tests/api_stub_apply/` (`main.rs`, `support.rs`, `values.rs`, `callers.rs`, `check.rs`, `apply.rs`, `delete.rs`, `value.rs`, `socket.rs`) and nothing else.
- All on this Mac; nothing was run as root. No process was signalled and none is left (`pgrep -fl pero` finds none).

Left under `target/`, ignored by git and not removed; `cargo clean` in the worktree removes it with the rest of `target/`: `target/publish-156/` (`fetch.log`, `merge.log`, `check-1.log`, `clippy-linux.log`, `build.log`, and the body of the pull request).
