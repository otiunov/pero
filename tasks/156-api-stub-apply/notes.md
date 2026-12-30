# 156-api-stub-apply: notes

## Design 1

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
