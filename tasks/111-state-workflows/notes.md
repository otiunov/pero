# 111-state-workflows: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 111-state-workflows` of `docs/open-questions.md`.

What was checked, and what was not:

- Nothing was built and no check was run for this design: no prototype, no `cargo` command, no `scripts/check.sh`. The design changes no code.
- The only command besides reading was `shasum -a 256` over the two example texts `Y1` and `Y2` of the specification (section 8), for the two hashes that the examples and the test cases quote.
- The storage facts that the statements rely on were not probed again. They are the ones that the frozen acceptance tests of 110 already fix on both systems: a read below a plain file and a read of a folder are a `StorageError::Read`, a listing of a plain file is a `ListFolder`, a look below a plain file is an `Inspect`, and a write onto a folder is a `Write`.
- The JSON texts of the examples E1, E3 and E4 were written by hand from the form that `StateFile::to_json` gives (pretty JSON with two spaces and one line feed at the end, the members in the order of the type). The cases 9 and 46 compare them with what the store writes, so a slip in an example shows there and is a finding against the specification, not against the code.
- The sizes of the three new error enums were counted from the fields, not measured (decision D21): about 104 bytes at most, the size of `WriteStateError`, below the 128 bytes at which the linter refuses an error of a plain function. If the linter reports one of them all the same, that is a finding for the design, because boxing a field changes what the frozen tests compile against. It is not answered with a lint attribute (CT4).

The split: the listing of the run history is not designed here. Section 12 of the specification suggests `114-state-history` and records, as advice, what this design would have decided for it.

## Design, iteration 2

Started from `design-review-1.md` (changes requested: two P2, eight P3). Changed: `spec.md`, `test-cases.md`, this file, and the section `## 111-state-workflows` of `docs/open-questions.md`. No code, no test and no contract was changed.

### How each finding was resolved

1. **P2, a record or a tombstone that is not a document is a dead end. Closed.** New decision D23, new statement group DM1 to DM7, assumption A13.
   - *Damaged* is defined narrowly: the file is there and reading it gives `ReadError::Invalid` (empty, cut short, not JSON, of another kind). A newer format, a whole record of another place and a refused read are not damaged and stay refused (DM1, DM6).
   - `accept_workflow` without a base version succeeds over a damaged record and beside a damaged tombstone. The number is taken from what survives, as the review asked: the greatest version among the readable tombstone, the copy names in the folder and the readable audit records (the *surviving count*, DM2 to DM4). With a base version the call is refused with `Document`, because the base cannot be compared (AC2).
   - `remove_workflow` removes a damaged record too. The tombstone is now always the bytes that were read from `accepted.json`, so a damaged record leaves a damaged tombstone, and the audit record of the removal carries the count for the accept that follows (RM2, DM5).
   - Both answers say that it happened, for the log of the daemon: `Acceptance` has the new member `damaged: Option<String>`, and `remove_workflow` returns the new enum `Removal` with `Absent`, `Removed(record)` and `RemovedDamaged { path, version }`.
   - The version count does not fall back as long as a copy name, a readable audit record or a readable tombstone names the last version (DM7, case 70, which repeats the reviewer’s probe: the versions are now 1, 2, 3). It can leave a number out.
   - No fall back to an earlier copy, as the review said. Not changed: a tombstone that is *missing* still lets the count start at 1. The count is looked for elsewhere only when a file says that there was one, which keeps CR1, CR2 and CR5, and with them the cases 29 and 57 for a first accept that was interrupted, as the review confirmed them. CR8 says what is still not given back.
   - Also changed for it: D11, A6, AC1, AC2, AC3, AC6, AC9, RM1, RM4, AU5, CR8, the new CR9, E7, the notes for 221, 222 and 300, and the cases 22 and 23.
2. **P2, the one rule of D9 keeps a stored resume over an explicit delete. Closed, with a question for the person.** New decision D24, new statements SD6 and SD7, assumption A14, A5 revised.
   - Two new operations, `remove_paused_state` and `remove_last_interval`. Each removes one document, whether or not the workflow exists, answers `Ok(())` when there is none, and writes no audit record. `remove_workflow` itself still keeps both documents.
   - So the store makes both answers possible. Whether `pero delete` forgets a pause, a resume and the last interval is not decided silently: it is a question for the person in `docs/open-questions.md`, with the assumption that the delete command forgets both and the reload keeps both (A5). The note for 221 says how: the two removals after `remove_workflow` has answered, never before it, and also when the answer is `Removal::Absent`.
   - Two operations and not an argument of the removal, because each is one file operation with one outcome, so no call both removes the workflow and fails; and 210 can use the second one alone.
   - Also changed for it: D9, D17, GN10, GN12, RM5, SD5, AU4, E6, the notes for 150, 210 and 221, the layout table, and the cases 4 and 36 to 38. New cases 72 to 74.
