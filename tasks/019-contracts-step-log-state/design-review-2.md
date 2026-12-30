Verdict: approved

# 019-contracts-step-log-state: design review 2

Reviewed at 97dbbe1 (design 2), one commit on 6d0e5c0 (design review 1), on main 29ab853: the whole of `git diff 6d0e5c0 HEAD`, which changes `spec.md`, `test-cases.md`, `notes.md` and the section `## 019-contracts-step-log-state` of `docs/open-questions.md` and nothing else. Read again for this pass: S2, S3, F7 to F11, V2 and section 10 of the 012 specification; section 10 of 120; Q1 of 110; HE3 of 114; DM1 to DM6 of 111; PS6, PS8 and A3 of 113 on its branch; the board on its branch.

This review is also the specification review of the twelve places of `tasks/012-contracts-state/spec.md` (section 8) and of the seven lines in frozen acceptance files of 012, 020 and 110 (section 9.1), and of the same line for a literal that appears before the merge (section 9.4). They are approved as the tables give them: file, line, old text, new text.

The one blocking finding of review 1 is closed, and so are the six P3. No P0, P1 or P2 is open. Three new findings are P3; none asks for a change before the acceptance step. The rulings of review 1 on the eight matters stand.

## What was run

All scratch is under `target/dr2-019/` in the worktree. Nothing in the source tree was written except this file.

1. **The difference.** `git diff --stat 6d0e5c0 HEAD`: four files. `git diff --quiet main HEAD -- tests crates`: exit 0. `docs/open-questions.md` differs from main by one hunk, the task’s section, appended at line 690.
2. **The twelve edits, applied.** `apply012.py` takes the nineteen fenced blocks of section 8 and applies them to the 012 specification of main in a scratch copy. Every old text occurs exactly once (lines 42, 43, 53, 89, 662, 1071, 1082), and so does every line after which something is added (lines 3, 454, 470). `git diff --no-index -U0`: 11 hunks; `--numstat`: 29 added, 7 removed; 5 of the added lines are empty. The rows of S2 and S3 share the hunk `@@ -42,2 +44,2 @@`. The result is byte for byte the designer’s `target/design2-019/012-spec-after-019.md` (`cmp`, exit 0). The new texts of T1, T2, T12 and T10 hold no `|` and no line break, so each cell stays one cell.
3. **The blocks, against c022798.** The same script compares each fenced block of section 8 with design 1. Identical: T2 old, T3 old and new, T4 old and new, T5, T6, T7, T8, T9 old and new, T10 old, T11 old and new. Changed: T1, T2 new, T10 new. New: T12 old and new. In section 9.1 the nine lines of the table (head, rule, seven rows) are identical; the sentence under the table became the paragraph that finding F2 asked for.
4. **The test cases.** The rows 1 to 23 of `test-cases.md` have the same SHA-256 at 6d0e5c0 and at HEAD. The file has 39 rows, numbered 1 to 39 without a gap: 20 A, 3 U, 9 R, 7 C.
5. **The event.** `git cat-file -e main:tasks/300-assembly/spec.md` and the same for `HEAD`: exit 128 each, with “path 'tasks/300-assembly/spec.md' does not exist”. For `main:tasks/012-contracts-state/spec.md` the command exits 0. For each of the 27 task folders on main, the first-parent commit that added its `spec.md` is the commit of that same task: 27 of 27.
6. **The board**, read with `git show board:tasks/board.md`: 300-assembly depends on 122, 123, 133, 136, 153, 161, 203, 212, 222, 232, 018 and 157; 123 on 121 and 019; 024 on 019 and 113.
7. **The frozen lines.** `grep -rn "StepResult {" tests crates --include="*.rs"`: 25 hits on this head. With `git grep` on the branches in flight: 25 on 113, 135, 156, 160 and 220, and 26 on 122, as in review 1. The seven lines of section 9.1 were read again at their line numbers on main.
8. **The readers of state documents.** `grep -rn "ReadError::"` over the crates, outside `pero-contracts` and outside tests: on this branch only `crates/pero-state/src/file/workflows.rs` (lines 212 and 213) treats `Invalid` and `Unsupported` differently; on the branch of 113 also `crates/pero-state/src/file/prune.rs` (lines 257 and 258). In `crates/pero-contracts/src/state/` there is no `untagged`, no `serde(other)`, no `flatten` and no `alias`.
9. **Trial merges** with `git merge-tree --write-tree` against the branches of 122 and 113: exit 0, no conflict. The command changes no ref, no index and no file of the tree; it leaves unreachable objects in the object store.

