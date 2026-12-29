Verdict: changes requested

# Design review 1 of 111-state-workflows

Reviewed: `spec.md` and `test-cases.md` at commit `bf811ed`. Two P2 findings are open, 1 and 2. No P0 and no P1. Findings 3 to 10 are P3 and go to the backlog.

The design is sound in its main line: one folder per workflow, the version in the name of the copy, the record as the single commit point, the comparison of the base version inside the accept. Every example and every expected value that could be run was run and holds. The two findings that block are both about what the interface leaves no way to do.

## 1. What was checked by running

A prototype under `target/review-111/proto/`: the values, the three error enums and the trait copied from sections 5.1 to 5.3, and an implementation of AC, RM, RD, SD and AU for the real `pero_state::FileStore` with the helper semantics of 110 and the real contract types. 23 probe tests and one timing probe, on macOS with the pinned toolchain, offline, in temporary folders, with no process started and no signal sent. All pass.

- **JSON examples.** `accepted.json` and `audit/0000000001.json` of E1, the audit record 3 of E3 and `paused.json` of E4 are byte for byte what `StateFile::to_json` writes for the real types, each followed by one line feed: names, order, absent members. The tree of E1 is exactly the seven entries listed. The narratives of E2, E3, E5 and E6 and the messages of E7 hold. `Y1` and `Y2` are 84 bytes and hash to H1 and H2.
- **Error sizes.** `ReadWorkflowError`, `ChangeWorkflowError` and `WriteWorkflowError` are 88 bytes each (the designer estimated about 104 for the third); `StorageError` is 80, `WriteStateError` 120, `CreateRunError` 136. `cargo clippy` on the host and with `--target x86_64-unknown-linux-gnu` reports `result_large_err` only for a control function that returns `CreateRunError`. So D21, CT4 and the last line of section 5.3 hold: nothing is boxed and no lint attribute is needed.
- **Test cases.** The expected values of the acceptance cases were asserted in the probes and follow from the statements: all of them but the cases 6 and 7 and parts of 45, 47 and 48, which follow by reading. Every call of the probes is polled once and is ready, which is case 2. By script: 72 statements (65 numbered, E1 to E7), 67 cases without a gap, kinds A 51, U 8, C 4, R 4; every statement has a case and every case names a statement. The unit cases use the per-store switch of 110 (`set_fault`), which exists as they need it.
- **Costs.** In a debug build, what a workflow list needs for 100 workflows (the names, and for each the record, the copy, the paused state and the last interval) takes 7 to 9 ms; a first accept 0.7 ms; an accept of the same file 0.05 ms. The table of section 2 counts the file operations correctly, and the task needs no new helper (section 4).
- **What 110 froze.** The helper of 110 matches `StorageError` without a wildcard, as D21 says, and no frozen test restricts the names that `pero-state` exports.

## 2. Findings

### 1. P2. A record or a tombstone that is not a document is a dead end, and the repair by hand lets the version count fall back

Specification: D11, A6, AC1, AC6, RM1, CR8, E7, the note “221 and 222” of section 12, cases 22, 23 and 43. Concept “Workflow version” (“the accepted copy stays and keeps running until a valid file arrives”); `CLAUDE.md`, design rules (“The folder is the source of truth”, “Only the daemon knows the file layout”, “All state access goes through the state store interface”); 014, AW11 and B8; 110, A2 (“A write replaces the document”).

After a crash of the machine, with no flush, `accepted.json` can be empty. No operation of the interface then gets past it: `accept_workflow` refuses the valid file of the space folder, `remove_workflow` refuses too, and a damaged `removed.json` refuses every later accept of the name while `remove_workflow` answers `Ok(None)`. 221 and 222 are told to decide what the daemon does and are given nothing to do it with. The one repair is a person who edits below the data root, and removing the file by hand makes the next accept start at 1, or at the number after an older tombstone (probe: the versions 1, 2, 1 in one trail), which is what D8 exists to prevent. Everything else that a crash can damage heals through the interface: the copy by AC4, the two small documents by their write, the run state of 110 by its write.

What would resolve it: one way through the interface, at least an `accept_workflow` that succeeds over a record or a tombstone that is not a document (`ReadError::Invalid`), with the base of the number taken from what survives (the copy names, the tombstone, the versions in the audit records), while a newer format stays refused. AC1, AC6, RM1, CR8, A6, E7, the note for 221 and 222 and the cases 22, 23 and 43 then follow.

Why not P1: “keeps the last valid version” speaks of a file that fails the check, and that holds at every point of a process death (CR1). The concept promises nothing for a file after a crash of the machine, and 014 says so with a decision that is still the person’s. A fall back to `removed.json` or to an earlier record is not demanded and would not be right: the earlier copy is gone, by the concept’s own rule that only the latest is kept.

### 2. P2. The one rule of D9 also keeps a stored resume over an explicit delete, and the interface lets no caller decide otherwise

