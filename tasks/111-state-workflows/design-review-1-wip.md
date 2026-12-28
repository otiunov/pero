# Design review 1 of 111-state-workflows: work in progress

This review is paused and unfinished. It carries no verdict: the verdict comes with `design-review-1.md`, which is not written yet. Nothing below moves the task. The levels are provisional and may change before the review is finished.

Reviewed: `spec.md` and `test-cases.md` at commit `bf811ed` of `task/111-state-workflows`. Neither file, nor any code or test, was changed by this review.

## 1. What is done

Reading, complete: `spec.md` (all of it), `test-cases.md` (all 67 cases), `notes.md`, the section `## 111-state-workflows` of `docs/open-questions.md`, `docs/concept.md`, `docs/later.md` (for the question of other backends only), 110 (`spec.md`, both reviews, the crate `crates/pero-state/`), 012 (state types and its notes for 111, 221 and 222), 013 (B9 to B11), 014 (AW1 to AW11, L6), 016 (section 7, B21 to B43, sections 11 and 12, its cases 174 to 204), the contract types the task stores and the API types that read them, and the frozen helper of 110 in `tests/acceptance/tests/state_runs/support.rs`.

Checked by running, on macOS with the pinned toolchain, offline, in temporary folders, with no process started and no signal sent:

- A prototype under `target/review-111/proto/`: the values, the three error enums and the trait copied from sections 5.1 to 5.3 of the specification, and a full implementation of AC, RM, RD, SD and AU for `pero_state::FileStore` with the helper semantics of 110. 21 probe tests, all pass.
- JSON examples. E1 `accepted.json`, E1 `audit/0000000001.json`, the audit record 3 of E3 and E4 `paused.json` are byte for byte what `StateFile::to_json` writes for the real contract types, each followed by one line feed. The tree of E1 is exactly the seven entries listed. The narratives of E2, E3, E5 and E6 hold (versions, `v1.yaml` gone, the text of the conflict message, an accept of the same file writes nothing and does not touch `v2.yaml`, the tombstone equals the bytes of the record, 4 and then 5 audit records, version 3 after the return, still paused). The messages of E7 hold. `Y1` and `Y2` are 84 bytes and hash to H1 and H2 as written.
- Error sizes: `ReadWorkflowError` 88 bytes, `ChangeWorkflowError` 88, `WriteWorkflowError` 88 (the designer estimated about 104), `StorageError` 80. For comparison `CreateRunError` is 136. `cargo clippy` on the host and with `--target x86_64-unknown-linux-gnu`: `result_large_err` fires only for a control function that returns `CreateRunError`; none of the three new enums needs boxing or a lint attribute.
- Expected values of the test cases 1, 4, 5, 10 to 14, 16, 17, 20 to 23, 25 to 28, 36 to 39, 41 (in part), 42 to 44, 47 (second half), 48 (first half), 49 and 51 to 59 follow from the statements: asserted in the probes, all pass.
- Coverage, by script over both files: 72 statements (65 numbered and E1 to E7), 67 cases numbered 1 to 67 without a gap, kinds A 51, U 8, C 4, R 4. Every statement has a case and every case names a statement. Without an acceptance case: LY5, GN4, GN12 (R), CR3, CR6 (U), CT1 to CT5 (C or R).
- Frozen tests of 110, by search: the helper matches `StorageError` exhaustively, so the claim of D21 is true; no frozen test restricts the exported names of `pero-state`.

Further facts the probes showed, which the findings below use:

- A failure of the write of `accepted.json` alone can be provoked from outside, with a folder at `.accepted.json.tmp` (014 AW7, AW9): the audit record is gone again and the copy stays. A folder at `audit/.0000000002.json.tmp` makes the audit step fail alone.
- An emptied `accepted.json`: `accept_workflow` and `remove_workflow` both fail with `Document`. A damaged `removed.json`: every later accept of that name fails with `Document`, and `remove_workflow` answers `Ok(None)`.
- After `write_paused_state` with `paused: false`, a removal and a new accept, `ScheduleStatus::new(Some(schedule), state, schedules_on = false)` is active, while a workflow with no paused state is not. `write_paused_state` is refused while the workflow is removed.
- A dangling link at `accepted.json`: `workflow_names` lists the workflow, `accepted_record` answers `None`, `write_paused_state` succeeds.

## 2. Provisional findings

No P0 and no P1 found so far. Two P2 candidates and a list of P3.

**F1, P2 (provisional). A record or a tombstone that cannot be read is a dead end.** Spec D11, A6, AC1, AC6, RM1, CR8 and the note for 221 and 222; concept “Workflow version” and “Preflight check”; `CLAUDE.md`, “Only the daemon knows the file layout” and “All state access goes through the state store interface”; 014 AW11. After a machine crash an empty or cut `accepted.json` blocks its workflow: no run, no accept, not even of the valid file in the space folder, and no removal. A damaged `removed.json` blocks the name for good. No operation of the interface gets past either, so the repair is a person editing below the data root. In 110 `write_run_state` overwrites a damaged `run.json`. Not a P1: the concept’s “keeps the last valid version” is about a failed check, and it promises nothing after a machine crash while the flush (L6) is undecided. What would resolve it: one way through the interface, for example an accept or a removal that succeeds over a record or tombstone that is not a document, with the count recovered from what survives (copy names, tombstone, audit records), while a newer format stays refused; then AC1, AC6, RM1, cases 22, 23, 43 and E7 follow.