Not run: no build and no probe in this pass. That an older build answers `Invalid` for a member or an enum text it does not know is taken from the probe of review 1 (`target/dr1-019/probe/run.out`) and from the frozen cases 16, 17 and 30 of 012, not measured again. `scripts/check.sh` was not run, because the branch changes no file that it checks. The acceptance crate was not compiled with the seven lines and the member. The twelve edits were applied to a scratch copy only.

## The findings of review 1

| Finding | State | How it was checked |
| --- | --- | --- |
| F1 (P2), the window ends at “the first release of Pero” | Closed | T2 names the merge of task 300-assembly into main and the file by which a session sees it. D6, D7, F2, section 7, T1, T10, A2, A5 and the open question name the same event. `grep` finds “first release” once in `spec.md` (section 7) and once in the open question, both where they report the finding, and nowhere in `test-cases.md`; in `notes.md` it stands in the record of design 1, which is marked as such. Cases 28, 31 and 39 hold F2. Matter 1 below |
| F2 (P3), “no expected value changes” | Closed | D12, the paragraph under the table of 9.1, A6, case 29, the note for the acceptance test author and the open question say that line 1 changes the expected value of case 44 of 012, and that the six literal lines change none |
| F3 (P3), the rollback | Closed | Section 7 has three ways to builds that meet and a table of five rows, which is the table of review 1. A5, the open question and the note for 300, 301 and 232 name the rollback |
| F4 (P3), the cost of version 2 | Closed | Section 7, point 3, “If the person refuses”, A2 and the open question: no second reader; a version argument for `state_file!`, the `format` of a value read from an older file, the frozen cases of 012, and an older daemon that reads no result of a newer wrapper |
| F5 (P3), three points in the texts for 012 | Closed | T1 says “a parenthesis each in S2, in S3 and in the note for 120”; the last clause of T2 is a condition (“when every document written before the addition still reads, as the same value”); S3 is marked by T12 |
| F6 (P3), two counts | Closed | Case 28 names seven rows and items, and they are seven. Section 9.4, `notes.md` and `test-cases.md` say 25 hits, of which 11 are complete literals; item 7 above |
| F7 (P3), three more sentences of 121 | Closed | The note for 123 in section 13 names J5, D15, LIM13 and A13 of 121 |

## Rulings on the four matters

### 1. The event: checkable and stable

**Checkable: yes.** A task folder reaches main only with the pull request of its task (`CLAUDE.md`, “Merge”), and main takes nothing but pull requests. So far that has held without exception (item 5: 27 of 27). The design of 300 lives on the branch of 300 until its merge, so the file cannot be on main earlier unless a session of another task writes into the folder of 300, which the process does not allow: a role session writes its result into its own task folder (`CLAUDE.md`, “Process”). One command answers the question, and it fails today.

**019 cannot come after it.** On the board 300 depends on 123, and 123 on 019. 024 is before 300 as well, through 200 to 203.

**Never: possible, and then the window stays open.** If 300-assembly is renamed, split, struck or blocked for good, no file `tasks/300-assembly/spec.md` ever reaches main, and S2 goes on allowing additions to version 1. That is the wrong side to fail on. The specification says so in section 7 and has a note for the main session in section 13, and a rule cannot do more: only the board knows the ids. But the note stands in a specification that no later session opens for this purpose. Finding F10 says where it belongs.

**What a session does when the file is there: not said.** Case 39 only expects both commands to fail. Finding F9.

**The event itself is right.** Before 300 every build has the stub engine; from 300 on a build can be installed and can leave files that another build must recognise. The window may close before anybody installs a build, which costs at most one version that was not needed. The person confirms or changes it (A2).

### 2. The wording of the window: keep “an optional member, a variant or an enum text”

Design 1 already had these words, and ruling 2 of review 1 and the convention “no `match` on `LogStopCause`” rely on “an enum text” for a second cause. The message of the main session that named only an optional member was narrower than what was reviewed.

**The direction that the condition speaks of: a build with the addition reads older documents.** All three kinds of addition are safe there, for every reader of the nine documents.

- A document written before the addition cannot hold a variant or a text that did not exist. No state type is read untagged, flattened or by an alias (item 8), so a new variant cannot take over a document that read as another one. For a variant and an enum text the condition holds by itself.
- For a member the word “optional” is what makes it hold: by `CLAUDE.md`, “Contracts”, a list, a set or a map in a state type has the required form, so only an `Option` can be added this way.
- Code that must handle a new variant fails to compile, because the workspace is built together. That is a matter of development and not of reading.