Specification: D9, D17, GN10, RM5, SD1, SD5, A5, A11, E6, cases 36, 38 and 47. Concept “Pausing a workflow” (the default of a space; “In a space with schedules off, the developer resumes only the workflows under test”) and “Development on a shared machine” (a personal space is API-managed); 016, B33, B34 and the note for 111 in its section 11 (“decided by 111 with 221 and 222”; the advice speaks of a removal by the reload only).

The reason of D9 holds for the reload and for a stored pause. A state with `paused: false` returns as well. In a personal space, API-managed and with schedules off, a workflow that was resumed, deleted and applied again is active at once (probe: `ScheduleStatus::new` gives `active` true where a workflow of that space without a state is inactive), so it starts on its schedule: the run that nobody expects, which D9 itself names as the worse outcome. The kept last interval adds to it after a long absence, since the most recent missed run fires (concept “Intervals and memory between runs”) unless 210 writes over it in time. 221 cannot decide otherwise for the delete command: the writes are refused while the workflow does not exist, and no operation drops a paused state or a last interval.

What would resolve it: let the caller of the removal say what goes with the workflow (the delete command drops the paused state and the last interval, the reload keeps them), or give an operation that drops them; GN10, RM5, SD5 and the cases 36, 38 and 47 follow. If the one rule stays, the interface should still leave 221 the means, and A5 should name the case of the resume, with a note for the person.

### P3, for the backlog

3. **P3. A file that returns gets a new number for the same bytes.** D8, RM6; concept “Workflow version”. After a removal by the reload that lasted one check, the case D9 cites, the same bytes come back as the version n + 1, so one file has two numbers in the history. The doc comments of the contracts (“1 for the first accepted file”, `Created`: “the file is its first one”) are no longer literal after a delete. Say so in D8 and add a remark for a contracts task to section 12.
4. **P3. The trail cannot tell three things apart.** AU5, CR2, CR6; 012, the audit event. A record that takes another source, the repeat of a call after a death, and a record whose change never happened all read `workflow_accepted` with the same version and hash, and the event has no member for the root. Say so in CR6, and add a remark for a contracts task.
5. **P3. The failure of the write of `accepted.json` can be provoked from outside.** Section 9, last bullet; AC8, AU6; 014, AW7 and AW9. A folder at `DIR/.accepted.json.tmp` makes that write fail alone, and one at `DIR/audit/.0000000002.json.tmp` the audit step (probe). So the removal of the audit record after a failed change, which for an accept only the unit cases 31 and 34 cover, can have acceptance cases; correct the sentence.
6. **P3. One look that fails takes the names of the whole space.** RD3, RD4; 110 design review 1, finding 8. `StorageError::Inspect` of RD3 fails `workflow_names` for every workflow, which “harms no other” of RD4 does not cover, and no case reaches it. List the name anyway, or say why not.
7. **P3. “Exists” has two meanings at the edges.** GN5, RD1, SD1, case 51; 110 code review 1, finding 11; 016, B33. For a link that leads nowhere at `accepted.json`, `workflow_names` lists the workflow, `accepted_record` answers `None` and `write_paused_state` succeeds (probe). For an emptied record a pause is written (case 51) while the answer that B33 owes cannot be built. State which rule holds for a link, and add the second to the note for 150.
8. **P3. The note for 222 says two things.** Section 12. The reload “calls the store only for a file that is new, changed or moved” and also calls `accept_workflow` “also when the record has not changed” to write a damaged copy anew. An accept for every file at every periodic check reads every copy every half minute. Say when the healing call is made, for example after a read reported `CopyMissing` or `CopyHash`, or by the reload command only.
9. **P3. The note for 210 leaves out how the scheduler learns of a return.** Section 12, SD5; concept “Intervals and memory between runs”. A kept last interval neither skips nor repeats an interval after a short removal, and after a long one it lets the most recent missed run fire. Say that an accept without `previous` for a name that has a last interval is the mark of a return, that 221 and 222 hand it on, and that the time between the accept and the new last interval is 210’s to cover.
10. **P3. What a name that never returns leaves.** CR4, CR7, RM1, the note for 113. CR4 says a copy left by a death before the cleanup of a removal goes with “the next accept or the next removal”; a removal of a workflow that does not exist changes nothing, so only an accept removes it. Correct the sentence and add the copy and the temporary files to what the note for 113 lists.

## 3. The points of the main session

1. **The four answers.**
   - (a) The count going on agrees with the concept, 012 and 016, which all leave it open: B31 gives “1 for a workflow that never existed” and says nothing of one that was removed. 221 sees `Conflict` with nothing found for every base version after a delete, and `created` with the version n + 1 without one. 222 sees n + 1 when a file returns, also with the same bytes (finding 3).
   - (b) A pause that returns is what a person expects after a removal by the reload, and it is the safe direction: visible, and no run. A resume that returns after an explicit delete is not (finding 2). The kept last interval makes the scheduler neither skip nor repeat an interval; its risk is one unexpected run after a long absence (findings 2 and 9).
   - (c) The audit meets the concept: “who changed” is every write and every removal of the record, and “who started” is in the run context, which 012 left to this task. “Written before, removed on failure” never leaves a change without its record at any point of a process death. It can leave a record without a change, which CR6 says; a reader cannot tell it from a real one (finding 4).
   - (d) See point 6.