3. **P3, a file that returns gets a new number for the same bytes. Closed.** D8 says so and why it is the harmless direction. Section 12, “Contracts”, has a remark for the contracts owner on the doc comments of `AcceptedWorkflow::version` and `ApplyOutcome::Created`. No contract is changed here.
4. **P3, the trail cannot tell three things apart. Closed as a statement, left as a fact.** CR6 names the three kinds of record and says that the event has no member for the source root. Section 12 has a remark for the contracts owner, and the note for the person on the audit trail says it too. The store cannot change it: the event type is a contract.
5. **P3, the failure of the write of `accepted.json` can be provoked from outside. Closed.** Section 9 is corrected, and the new acceptance cases 75 and 76 cover AC8, AU6 and RM3 with a folder at the temporary name of the write. The unit cases 31 and 34 stay for what cannot be provoked from outside.
6. **P3, one look that fails takes the names of the whole space. Closed.** `workflow_names` now lists the name when the look at its `accepted.json` fails, so `ListFolder` is its only error (RD3, RD4). New unit case 78, which reaches the failed look with the switch of L4.
7. **P3, “exists” has two meanings at the edges. Closed.** GN5 states the rule for a link that leads nowhere at `accepted.json`, method by method, and the new case 77 checks it. The note for 150 has the second half: pause and resume read `accepted_workflow` first and write nothing for a workflow whose record cannot be read.
8. **P3, the note for 222 says two things. Closed.** The note now says one: the healing call is made by the reload command, for every workflow file of the space, and not by the periodic check, which stays at one read per file. Whether the check also heals a workflow that a read has reported is 222’s decision.
9. **P3, the note for 210 leaves out how the scheduler learns of a return. Closed.** The note says it: an accept with no `previous` for a name that has a last interval, handed on by 221 and 222; the time between the accept and the new last interval is 210’s to cover; and `remove_last_interval` is there to start afresh.
10. **P3, what a name that never returns leaves. Closed.** CR4 no longer names a cleanup by a removal, which cannot happen (RM1). The note for 113 lists the copy that no record names and the temporary files.

### What changed in the two files

- Decisions: D8, D9, D11 and D17 revised; D23 and D24 new. Assumptions: A5 and A6 revised; A13 and A14 new.
- Interface: `Acceptance` has one more member, `remove_workflow` returns `Removal`, and the trait has twelve methods, two of them new. No variant, no field and no message of the three error enums changed; only the doc comment of `ChangeWorkflowError::Document` is narrower.
- Statements, new: DM1 to DM7, SD6, SD7, CR9. Changed: GN5, GN10, GN12, AC1, AC2, AC3, AC6, AC9, RM1 to RM5, RD3, RD4, SD5, AU4, AU5, CR4, CR6, CR8, LY4, and the rows of the layout table for `removed.json`, `paused.json` and `last-interval.json`.
- Examples: E5 and E6 name the new answers, and E7 is rewritten for the damaged record. E1 to E4 and their JSON texts are untouched.
- Section 12: the notes for 113, 150, 210, 221, 222 and 300 and the note “221 and 222” are rewritten; “Contracts” has five remarks and still asks for no contracts task.
- Test cases: 79, of which 61 are acceptance cases (A), 10 unit cases (U), 4 commands for the integration tester (C) and 4 points for the code reviewer (R). The numbers 1 to 67 are kept.
  - Changed: 1 and 2 (twelve methods, `Removal`); 4 (the two removals create nothing); 22 (the seven contents with a base version, and the three that are not damaged without one and through the removal); 23 (a damaged tombstone is counted past, one of a newer format or of another place is refused); 36, 37, 38 and 40 (the answers are `Removal` values); 64, 65 and 66 (what the code reviewer reads).
  - New: 68 to 71 (A) and 79 (U) for a damaged record or tombstone; 72 to 74 (A) for the removal of the two small documents; 75 and 76 (A) for a write that fails alone; 77 (A) for the link; 78 (U) for a look that fails.
  - Every statement has a case and every case names a statement; a script over the two files confirmed it.

### What was built and run, and what was not

Built, as scratch code outside the source tree and never committed:

- `target/design-111-2/proto/`, a copy of the reviewer’s prototype `target/review-111/proto/` (the package name is still `review-111-proto`). It depends on the real `pero-contracts`, `pero-platform` and `pero-state` of this worktree by path. `src/lib.rs` was changed to the interface and the behaviour of this iteration: `Acceptance::damaged`, `Removal`, the surviving count, the removal that writes the bytes it read, `remove_paused_state`, `remove_last_interval`, and `workflow_names` that lists a name when the look fails. `tests/probe.rs` holds the reviewer’s probes, adapted to the new answers, and new ones. The reviewer’s own folder `target/review-111/` was not changed.