**The other direction: a build from before the addition reads a document that holds it.** T2 promises nothing there. T12 says what happens: `ReadError::Invalid`, where S3 promised “this format is newer”. T10 says the same for the step result. That is true of all three kinds of addition alike (012, F9 and V2; frozen cases 16, 17 and 30 of 012; the probe of review 1). So narrowing the window to “an optional member” would buy no safety: an unknown member is refused exactly as an unknown text is, and PS6 of 113 names “holds an unknown member” itself.

What matters in that direction is the kind of document and not the kind of addition:

| Document | Reader | `Invalid` | `Unsupported` |
| --- | --- | --- | --- |
| Step result | 120, the engine | No result | No result |
| Run state, run context, marker, step state, step result | 110 (Q1), 114 (HE3) | The error `Document` | The error `Document` |
| Accepted workflow record and tombstone | 111 (DM1, DM3, DM5, DM6), merged | *Damaged*: the next accept without a base version writes over it, a removal moves it away | Refused; nothing is changed |
| Run state | 113 (PS6, PS8, A3), approved, not yet on main | *Damaged*: `pero prune` removes the run folder once the run is older than one hour and has no marker | `NewerFormat`; never removed |

For the step result and the step state the two answers come to the same. That covers everything in sight: 019, 024 (`Attempt` is in the step state; the prune of 113 reads `run.json` and no other document) and a member for GA3 of 122. For the run state and for the accepted workflow record they do not: a build from before a window addition would destroy what a newer build wrote, where a new format version would protect it.

This can only happen between development builds. Every build that holds 300 holds every addition that the window allowed, so no build that a user installs is ever “from before” one. And each use of the window is a contracts task with a specification and a review of its own. So the wording stays; finding F8 records what the design did not weigh, and the person sees it with A2.

A state type inside an API answer (`Attempt`, the status enums) is read strictly by a client whatever the format version does; the API has no version. That is the note for 024 in section 12 and is not changed by the window.

### 3. The counts and the unchanged parts, by diff

All confirmed; items 2, 3 and 4 above.

- The 012 file after the twelve edits: 11 hunks, 29 added and 7 removed lines, 5 added lines empty. Q1, the head of section 8 and cases 28 and 37 say the same.
- T3 to T9 and T11 are byte for byte those of c022798, and so are the old texts of T2 and T10.
- The table of section 9.1 is byte for byte that of c022798. The text under the table changed, as finding F2 asked; the seven lines did not.
- No case of kind A or U changed.

### 4. What the new texts touch elsewhere

- **The marks** follow 021 for 013: one pointer line under the “Design pass” line, a mark at every changed place that names 019, one line under the code block, and “it holds from the merge of 019”. T2 names two merges and keeps them apart: the text holds from the merge of 019, and the sentence of S2 holds without exception from the merge of 300-assembly.
- **Inside 012** nothing else needs a mark. F7, the comment of `ReadError::Unsupported` and the frozen cases on the format (2, 9, 12) describe what the reader does and are untouched. The sentence of section 10 on the later waves comes after the first version, so after 300.
- **Other specifications.** No other specification on this branch names S2 or S3 of 012 (searched: no line outside 012 and 019 holds both “012” and “S2” or “S3”). Two build on what S3 promises: DM1 and DM6 of 111, and PS6 of 113. T12 limits that promise for a window addition; 019 adds nothing to the documents those two read. Matter 2 and finding F8.
- **Branches in flight.** No conflict with 122 or 113 (item 9); `docs/open-questions.md` merges by union.

## Findings

### F8 (P3). The reach of the window was weighed for the step result only

`spec.md`, section 7 (“The rule is for all nine state documents”), T2, T12 and T10 in section 8, assumption A2; 012, S3; 111, DM1, DM3, DM5 and DM6; 113, PS6 and A3.

Section 7 and T10 show that for the step result an older build loses the same with `Invalid` as with `Unsupported`. T2 then allows the addition for “any of the nine kinds of document”, with a condition that speaks only of older documents. For the accepted workflow record and for the run state the two answers are not the same: 111 writes over or removes a record that is `Invalid`, and the prune of 113 removes a run folder whose run state is `Invalid`, while both leave a newer format alone (the table of matter 2). Nothing of this reaches an installed build, and 019 adds nothing to those documents, so it does not block.

What would resolve it: a contracts task that uses the window for a document other than the step result or the step state says in its specification what the readers of that document do with `ReadError::Invalid` in a build from before the addition, and takes a new version when the answer is “destroy”. Until the specification says so, the note for the board below carries it.

### F9 (P3). Nothing says what follows when the file of 300 is there