**F2, P2 (provisional). One rule for what a removal keeps does not fit a stored resume.** Spec D9, D17, SD1, SD5, RM5, A5, A11; concept “Pausing a workflow”; 016 B33, B34 and its section 11. Keeping the paused state is right for a stored pause and for a removal that the reload sees for one check. For a stored resume in a space whose schedules are off, a deleted and applied-again workflow runs on its schedule at once, which is the run nobody expects that D9 wants to avoid, and the interface gives 221 no way to drop the state on an explicit delete: writes are refused while the workflow is removed and there is no operation that clears. What would resolve it: let the caller of the removal choose (a delete drops, a reload keeps), or add an operation that clears; at the least state the case in A5 and in the notes for the person, 210 and 221. Cases 36, 38 and 47 would freeze the present rule.

P3 candidates, for the backlog:

- After a removal a file that returns with the same bytes gets a new version without a new hash; the doc comments of `AcceptedVersion` and of `created` in the contracts (“1 for the first accepted file”, “the file is its first one”) are no longer literal. A remark for a contracts task.
- A process death between the audit step and the commit leaves an audit record of a change that did not happen, for an accept and for `workflow_deleted`; a later reader of the trail cannot tell it from a real delete and return. The specification should say so.
- A record of a source change does not say which root.
- Section 9 says a failure of the write of `accepted.json` cannot be provoked from outside. It can (see above), so AU6 and AC8 can have acceptance cases for the failure of step 4 and of step 5.
- `StorageError::Inspect` of RD3 has no case.
- One failing look fails all of `workflow_names`.
- GN5 “exists” (something at the path) differs from 016 “has an accepted version”: case 51 writes a pause for an emptied record, and a dangling link behaves in three ways (see above).
- “The daemon is the only writer” is stated (D20, GN12, the doc comment, case 65) and nothing enforces it, as in 110. Repeat it in the note for 113.
- Temporary files of a name that never returns are never removed. A note for 113.
- The note for 222 on healing copies implies one accept call per file at every check.
- The last interval kept over a long absence: 210 decides and can overwrite it after an accept whose `previous` is absent; the window between the accept and that write is 210’s. A note for 210.

## 3. Answers so far to the points of the main session

1. (a) The count going on after a removal agrees with the concept, 012 and 016, which all leave it open. 221 sees `Conflict` with nothing found for any base version after a delete, and `created` with version n + 1 without a base. 222 sees n + 1 when a file returns. (b) See F2 for the pause; the kept last interval neither skips nor repeats an interval after a short removal. (c) The audit meets the concept: the start is in the run context, as 012 passed on, and is pruned with the run, which is a note for the person. “Written before, removed on failure” never leaves a change without a record; it can leave a record without a change (P3 above). (d) See point 6.
2. Process death, walked for every step. A new version: the whole old pair until the rename of `accepted.json`, the whole new pair after it; a stale `v<n>.yaml` or temporary file is harmless and overwritten. An accept of the same hash: the old or the new record, and the copy repair is one atomic write. A removal: the tombstone is written before the record is removed, so the count never falls back; a stale tombstone is harmless. A return: n + 1 from the tombstone. Damage to a copy always heals through the interface. Damage to the record or the tombstone, possible after a machine crash without the flush, is F1. “Blocks until a person acts” does not contradict the concept, so no P1, and it is not acceptable as it stands, so F1.
3. AC2, AC5 and AC6 match B30, B31 (both cases) and B39 3(b) and 3(c) word for word. The comparison belongs in the store: it is a compare-and-set and must be one step with the write.
4. The store has no bulk read. `workflow_names` opens no file and lists damaged workflows; each read fails alone, so the caller (150) decides. 016 defines no answer for a damaged workflow.
5. Stated, not enforced (P3 above). Lightness: nothing kept in memory, nothing read at construction, no scan when idle. The timing probe for 100 workflows has not run yet (section 4).
6. The split is right: 111 stays one coherent pull request and the listing is a task of its own. Board lines confirmed so far: 114 depends on 111; 151 depends on 150 and 114; 150, 210, 221 and 222 need 111 only. To settle when the review is finished: 112, 113 and 114 all edit the same files of `pero-state` (`lib.rs`, `error.rs`, the layout module), so an order among them saves a merge conflict at publish (proposed: 114, then 112, then 113); and whether 200, 231 and 300 name or reach 111.
7. No path is handed out; the interface is file-shaped only in the fields of the errors, as accepted for 110. Nothing forces a change to what 110 froze, and `FileStore` gets no new public method.
8. Counts and coverage as in section 1; the unit cases use the per-store failure switch of 110.
9. It fits one pull request.

## 4. What is still open

- Probes written and not yet run, because the pause came first: cases 15, 18, 19, 24, the rest of 41, 45 and 50, and a timing probe of what a workflow list needs for 100 workflows. Their text is in `target/review-111/pending-probes.rs.txt`, not compiled and not run.
- Acceptance cases not named in section 1 were read against the statements and not run.
- The two open remarks of point 6.
- `design-review-1.md` with the verdict line, the final levels and the section for the person (the flush decision L6 against F1; the audit of a run start being pruned with the run; the kept resume of F2).
- `cargo clean --manifest-path target/review-111/proto/Cargo.toml` for the build output of the prototype.

## 5. Scratch files

All under the ignored `target/` of this worktree; nothing is running, and nothing was written anywhere else.

- `target/review-111/proto/Cargo.toml`, `Cargo.lock` (a copy of the root lock file), `src/lib.rs`, `tests/probe.rs`: the prototype and its probes.
- `target/review-111/pending-probes.rs.txt`: the probes not yet run.
- `target/review-111/proto/target/`: build output of the prototype, about 440 MB, kept so that the review resumes without a rebuild. It goes with `cargo clean --manifest-path target/review-111/proto/Cargo.toml`; the source files above go only with the worktree or by hand.

The designer’s own leftovers are listed in `notes.md` and were not touched.