Run, on macOS, offline, in that prototype only:

- `cargo check --offline --manifest-path target/design-111-2/proto/Cargo.toml`: it compiles. The only warnings are those of `async_fn_in_trait`, which the workspace allows.
- `cargo test --offline --manifest-path target/design-111-2/proto/Cargo.toml`, last run after the last change of the probes: 31 passed, 0 failed, 1 ignored (the timing probe of the review, not run again).
  - The reviewer’s probes still pass with the new answer types: the JSON texts of E1, E3 and E4 byte for byte against the real contract types, the messages of section 5.3, and the expected values of the cases they covered in review 1.
  - The probes of the cases 22 and 23 were rewritten for the new behaviour, and probes were added for the new acceptance cases. Together they assert the expected values of these cases: an accept over each of the four damaged contents, with the bytes of every file and the reads after it (case 68); the surviving count source by source, with what gives no number, the overflow and the failed listing (case 69); no fall back, in the three starts of case 70; a removal over a damaged record and the return after it (case 71); the two removals, the scenario of finding 2 with `ScheduleStatus::new` of the real contracts, and their three failures (cases 72 to 74); a folder at the temporary name of the record and of the audit record, for an accept and for a removal (cases 75 and 76); the link (case 77); the seven contents of case 22, with a base version and without one, and the tombstones of case 23; E7 on the tree of E2, with the two messages of the refused call.
  - Two details differ between a probe and its case and change no expected value: the third start of case 70 is probed with the accept at `T(3)` where the case says `T(4)`, and the second removal of case 71 with `T(4)` where the case repeats `T(3)`.
- `cargo clippy --offline --manifest-path target/design-111-2/proto/Cargo.toml`, for the host and once more with `--target x86_64-unknown-linux-gnu`: `result_large_err` is reported for one function only, the control function of the review that returns `CreateRunError` (136 bytes), and for no function that returns one of the three enums of this task. The size probe prints 88 bytes for each of the three, 80 for `StorageError` and 120 for `WriteStateError`, on macOS on ARM. Both runs were repeated on the final state of the prototype.
- Afterwards `cargo clean --offline --manifest-path target/design-111-2/proto/Cargo.toml`, which removed the build output of the prototype.

Not run:

- `scripts/check.sh` and every `cargo` command of the workspace itself. The design changes no code of the workspace.
- Anything on Linux. The run of clippy for the Linux target only checks the code for that target; no test ran there. For case 74 this means: that the removal of a folder fails is fixed on both systems by case 40 of 110, which uses the same helper; that a removal below a plain file fails, and does not read as “nothing there”, was probed on macOS only. On Linux it rests on the same system error, “not a directory”, that the frozen tests of 110 fix for a read and for a look below a plain file.

Worked out by hand only:

- The unit cases 78 and 79, and the other U cases as before: the prototype has no failure switch. Case 79 was walked step by step against DM3, DM5, AC7, AC8, RM2 and RM3. Three of the states that it passes through were built by hand in the probes and behave as the case says: a copy `v3.yaml` left beside the damaged record (the next accept takes the version 4), an empty tombstone beside the damaged record, and that with the audit record of a removal that did not happen.
- The file operations of the row of the cost table for the damaged path (2 listings, 1 read of the tombstone, 1 read per audit record): counted from DM2, not measured.
- The reviewer cases 64 to 67: they are read in the code that does not exist yet.

### For the person and for the board

- For the person, in `docs/open-questions.md`: the new question whether `pero delete` forgets the pause, the resume and the last interval (assumption: it does, and the reload does not); the note on the flush, rewritten, with the reviewer’s point that the earlier copy is removed in the same call; the note on the audit trail, with the three kinds of record that read alike.
- For the board: nothing new. The lines of design review 1, section 5, hold, and the specification says so above its own table. The task is still one pull request.
- For the contracts owner: the five remarks of section 12, “Contracts”. None is needed for this task.

## Leftovers

Three scratch files of iteration 1 in the system temporary directory, which only `rm` could remove; they hold the example texts and nothing else:

- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/y1.yaml`
- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/y2.yaml`
- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/empty.yaml`

Four scratch files of iteration 2 under the ignored `target/` of the worktree, which only `rm`, or a `cargo clean` of the whole worktree, could remove. They may serve design review 2, like the reviewer’s own in `target/review-111/`:

- `target/design-111-2/proto/Cargo.toml`
- `target/design-111-2/proto/Cargo.lock`
- `target/design-111-2/proto/src/lib.rs`
- `target/design-111-2/proto/tests/probe.rs`

Nothing is running. Nothing in the worktree was written outside `tasks/111-state-workflows/`, the section of `docs/open-questions.md` and these scratch files.