`test-cases.md`, case 39; `spec.md`, statement F2 and section 7 (“If the person refuses”).

Case 39 expects both commands to fail, and F2 states that 019 is merged before 300-assembly. Neither says what a session does otherwise. The answer follows from T2: the sentence of S2 then holds without exception, the task is not merged as designed, and it goes back to design for version 2, the way that “If the person refuses” describes. No session repeats case 39 after the publish step has updated the branch with main; its second command, on `HEAD`, is the one that would show it then. For 019 the case cannot fail while the board keeps 300 behind 123.

What would resolve it: one sentence with case 39, and for a later task that uses the window the same check by the main session before the merge.

### F10 (P3). The note on a rename or a split of 300-assembly has no lasting place

`spec.md`, section 7 (“If the board renames or splits 300-assembly”) and section 13, “The main session”; `CLAUDE.md`, “Main session and the board”.

T2 names the task by its id on the board. If that id never merges, the window never closes. The note that says so stands in section 13 of this specification; a main session that renames or splits 300 months from now works from the board and does not read it. The specification cannot fix that, because only the main session writes the board.

What would resolve it: a line on the board with 300-assembly (below), and one sentence in the specification of 300 that its merge ends the window of S2 of 012.

## For the person

- **A2, the event.** The window in which a contracts task may add to version 1 of a state document ends with the merge of 300-assembly. The review agrees with the choice of the main session.
- **A2, the reach.** The sentence covers all nine state documents. For the step result and the step state, which is all that 019, 024 and a member for GA3 of 122 need, an older build treats the addition as it would treat a newer format. For the run state and the accepted workflow record it does not: an older development build would take such a file for a damaged one and remove or replace it (finding F8). The advice is to keep the reach, with the note on the board; the other choice is to limit the sentence to the step result and the step state, through a contracts task.
- **A4**, unchanged: whether 024 is done.
- **GA3 of 122**, unchanged and already with the person.

## Notes

### For the main session and the board

- The freeze of the acceptance step is as section 13 gives it: every file of `tests/acceptance/tests/contracts_step_log_state/`, and `contracts_state/examples.rs` (012, five lines, one of them the expected value of case 44), `skeleton/harness.rs` (020, one line) and `state_runs/support.rs` (110, one line). The new freeze commit of 012, 020 and 110 is the commit of the acceptance step of 019.
- With 300-assembly on the board: “The merge of this task ends the window of S2 of 012 (019). Before it is renamed, split or struck, a contracts task names the new event in S2.” (F10)
- For every later contracts task that adds to a state document before 300 (024, a member for GA3, any other): it runs the two commands of case 39 in its own cases, the main session repeats them before the merge (F9), and for a document other than the step result and the step state it answers the question of F8.
- 113 is not on main yet. Its PS6 counts “holds an unknown member” as a damaged run state. Nothing of 113 changes; from the merge of 019 on, T12 in S3 of 012 says when that can be a file of a newer development build.
- If the person names another event or limits the reach, that is a contracts task that edits S2, S3 and the pointer line of 012.

### For 024-contracts-attempt-log-stop

- The step state stays at version 1 by T2, and the readers of the step state make no difference between `Invalid` and `Unsupported` (110, Q1; the prune of 113 reads only `run.json`). So for 024 the window costs an older build what it costs for the step result, and no more.
- The rest is in section 12 of the specification and in review 1.

### For 123-wrapper-log-cap

Nothing new: section 13 of the specification has it, with the four statements of 121 to reword.

### For 300-assembly, 301 and 232-ops-install

- The specification of 300 says that its merge ends the window of S2 of 012 (F10).
- From then on a newer wrapper under an older daemon loses every result, not only one with an addition; section 13 has what the instructions for an upgrade and a rollback owe.

### For the acceptance test author

- Nothing changed in the cases of kind A and U, in X1 and X2, or in the seven lines. The note in section 13 is complete.
- Case 39 is of kind C and is not a test of the target.

## Left under `target/`

Untracked and ignored; nothing was removed, because that needs `rm`.

- `target/dr2-019/`: `design2.diff`, `apply012.py`, `apply012.out`, `spec-design1.md`, `012-spec-main.md`, `012-spec-after.md`, `012.diff0`, `test-cases-design1.md`, `113-spec.md`, `113.err`, `oq-019.md`, `board.md`, `board.err`, `spec-origin.txt`, `grep-unsupported-crates.txt`, `grep-readerror.txt`, `grep-s2-refs.txt`, `mt-122-wrapper-grace-group.out`, `mt-113-state-prune.out`.
- `target/dr1-019/`, from review 1, as its last section lists it.
