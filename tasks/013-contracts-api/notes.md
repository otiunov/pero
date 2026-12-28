# Notes: 013-contracts-api

## Paused (design, iteration 1)

The person asked for a pause before the design was finished. The commit that holds this note is work in progress: the design is not ready for design review.

Done:

- `spec.md`: a complete draft, sections 1 to 12. The task is split: 013 keeps the API frame and the run group; the workflow group and the daemon group are proposed as `016-contracts-api-workflows-daemon` (section 11).
- `test-cases.md`: a complete draft, cases 1 to 94 with the coverage table.
- Every expected value in both files was checked against a throwaway prototype, except the last edit, described in step 1 below.

Still to do, in this order:

1. Re-read both files after the last edit, which was applied but not checked:
   - `test-cases.md`: the case on the two lookup functions now expects the same `read_only` and `level` as the table entry, not pointer equality; cases 24, 27 and 66 use a member named `colour` where they used `x`; case 27 now points to "the message of case 61" where it pointed to case 62 (confirmed: case 61 is the case that states the message for a workflow given without a space); in case 66 match the listed member names (`colour`, `interval`, `run_id`, `params`, `step`) to the seven request types; the wording of the `needs` lists in the case on `RunDetail::new` and of case 54 was shortened.
   - `spec.md`: one sentence was added to the statement on reading a request, the one that begins "For a member the type does not have and for a missing required member". Confirm it against the prototype with a member other than `x`.
   - Then check once that the statement numbers, the example names and the section references agree between the two files.
2. Append a `## 013-contracts-api` section to `docs/open-questions.md`, in the form of that file, with the questions and assumptions A1 to A19 of section 12 of `spec.md`, with the same numbers. Add two notes: with `float_roundtrip` on, the exception in assumption A11 of 012 no longer occurs and statement J3 of 011 holds in every build; and how a client learns which spaces exist is passed to 016. The file has not been touched yet.
3. Run `cargo clean` at the root of this worktree, with a time limit, to drop the prototype (see "Leftovers").
4. Remove this "Paused" section, commit, and report to the main session: the head commit, the main decisions, the split, the assumptions added, the leftover paths. The report must also say that the developer of this task changes the root `Cargo.toml` (the feature `float_roundtrip` of `serde_json`) and adds two sentences to "Technical decisions" in `CLAUDE.md`, as section 3 of `spec.md` specifies. The designer changed neither file.

Nothing outside `tasks/013-contracts-api/` has been changed in the source tree. No background command is running.

## Leftovers

- `target/design-013/` in this worktree: the prototype crate and its build output. It is inside the ignored `target/` folder and goes away with `cargo clean` at the root of the worktree (step 3). Until then it stays.
- `/private/tmp/claude-502/s/192299795534/scratchpad/`: scratch files of the design session in the system temp directory (`spec-part1.md`, `spec-part2.md`, `proto-out.txt`, `proto-out2.txt`, `dump/`). Only `rm` can delete them, so they stay in place.