2. **CR1 to CR8.** Walked for every step, for the death of the process:
   - A new version: the whole earlier pair until the rename of `accepted.json`, the whole new pair from then on. A copy that no record names and a temporary file are harmless and are written over by the same call made again, which takes the same number.
   - The same file: the earlier record or the new one, each whole; the repair of the copy is one atomic write.
   - A removal: the tombstone is written before the record is removed, so the count never falls back; a tombstone beside a record is not read.
   - A return: the number after the tombstone, and the same again after a death before the record is written.
   - A reader and the next start find a whole pair or no workflow at every one of these points. No point leaves a record without its copy.
   - After a crash of the machine: damage to a copy, a paused state, a last interval or an audit record heals or is passed over through the interface. Damage to the record or the tombstone does not: finding 1. “Blocks until a person acts” does not contradict the concept, so it is no P1; it is not acceptable as the only way out, so it is a P2.
3. **`accept_workflow` against 016.** AC2 is B30 word for word, AC5 is case 2 of B31 and step 3 (b) of B39 (the `source_file` only when the call has one is exactly “`source_root` at most” for an apply), AC6 is case 1 and step 3 (c), RM is B32. The store knows the hash and the base version and nothing of the API’s rules (GN11, SD2). The comparison belongs here: it must be one step with the write, and a backend that waits could not give that to a caller that reads and then writes.
4. **Reading.** The store has no bulk read, so one damaged workflow cannot fail a list inside the store: `workflow_names` opens no file and lists a damaged workflow, and each read fails for its workflow alone (RD4), with the narrow exception of finding 6. 016 defines no answer for a damaged workflow; the advice for 150 in section 12 is the simplest that does not contradict it.
5. **One writer.** Stated in D20, GN12, the doc comment of the trait and the reviewer case 65; enforced by nothing, as in 110. The note for 113 tells prune to leave `workflows` alone, which is enough for the first version. Lightness holds: nothing in memory, nothing read when a store is made, nothing scanned when idle.
6. **The split.** Right. 111 without the listing is one coherent pull request, and the listing, with paging, the unfinished runs, damaged runs and a prune that removes folders under it, is a task of its own. The board lines are in section 5.
7. **The interface.** No path is handed out, and nothing is file-shaped but the `path` members of the errors, as accepted for 110. `accept_workflow` as one compare-and-set call and `workflow_names` suit a database as well. Nothing forces a change to what 110 froze, and `FileStore` gets no new public method.
8. **Test cases.** Counts, coverage and kinds as in section 1. The acceptance cases can be written from the specification alone. Findings 5 and 6 name the two gaps.
9. **Size.** It fits one pull request, smaller than that of 110.

## 4. For the person

- **The flush (014, L6 and B8).** The designer’s note in `docs/open-questions.md` stands. One thing to add: the earlier copy is removed in the same call that accepts the new one (AC7, step 6). After a crash of the machine shortly after an accept, the new copy can be empty while the earlier one is already gone; in an API-managed space the text is then nowhere below `workflows`, only in a run folder of an earlier version or in the developer’s clone. Finding 1 does not depend on the decision: a flush makes the dead end rare and does not open it.
- **Delete and the pause (finding 2).** Whether `pero delete` forgets a pause, a resume and the last interval is a decision the concept does not take.
- **The audit trail.** Who started a run is in the run and goes when `pero prune` removes it, and the trail of a workflow has no retention and no command (the designer’s note).

## 5. For the board

- `114-state-history`: depends on 111. By content it needs 110 and 013 only; 111 is there for the order in the crate, since both edit `lib.rs`, `error.rs` and the layout module. Its design can be written before 111 is merged.
- `151-api-runs`: depends on 150 and 114.
- `113-state-prune`: depends on 110, 111 and 114. Corrected: 114 added. The two meet at a run folder that is removed while a page is read, and both walk `runs/<space>/<workflow>/` by folder names; with 114 first, 113 designs against a listing that is fixed and may use it.
- `112-state-logs`: depends on 111 and 015, as it does. It edits the same three files as 113 and 114, so no two of the three should be in development at once; the simplest is to add 114 to its line.
- 150, 210, 221 and 222 need 111 only: confirmed.
- To check on the board, which this session did not read: 200 needs 111, because a run starts from `accepted_workflow` (the note for 200), and 300 replaces the stub store by `FileStore` with both traits.

## 6. Scratch files

Under the ignored `target/` of this worktree. The build output of the prototype was removed with `cargo clean` on its own manifest; nothing is running.

- `target/review-111/proto/Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `tests/probe.rs`: the prototype and its probes. They run with `cargo test --offline --manifest-path target/review-111/proto/Cargo.toml`, and may serve design review 2.
- `target/review-111/pending-probes.rs.txt`: probes written down during the pause, now part of `tests/probe.rs`.

They go with a `cargo clean` of the worktree or with the worktree itself.
