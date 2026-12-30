# 019-contracts-step-log-state: notes

## Design 1

Designer, step 1, iteration 1, on the branch `task/019-contracts-step-log-state`, cut from main 29ab853. The design wrote `spec.md`, `test-cases.md`, these notes and the section `## 019-contracts-step-log-state` of `docs/open-questions.md`, and changed no file under `crates/` or `tests/`.

Design 2, below, corrected two things in this section, and each place says “corrected in design 2”: the counts of the first two searches (finding F6 of design review 1) and point 7 (finding F2). Everything else here is as design 1 left it and tells what design 1 decided and ran. Design 2 changed three of those decisions in part: where the window of point 4 ends, that the task of point 5 is on the board, and that the texts of 012 are twelve places and not eleven.

### What was decided, and why

The reasons are in `spec.md`, section 2; this is the short form.

1. **The member.** `pero_contracts::state::StepResult::log_stop: Option<LogStopCause>`, left out when empty, declared last; the new enum `LogStopCause` has one variant, `WriteFailed`, written `write_failed`. It is the form of `stop: Option<StopCause>` beside it. A flag would be a second form for an absent member, a number of bytes is something the wrapper does not know after a failed write, and the text of the system’s error is already in the daemon’s log.
2. **When it is set.** Exactly when the wrapper gave the log up: it stopped writing the log before the end of the capture, after a write failed (121, J3). Absent otherwise, also for an attempt without a log and for a log that could not be created.
3. **The cap of 123** is no value of the member and needs no member: a capped log goes on to the end of the output and names its dropped middle itself. 019 fixes the one value and its meaning; 123 decides which of its own failures end the log.
4. **The format version does not change.** `StepResult::FORMAT` stays version 1. By the letter of S2 of 012 a new member raises the version; the design adds one marked sentence to S2: version 1 is the format of the first release of Pero, and until then a contracts task may add to it. The reasons and the cost of the other choice are in section 7 of the specification. **For the person** (A2).
5. **Nobody shows the member to a client yet.** No API answer carries `StepResult`: `run_show` is built from step states, whose attempts are `state::Attempt`, and `run_log` has no place for it. So the purpose of the board line needs one more contracts step, a member of `Attempt` that the daemon copies. Proposed: `024-contracts-attempt-log-stop` (specification, section 12). It is not done here, because 123 waits only for the member of `StepResult`, the questions are about the step state and 013, and a member of `Attempt` would change at least nine more frozen lines and one frozen file of 113, which is in development. **For the person and the main session** (A4).
6. **No word of 013 changes.** B13 to B20, as 021 left them, are statements about the log file and stay true.
7. **Seven frozen lines of other tasks change, and none can be avoided** for a member of `StepResult`: six complete struct literals and one list of member names (specification, section 9). One expected value of a frozen case changes, with the list line: the set of optional members that case 44 of 012 expects for `StepResult`. The six literal lines change none. (Corrected in design 2: design 1 said that no expected value changes.)
8. **The task is small**: about twenty lines of product code in one file of the contracts crate, four single lines in `pero-wrapper` and `pero`, eleven places of the specification of 012, one new acceptance target, seven frozen lines.

### What was run

All of it in the task worktree; nothing as root, no signal, no network (`cargo build --offline`).

**The searches for sites and frozen cases**, at main 29ab853:

- `grep -rn "StepResult {" tests crates --include="*.rs"`: 25 hits, of which 11 are complete struct literals. (Corrected in design 2: design 1 said 14 hits, because its command had also dropped the lines with `fn ` and with `pub struct`.) One in `crates/pero-contracts/src/state/step.rs` (442, a unit test), three in `crates/pero-wrapper/` (`src/command.rs` 206, `src/tests/real.rs` 43, `src/tests/listeners.rs` 49), one in `crates/pero/src/engine.rs` (279), and six in frozen files: `tests/acceptance/tests/contracts_state/examples.rs` 406, 651, 665 and 681, `tests/acceptance/tests/skeleton/harness.rs` 243, `tests/acceptance/tests/state_runs/support.rs` 250. The other fourteen hits are eleven function signatures (one of them `command.rs` 205, the last line of a signature), the declaration of the type, and two literals with `..` (`step.rs` 456, `contracts_state/strictness.rs` 185).
- The same search with `git grep -n "StepResult {" <branch> -- tests crates` on every local task branch: `task/113-state-prune` (bf244cd), `task/122-wrapper-grace-group` (79c514e), `task/135-config-secrets-open` (ace0882), `task/156-api-stub-apply` (dd23827), `task/160-dashboard-ui-command` (a56a0c9). Each has the 25 hits of main and no new complete literal; `task/122-wrapper-grace-group` has 26, the extra one a function signature in its new target (`wrapper_grace_group/support.rs` 297). (Corrected in design 2: design 1 said “the same 14 hits”.)
- `grep -rln "StepResult" tests/acceptance --include="*.rs"`: ten files under `tests/acceptance/tests/` and `tests/acceptance/src/state.rs`. Each was read where it uses the type.
- `grep -rn "OPTIONAL\|REQUIRED" tests/acceptance/tests/contracts_state/`: the list of optional members is used once, by case 44 (`schemas.rs` 71); the list of required members by case 18 (`strictness.rs` 71).
- `grep -rn "StepView\|RunDetail\|StepResult\|RunLogResponse" crates/pero-api/src`, and the same with `git grep` on `task/156-api-stub-apply`: the stub holds no step of a run and answers the run commands with `unavailable` (154, N1).
- For the proposed task 024, counted by the `process` member, which every complete `Attempt` literal names: six in `contracts_state/examples.rs`, one in `state_logs/support.rs`, one in `state_runs/step_state.rs`; and `git grep -n "Attempt {" task/113-state-prune -- tests/acceptance/tests/state_prune` finds one literal, `support.rs` 862. These numbers are a lower bound, for the cost only.

**The prototype.** A scratch crate under `target/design1-019/proto/`, with a workspace of its own, a path dependency on the real `crates/pero-contracts`, and a copy of the workspace lock file. It defines `LogStopCause` and a copy of `StepResult` with the new member, declared as section 4 of the specification gives it, and implements `StateFile` for the copy with the kind `step result` and version 1. Its output is `target/design1-019/proto/run.out`. What it showed:

- Bytes: `to_json` and `serde_json::to_string` of X1 and X2 are the texts of section 6. Without the member, the copy writes E4, C10, C11 and C12 of 012 byte for byte, and the same bytes as the type of main.
- Reading: every result of test cases 5 and 10 to 17, input by input. Among them: `null` reads as `None`; the member twice is `Invalid`, also with `null` first; format 2 gives `Unsupported` before the member is looked at; 288 prefixes of X1 give 288 errors; 100 000 brackets give `Invalid` without a stack overflow.
- The type of main reads X1 and X2 as `Invalid`, “unknown field `log_stop`, expected one of `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit`, `stop`”, reads E4, and answers `Unsupported` for X1 with format 2. That is statement F3.
- Schemas: `properties.log_stop` and `$defs.LogStopCause` as section 10 of the specification shows them. With those two removed and the title set, the schema of the copy equals the schema that main generates for `StepResult`, as a JSON value. Validation with `jsonschema::validator_for`: the eight valid and twenty-one refused documents of test case 19, and the four of case 20.
- Outside the contract, seen and kept out of the tests: `serde` reads the object `{"write_failed":null}` in the place of the string as `WriteFailed` (012, F15), while the schema refuses it.

**The edits of 012 on a copy.** `python3 -I target/design1-019/apply_012.py` reads `tasks/012-contracts-state/spec.md`, checks that each old text and each anchor occurs exactly once, applies the eleven edits of section 8 and writes `target/design1-019/012-spec-after-019.md`. `diff -U0` of the two files: 11 hunks, 6 removed lines, 28 added lines of which 5 are empty; with the default context 10 hunks.

**The commands of test cases 35 to 38** were run on the branch as it is, where the diffs are empty, to see that the shell accepts them. The filter of case 35 was tried on sample lines: it lets through a removed line and an added line that is not `log_stop: None,`.

### What was not run

- Nothing was built in the workspace, and `scripts/check.sh` was not run: the design changes nothing that it checks.
- The macros `state_file!` and `enum_text!` are private to the crate, so the prototype implements `StateFile` by hand and has no `as_str` and no `Display` for the new enum. Those two are what the macro gives the seven enums of 012; test cases 3, 4 and 21 check them.
- The seven frozen lines of section 9.1 were not applied, and the acceptance crate was not compiled with them. That they are enough follows from the search above: six complete literals, and one list that case 44 reads.
- No real wrapper was started. The wrapper does not set the member in this task.

### For the acceptance test author

- Repeat `grep -rn "StepResult {" tests crates --include="*.rs"` on the head of the branch before the freeze, and again whenever the branch is updated with main. A complete literal that is not in section 9.1 or section 11 of the specification gets the line by section 9.4.
- The texts of X1 and X2 are in section 6 of the specification; `target/design1-019/proto/src/main.rs` holds them as constants beside E4 and C10 to C12, if the scratch folder is still there.
- After the acceptance step the whole acceptance crate does not compile until the developer has added the member (specification, section 9.5).

### For the main session

- **A task to add:** `024-contracts-attempt-log-stop` (specification, section 12). Without it, 019 and 123 do not reach a client of the API.
- **The freeze list of 019** holds three files of closed tasks beside the new folder: `tests/acceptance/tests/contracts_state/examples.rs` (012), `tests/acceptance/tests/skeleton/harness.rs` (020), `tests/acceptance/tests/state_runs/support.rs` (110).
- **Sessions in flight:** a new complete `StepResult` literal written before 019 is merged needs `log_stop: None,` once it meets 019. Today no branch has one.
- **For the person:** A2 (the format version) and A4 (where a client sees the member), in `docs/open-questions.md`, section `019-contracts-step-log-state`.

### Left under `target/`

All of it is scratch, ignored by git, inside the task worktree. Nothing was written elsewhere, and nothing was deleted.

- `target/design1-019/board.md`: a copy of the board, from `git show board:tasks/board.md`.
- `target/design1-019/apply_012.py`, `012-spec-after-019.md`, `012-spec.diff0`, `012-spec.diff3`: the script, the edited copy of the specification of 012, and the two diffs.
- `target/design1-019/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `build.out`, `run.out`, `clean.out`. Its build output, `target/design1-019/proto/target/`, was cleared with `cargo clean` in that folder at the end of the step (1 914 files, 628 MiB).

They go with the worktree when the main session removes it. If one is to go before that, it needs `rm`, which no session runs.

## Design 2

Designer, step 1, iteration 2, on the same branch. It began at 6d0e5c0, the commit of design review 1 on c022798 (`design-review-1.md`: changes requested, with one finding of level P2, F1, and six of level P3, F2 to F7; no change of substance was asked). Design 2 changed `spec.md`, `test-cases.md`, these notes and the section `## 019-contracts-step-log-state` of `docs/open-questions.md`. It changed no file under `crates/` or `tests/` and no file of another task.

The main session decided for this iteration: the window of F1 ends at the merge of `300-assembly` into main; `024-contracts-attempt-log-stop` is on the board, after 019 and after 113; all six P3 are taken; the notes of the review for 300, 301 and 232 and for the acceptance test author go into the specification; the list of frozen lines stays exact.

### What was done for each finding

**F1 (P2): the window in which version 1 may still grow ends at an event that a session can check.** It no longer ends at “the first release of Pero”. It ends at the merge of task 300-assembly into main, and a session sees on main whether that has happened: the file `tasks/300-assembly/spec.md` is there from that merge on, because a task folder reaches main only through the pull request of its task. The new text of T2, which the developer copies into the cell “Choice” of S2 of 012:

```text
One constant per kind of document, `StateFile::FORMAT`, all `FormatVersion::V1` now. A kind gets a new version when a member, a variant or an enum text is added. (Text of 019: the sentence before this parenthesis holds without exception from the merge of task 300-assembly into main on. A contracts task that is merged before 300-assembly may add an optional member, a variant or an enum text to version 1 of any of the nine kinds of document, when every document written before the addition still reads, as the same value; it says so in its specification, as 019 does for `log_stop` of the step result. Whether 300-assembly is merged is seen on main, which then holds the file `tasks/300-assembly/spec.md`.)
```

- It names the event, says what holds from it on (the sentence of S2, without exception), what holds before it and on which condition, and that it is for all nine kinds of document.
- Where: section 8 (T2; the new T12, a parenthesis at S3; T10, the note for 120; T1, the pointer line), decisions D6 and D7, statement F2, section 7 (what the parenthesis says, why this event, that the person confirms or changes it), sections 12 and 13 (024, GA3 of 122, the note for 300), assumptions A2 and A5, and the same entries of `docs/open-questions.md`. Test case 28 has the reviewer read the event in T2, case 31 names it, and the new case 39, of kind C, checks it with `git cat-file -e main:tasks/300-assembly/spec.md`.
- `docs/open-questions.md`, A2, records that the event is a decision of the main session for the person to confirm or change, that the person may name another event in a file on main, which then stands in S2 of 012 in the place of this one, and that the sentence decides for all nine documents.
- **A choice of mine inside the wording: “an optional member, a variant or an enum text”.** The message of the main session describes the rule with “an optional member”. I kept the three kinds of addition that design 1 had and that design review 1 read and agreed with: its ruling 2 relies on “an enum text” for a second cause of `LogStopCause`, and its first point for the person names all three. The three stand under one condition, that every document written before the addition still reads, as the same value. If the main session or the person wants the narrower rule, the words “, a variant or an enum text” go out of T2, D6, F2, section 7 and A2, and the advice not to `match` on `LogStopCause` loses its reason.
- **A second choice: “a contracts task that is merged before 300-assembly”.** What counts is the merge of the task that adds, not its design, because the merge is what a session can see. The board has 123 and 024 before 300.
- **A limit, written into section 13 for the main session.** T2 names the task by its id on the board. If 300-assembly is renamed, split or struck before it is merged, S2 names a folder that never reaches main, and a contracts task has to name the new event.

**F2 (P3): one expected value of a frozen case does change.** Line 110 of `contracts_state/examples.rs`, line 1 of section 9.1, is the set of optional members that case 44 of 012 expects in the schema of `StepResult`. It is right that it changes, because case 44 tests D1 of 012 and T9 amends D1. The six literal lines change no expected value. Said so in: decision D12; section 9.1, in a paragraph of its own under the table; reason 4 of section 7; assumption A6 in both files; test case 29, which now expects what case 36 expects (one removed and one added list line, six literal lines); and point 7 of “Design 1” above.

**F3 (P3): the second way to the losing pair.** Section 7 now has the three ways to a daemon and a wrapper of different builds (upgrade; a binary replaced without a restart; rollback with running steps), the table by build (old, 019, 123) with the ways in it, what the one losing pair shows, and why a note is enough. D7 and A5 name the two ways that put a newer wrapper under an older daemon. The note for 300, 301 and 232 says that a downgrade with running steps is the same pair, and that with a raised format version the older daemon reads no result at all of such a wrapper.

**F4 (P3): the cost of version 2.** Measured in `target/design2-019/proto` (below): with `FORMAT` at version 2 the one reader reads a document of version 1 as it stands, so no second reader is needed. Reason 3 of section 7, “If the person refuses”, and A2 in both files now give the real costs: a version argument for `state_file!`; the frozen expectations of 012; the undecided question which `format` a value carries that was read from an older file; and an older daemon that reads none of the results of a newer wrapper. That last one is also a new reason 5 for the choice of the design.

**F5 (P3): the texts that are copied into 012.** T1 says “a parenthesis each in S2, in S3 and in the note for 120”. The condition of T2 is worded as a condition: “when every document written before the addition still reads, as the same value”. S3 is marked: the new place T12 adds a parenthesis to its cell “Choice”, and T1 names it. T12 has the last number and stands after T2, so that T1 to T11 are still the places that the review read under those numbers.

**F6 (P3): two counts.** Test case 28 names its rows and items correctly, now seven with T12. The search for `StepResult {` has 25 hits, 11 of them complete literals, and 26 on the branch of 122: corrected in “Design 1” above, and written into section 9.4 of the specification, into its note for the acceptance test author and into the paragraph “The acceptance step is two things” of the test cases.

**F7 (P3): what 123 rewords.** The note for 123 in section 13 adds D15, LIM13 and A13 of 121 to J5: they say “until 019 and 123 are merged”, and by A4 it is until 024 is merged and the engine copies the member.

### What else changed

- **024 is on the board.** Section 12 is no proposal any more: it has the task with the order of the main session (after 019 and after 113; 200 depends on it; 152, 153 and 161 are designed after it; 151 need not wait) and the notes of the review for its design (`Attempt` is in an API answer that clients read strictly; the step state stays at version 1 when 024 is merged before 300; the frozen sites, with case 45 of 012 an expected value; keep to `Attempt` and leave `RunLogResponse` alone). Decision D8, section 3, “Out of scope”, A4 and the last entry of `docs/open-questions.md` say “on the board”.
- **The notes of the review are in the specification**, section 13: for 123 (set the member in the function of `command.rs`; state which failures give the log up; a test with a failed append and a result that is still written; the pair with a daemon from before 019), for 300, 301 and 232 with 203 and 212 (the instructions for an upgrade and a rollback; the check of the file at the daemon’s path; the result file of a lost attempt), for the acceptance test author (a subsection of its own, with the rule not to `match` on `LogStopCause`), and for the main session (the freeze, the new freeze commit of 012, 020 and 110, the event of S2).
- **The test cases.** 39 cases: 20 of kind A (1 to 20), 3 of kind U (21 to 23), 9 of kind R (24 to 32), 7 of kind C (33 to 39). Case 39 is new. No case of kind A or U changed, so the acceptance target, `tests/acceptance/tests/contracts_step_log_state/`, holds what it held. A convention was added: no `match` on `LogStopCause`. The note under the table of commands now names case 37 too, which also has a `\|`.

### The list of frozen lines, and the texts that are copied

- **The list of frozen lines did not change.** The table of section 9.1 is byte for byte the table of c022798: no file, no line number, no old text and no new text differs. The lines were read again at this head and are what the table says (`examples.rs` 110, 414, 659, 675, 692; `harness.rs` 243 and 251; `support.rs` 258), and `git diff --quiet main HEAD -- tests crates` exits with 0. What changed is the paragraph under the table (F2).
- **The developer’s lines of section 11 did not change**: `command.rs` 206, `tests/real.rs` 43, `tests/listeners.rs` 49, `crates/pero/src/engine.rs` 279, and `step.rs` 442.
- **The texts of 012 did change, for the developer and for cases 28 and 37.** They are twelve places and not eleven. T1, the new text of T2 and the new text of T10 are other texts than in c022798; T12 is new; T3 to T9 and T11 are byte for byte those of c022798. In the file of 012 that is 11 hunks with `git diff -U0`, 7 removed lines and 29 added lines of which 5 are empty; design 1 had 6 and 28.

### What is changed and what is identical to c022798, block by block

A block is what stands between two headings of level 2 or 3.

| File and block | State | What changed |
| --- | --- | --- |
| `spec.md`, the head (lines 1 to 6) | Changed | The iteration line; twelve places |
| 1. Scope | Changed | Two rows of the table (the format version; the texts of 012) and one item of “Out of scope” (024) |
| 2. Decisions | Changed | D6, D7, D8 and D12. D1 to D5, D9 to D11 and D13 are identical |
| 3. Who writes the member | Changed | One paragraph, the one that names 024 |
| 4. Interface | Identical | |
| 5. Behaviour: its lead, Interface, Values, Writing, Reading, Schemas, Meaning, Workspace | Identical | |
| 5. Behaviour, Format | Changed | Statement F2. F1 and F3 are identical |
| 5. Behaviour, The texts of 012 | Changed | The lead line and Q1. Q2 is identical |
| 6. Examples | Identical | X1, X2 and the three other texts |
| 7. The format version | Changed | Written anew, but for “What 012 says” and reasons 1 and 2 |
| 8. The changed texts of 012 | Changed | The first paragraph, “The marks”, the text of T1, the new text of T2 and the sentence under it, T12, the new text of T10, “Not changed in 012”. Identical: “From when”, the old text of T2, T3 to T9, the old text of T10, T11 |
| 9, its lead; 9.2; 9.3; 9.5 | Identical | |
| 9.1 What changes | Changed | The paragraph under the table. The table is identical |
| 9.4 A site that appears later | Changed | One sentence added, the counts of the search |
| 10. The published schemas | Identical | |
| 11. Ownership, files and dependencies | Changed | “eleven” became “twelve”, twice |
| 12. Split | Changed | A new heading; the lead and the table; points 3 and 4; the notes for the design of 024. “Why it is needed” and points 1 and 2 are identical |
| 13, its heading; the stub of `pero-api`; `pero-state` | Identical | |
| 13, 123-wrapper-log-cap | Changed | All items but the one on the cap |
| 13, 200-engine-core | Changed | The first two items |
| 13, 151, 152, 153 and 161 | Changed | The item of 152, 153 and 161 |
| 13, 300-assembly, 301 and 232; 203 and 212 | Changed | Written anew, with a new heading |
| 13, 122, question GA3 | Changed | One sentence |
| 13, The acceptance test author | New | |
| 13, The main session | Changed | All items |
| 14. Assumptions | Changed | A2, A4, A5, A6, and one sentence added to “Not verified”. A1, A3, A7 to A9 are identical |
| `test-cases.md`, the head with the conventions | Changed | The iteration line; the paragraph “The acceptance step is two things”; one new convention |
| Skeleton, Values, Writing, Reading, Schemas, Unit tests | Identical | Cases 1 to 23 |
| Read by the reviewer | Changed | Cases 28, 29, 31 and 32. Cases 24 to 27 and 30 are identical |
| Commands | Changed | Case 37, the new case 39, the note under the table. Cases 33 to 36 and 38 are identical |
| Coverage; Counts | Changed | A row each for F2 and F3; 39 cases |
| `docs/open-questions.md`, the section of 019 | Changed | The lead, A2, A4, A5, A6, A8 and the last entry. A1, A3, A7 and A9 are identical. No line outside the section differs from main |
| `notes.md`, “Design 1” | Changed | A paragraph under its first one, point 7, and the first two searches, each marked “corrected in design 2” |

The commands that check it, in the task worktree, with `bash` or `zsh`:

```sh
s=tasks/019-contracts-step-log-state/spec.md
t=tasks/019-contracts-step-log-state/test-cases.md
part() { awk -v a="$1" '/^(## |### )/{p=($0==a)} p'; }
same() { if diff <(git show c022798:$1 | part "$2") <(part "$2" < $1) > /dev/null; then echo "same     $2"; else echo "changed  $2"; fi; }
for f in $s $t; do grep -E '^(## |### )' $f | while IFS= read -r h; do same $f "$h"; done; done
diff <(git show c022798:$s | sed -n '/^### 9.1 /,/^| 7 | /p') <(sed -n '/^### 9.1 /,/^| 7 | /p' $s) && echo "same: the table of 9.1"
diff <(git show c022798:$s | sed -n '/^\*\*T3\. /,/^\*\*T10\. /p') <(sed -n '/^\*\*T3\. /,/^\*\*T10\. /p' $s) && echo "same: T3 to T9"
diff <(git show c022798:$s | sed -n '/^\*\*T11\. /,/019 added why/p') <(sed -n '/^\*\*T11\. /,/019 added why/p' $s) && echo "same: T11"
diff <(git show c022798:$s | sed -n '/^| D1 | /,/^| D5 | /p;/^| D9 | /,/^| D11 | /p;/^| D13 | /p') <(sed -n '/^| D1 | /,/^| D5 | /p;/^| D9 | /,/^| D11 | /p;/^| D13 | /p' $s) && echo "same: D1 to D5, D9 to D11, D13"
diff <(git show c022798:$s | sed -n '/^- A1\. /p;/^- A3\. /p;/^- A7\. /,/^- A9\. /p') <(sed -n '/^- A1\. /p;/^- A3\. /p;/^- A7\. /,/^- A9\. /p' $s) && echo "same: A1, A3, A7 to A9"
git diff -U0 c022798 HEAD -- $s $t docs/open-questions.md | grep -E '^(\+\+\+|@@)'
git diff --numstat main HEAD -- docs/open-questions.md
```

The loop prints one line for each heading, “same” or “changed”, and agrees with the table: 18 of the 37 blocks under a heading of `spec.md` and 6 of the 10 of `test-cases.md` are the same. The five `diff` commands print nothing but their “same” line. The next command lists every changed hunk of the three files, and the last one prints 15 added and 0 removed lines: the section of 019 is still all that the branch adds to `docs/open-questions.md`.

### What was run

All of it in the task worktree; nothing as root, no signal, no network (`cargo build --offline`).

- **The other choice of section 7**, `target/design2-019/proto/` (a scratch crate with a workspace of its own, a path dependency on the real `crates/pero-contracts` and a copy of the workspace lock file; output in `run.out`). It defines the step result with the member and with `FORMAT` at version 2, with `StateFile` implemented by hand. `from_json` of that type reads E4 and X1 with `"format": 1` as they stand. The value it returns carries format 1, and `to_json` of it gives `WrongFormat { kind: "step result", found: 1, expected: 2 }`; after the format is set to 2 it is written. X1 with format 3 gives `Unsupported { found: 3, newest: 2 }`. The type of main answers `Unsupported { found: 2, newest: 1 }` for E4 and for X1 with format 2, reads E4 with format 1, and answers `Invalid`, unknown field `log_stop`, for X1 with format 1. The text of X1 has 289 bytes with its line feed.
- **The edits of 012 on a copy**, `python3 -I target/design2-019/apply_012.py`. The script takes the nineteen fenced blocks of section 8 from `spec.md` itself, checks that every old text and every anchor occurs exactly once in `tasks/012-contracts-state/spec.md`, applies the twelve edits and writes `target/design2-019/012-spec-after-019.md`. `diff -U0`: 11 hunks (the rows of S2 and S3 share one), 7 removed lines, 29 added lines of which 5 are empty; with the default context 10 hunks.
- **The searches.** `grep -rn "StepResult {" tests crates --include="*.rs"` at this head: 25 hits, of which 11 are complete literals, 2 are literals with `..`, 1 is the declaration and 11 are function signatures. With `git grep` on the task branches: `task/113-state-prune` (c14ef57) 25, `task/122-wrapper-grace-group` (79c514e) 26, `task/135-config-secrets-open` (ace0882) 25, `task/156-api-stub-apply` (dd23827) 25, `task/160-dashboard-ui-command` (a307227) 25. No branch has a new complete literal.
- **The event.** `git cat-file -e main:tasks/300-assembly/spec.md` and the same with `HEAD`: each exits with 128 and says that the path does not exist. `git cat-file -e main:tasks/012-contracts-state/spec.md` exits with 0.
- **The board**, read only: `git show board:tasks/board.md`, kept as `target/design2-019/board.md`. 300 depends on 122 and 123, and through 203, 202, 201 and 200 on 024.
- **The facts of the notes for 024 and 300**: `crates/pero/src/engine.rs`, `end_attempt` (the words “the step result does not read: ”, the reason `lost`, the run `needs_attention`); N4, the note for 152 and A16 of 013; D15, LIM13, A13 and J5 of 121.
- **The block comparison** above.

### What was not run

As in design 1: nothing was built in the workspace and `scripts/check.sh` was not run, because the design changes nothing that it checks; the seven frozen lines were not applied and the acceptance crate was not compiled with them; `as_str` and `Display` of the new enum were not run, because the macro is private; no real wrapper was started.

### For the person

- **A2.** The format version stays 1, and the window in which a contracts task may add to version 1 of the nine state documents ends at the merge of 300-assembly. The event is the main session’s decision, for the person to confirm or change.
- **A4.** A client of the API sees the fact only with 024 and the copy in 200. 024 is on the board; the person may strike it.
- Already with the person and not changed here: A11 and A13 of 121, and GA3 of 122.

### Left under `target/`

Scratch, ignored by git, inside the task worktree. Nothing was written elsewhere, and nothing was deleted. The folder of design 1, `target/design1-019/`, is as it was.

- `target/design2-019/board.md`, `board.err`: the board.
- `target/design2-019/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `build.out`, `run.out`, `clean.out`. Its build output was cleared with `cargo clean` in that folder (1 024 files, 215.6 MiB).
- `target/design2-019/apply_012.py`, `012-spec-after-019.md`, `012-spec.diff0`, `012-spec.diff3`: the script, the edited copy of the specification of 012, and the two diffs.
- `target/design2-019/edit_spec.py`, `edit_spec2.py`, `edit_cases.py`, `edit_questions.py`, `section7.md`, `section12-13.md`, `notes-design2.md`: the scripts and texts with which the four files were changed. They replace text and remove nothing.
- `target/design2-019/blocks.py`, `same.sh`, `same.out`, `grep-head.txt`, `grep-head-files.txt`, `grep-122.txt`: the block comparison and the searches.
- `target/design2-019/notes-commands.sh`, `notes-commands.out`: the commands of the block above, taken from these notes and run as written at the commit of design 2; they print 24 lines “same”, 23 lines “changed”, the five “same:” lines, 61 hunks and `15 0`.

They go with the worktree when the main session removes it. If one is to go before that, it needs `rm`, which no session runs.

## Acceptance tests

Acceptance test author, step 2a, on the branch `task/019-contracts-step-log-state`, begun at 9e7a5f7 (design review 2, approved), which stands on main 29ab853. Written from `spec.md` and `test-cases.md`. The step added one target and changed seven lines in three frozen files; it changed no file under `crates/`, no manifest and no lock file.

Until the developer has added the member, the acceptance crate does not compile on this branch, in any of its targets: the six literal lines name a field that does not exist yet (specification, section 9.5).

### The files, for the freeze check

Added, the new target `tests/acceptance/tests/contracts_step_log_state/` (8 files, 1 009 lines, 20 tests). Cargo finds it by its folder; `tests/acceptance/Cargo.toml` and `Cargo.lock` are unchanged.

| File | Lines | Tests | What |
| --- | --- | --- | --- |
| `tests/acceptance/tests/contracts_step_log_state/main.rs` | 22 | 0 | The modules and the three rules of the target |
| `tests/acceptance/tests/contracts_step_log_state/support.rs` | 175 | 0 | Reading with the named error, the changes of a text, the schemas |
| `tests/acceptance/tests/contracts_step_log_state/examples.rs` | 211 | 0 | The texts of X1 and X2 (five blocks of section 6), of E4 and C10 to C12, their values, and the one complete `StepResult` literal, in `step_result` |
| `tests/acceptance/tests/contracts_step_log_state/skeleton.rs` | 101 | 3 | Cases 1 to 3 |
| `tests/acceptance/tests/contracts_step_log_state/values.rs` | 58 | 2 | Cases 4 and 5 |
| `tests/acceptance/tests/contracts_step_log_state/writing.rs` | 116 | 4 | Cases 6 to 9 |
| `tests/acceptance/tests/contracts_step_log_state/reading.rs` | 181 | 8 | Cases 10 to 17 |
| `tests/acceptance/tests/contracts_step_log_state/schemas.rs` | 145 | 3 | Cases 18 to 20 |

Changed, the seven lines of section 9.1 of the specification and nothing else. Each old text stood at its line at 9e7a5f7. `git diff --numstat 9e7a5f7` gives 5 added and 1 removed for the first file and 1 added and 0 removed for each of the other two: one changed line and six added lines.

| # | File | Task | Line at 9e7a5f7 | Change |
| --- | --- | --- | --- | --- |
| 1 | `tests/acceptance/tests/contracts_state/examples.rs` | 012 | 110 | `    ["stop"]` became `    ["stop", "log_stop"]` |
| 2 | The same | 012 | After 414, in `e4()` | Added `        log_stop: None,` |
| 3 | The same | 012 | After 659, in `c10()` | The same line |
| 4 | The same | 012 | After 675, in `c11()` | The same line |
| 5 | The same | 012 | After 692, in `c12()` | The same line |
| 6 | `tests/acceptance/tests/skeleton/harness.rs` | 020 | After 251, in case 38 | The same line |
| 7 | `tests/acceptance/tests/state_runs/support.rs` | 110 | After 258, in `result()` | The same line |

**Line 1 is an expected value.** It is the expected set of optional members of case 44 of 012 for `StepResult` (`contracts_state/schemas.rs`, the names in `properties` of the schema): the set gains `log_stop`, as T9 amends D1 of 012. Lines 2 to 7 change no expected value; they build the values that the cases built before.

### The tests and their cases

| Test | Case | Statements |
| --- | --- | --- |
| `skeleton::case_01_the_state_module_has_the_enum_and_the_step_result_has_the_member` | 1 | I1, I2 |
| `skeleton::case_02_the_step_result_keeps_its_kind_and_format_version_1` | 2 | F1 |
| `skeleton::case_03_the_types_have_the_traits_and_as_str_is_const` | 3 | I3, V1 |
| `values::case_04_write_failed_is_written_and_read_as_its_text` | 4 | V1 |
| `values::case_05_the_cause_reads_from_exactly_its_text` | 5 | V2 |
| `writing::case_06_a_step_result_without_the_member_is_written_as_before` | 6 | W1 |
| `writing::case_07_a_step_result_with_the_member_is_written_with_it_last` | 7 | W2 |
| `writing::case_08_writing_with_the_member_keeps_the_rules_of_the_state_files` | 8 | W3 |
| `writing::case_09_a_step_result_of_another_format_is_not_written` | 9 | W3, F1 |
| `reading::case_10_a_step_result_without_the_member_reads_as_before` | 10 | R1 |
| `reading::case_11_null_reads_as_no_member` | 11 | R2 |
| `reading::case_12_the_member_reads_wherever_it_stands` | 12 | R3 |
| `reading::case_13_another_value_of_the_member_is_invalid` | 13 | R4 |
| `reading::case_14_the_member_twice_is_invalid` | 14 | R4 |
| `reading::case_15_the_format_is_checked_before_the_member` | 15 | R5, F1 |
| `reading::case_16_a_member_with_a_near_name_is_invalid` | 16 | R6 |
| `reading::case_17_reading_returns_for_cut_and_for_deep_input` | 17 | R7 |
| `schemas::case_18_the_schema_of_the_step_result_has_the_property` | 18 | S1 |
| `schemas::case_19_the_schema_accepts_and_refuses_what_the_reader_does` | 19 | S2 |
| `schemas::case_20_the_schema_of_the_cause_names_exactly_its_text` | 20 | S3 |

Every case of kind A has its test, one test per case. Cases 21 to 39 are of the other kinds and have none here.

### What the tests hold to, and where one goes beyond its case

- **One literal.** `examples.rs`, the function `step_result`, holds the one complete `StepResult` struct literal of the target, with the nine fields in the order of case 1. Every value is built through it. Case 1 reads each of the nine fields of the value of X1.
- **No `match` on `LogStopCause`**, no object in the place of the string of `log_stop`, and no assertion that `Attempt` or an API type lacks a member named `log_stop` (case 32).
- **The texts.** The five blocks of section 6 of the specification are in `examples.rs` character for character; a scratch check compared each fenced block of the section with the file. The texts of E4 and C10 to C12 are those of `contracts_state/texts.rs`, compared the same way. Case 17 asserts that the text of X1 has 289 bytes and counts 288 prefixes.
- **Case 16 has four more inputs than its row.** The row gives the four near names to X1, which has `log_stop`. A seeded fault showed that these four inputs do not catch a near name that is read as another name of the member (`alias`): in X1 such a name is refused as the member twice, so the test passed. The test therefore also gives the four members to the text of E4, which has no `log_stop`, and expects `Invalid` four more times. That is statement R6 as worded (“a member that the type does not have gives `Invalid`, also one whose name is near”) for a document without the member; it adds no behaviour. Case 19 keeps exactly the twenty-nine documents of its row, because S2 names its documents.
- **Not tested, because a test cannot hold it:** that `LogStopCause` has exactly one variant (it needs a `match`, which the conventions forbid), and that nothing is re-exported from the crate root (it would be a line that must not compile). Both are of I1 and are read by the reviewer (case 24).

### The search of section 9.4, repeated

`grep -rn "StepResult {" tests crates --include="*.rs"` at 9e7a5f7, before the step: 25 hits, of which 11 are complete literals, 2 literals with `..`, the declaration and 11 function signatures, as the specification says. No complete literal besides those of section 9.1 and section 11, so no line by section 9.4 was made. With `git grep` on the local task branches: 25 on `task/113-state-prune` (b1a239d), `task/135-config-secrets-open` (ace0882), `task/156-api-stub-apply` (dd23827), `task/160-dashboard-ui-command` (a307227) and `task/220-preflight-layers` (29ab853), and 26 on `task/122-wrapper-grace-group` (79c514e), the extra one a function signature.

After the step the search has 36 hits: the new target adds its one complete literal (`examples.rs`, in `step_result`) and ten function signatures.

### How the tests were checked without the code

**The stand-in was a temporary local change of the worktree**, not a scratch crate: the script `target/acc-019/standin.py` put the enum and the member into `crates/pero-contracts/src/state/step.rs` as section 4 of the specification gives them, the name into the re-export of `crates/pero-contracts/src/state/mod.rs`, and the line `log_stop: None,` into the literal of `crates/pero-wrapper/src/command.rs`, which the `pero` binary of the `skeleton` target needs. The three files were restored with `git checkout -- crates` before the commit. At the commit `git status --porcelain` names no file under `crates/`, and `git diff --stat 9e7a5f7 -- crates` prints nothing. The stand-in was written from section 4; the tests were written before it was applied and from the specification alone.

Against the right stand-in, with `cargo test -p pero-acceptance --locked --offline`:

| Target | Result |
| --- | --- |
| `contracts_step_log_state` | 20 passed, 0 failed |
| `contracts_state` | 50 passed, 0 failed; case 44 passes with line 1 |
| `skeleton` | 43 passed, 0 failed |
| `state_runs` | 76 passed, 0 failed |

`cargo clippy -p pero-acceptance --all-targets --locked --offline -- -D warnings` exits with 0 against the stand-in, so every target of the acceptance crate compiles with the seven lines. `cargo fmt --all -- --check` exits with 0 at the commit.

**Seeded faults.** One fault at a time in the stand-in, then the new target (`target/acc-019/faults.sh`). Seventeen faults; each fails a named test.

| Fault in the stand-in | Tests that fail |
| --- | --- |
| The JSON text of the value is `log_write_failed` | Cases 4, 7, 8, 12, 19, 20 |
| `as_str` and `Display` give `write-failed` | Cases 3, 4 |
| The member is written, as `null`, when it is absent | Case 6 |
| `null` is refused | Case 11 |
| Any string reads as the cause, and the schema follows | Cases 5, 13, 19, 20 |
| Any string reads as the cause, with the right schema | Cases 5, 13 |
| The cause also reads from `WRITE_FAILED` | Cases 5, 13 |
| `FORMAT` is version 2 | Cases 2, 6, 7, 8, 9, 15 |
| `KIND` is `result` | Cases 2, 9, 13, 14, 15, 16, 17 |
| The schema has no property `log_stop` | Cases 18, 19 |
| The schema lists `log_stop` as required | Cases 18, 19 |
| The schema refuses `null` for the member | Case 19 |
| The schema accepts any string for the member | Case 19 |
| The member is declared before `stop` | Cases 7, 8 |
| A document without the member does not read | Case 10 |
| `log_stopped` reads as another name of the member | Case 16, by its four inputs on E4; not caught before they were added |
| The enum has no `Hash` | Case 3: the target does not compile |

A run of the script with no fault passes all 20, which shows that the script itself breaks nothing.

### What was not run

- `scripts/check.sh`, and the workspace as a whole: the unit tests of `pero-contracts`, `pero-wrapper` and `pero` have complete literals that only the developer changes, so `cargo test --workspace` and `cargo clippy --workspace --all-targets` do not build with the stand-in.
- The other targets of the acceptance crate were compiled and linted with the stand-in but not run, among them `wrapper_run`, `wrapper_logs` and `wrapper_logs_pure`, which read results that the wrapper writes (specification, section 9.3, point 7).
- No fault was seeded for a duplicate member that is accepted, for a deep input that overflows the stack, or for an `as_str` that is not `const`: `serde` and the macro `enum_text!` do not offer those faults without a reader written by hand. Cases 14, 17 and 3 passed against the right stand-in.
- Nothing ran on Linux; the tests are pure and use no file, no clock and no process.

### Left under `target/`

Scratch and build output, ignored by git, inside the task worktree. Nothing was written elsewhere and nothing was deleted. After the `skeleton` runs `pgrep` found no `pero` process.

- `target/acc-019/standin.py`, `faults.sh`: the stand-in and the loop over the faults. They replace text in three tracked files and remove nothing.
- `target/acc-019/right-new.out`, `right-frozen.out`, `right-skeleton.out`, `right-clippy.out`, `final-four.out`, `final-clippy.out`: the runs against the right stand-in.
- `target/acc-019/faults.out`, `faults-2.out` and the eighteen files `fault-<name>.out`: the runs with the faults. `fault-none_written_as_empty_text.out` is the run with no fault, under a name that says something else.
- `target/acc-019/fmt-1.out`, `grep-head.txt`, and `target/acc-019-grep.txt`, a first copy of the search that was written one level too high.
- `target/debug/` and `target/tmp/`: the build output of the runs, 1.7 GiB. `cargo clean` would take the scratch folders of the design and of the reviews with it, so it was not run.

They go with the worktree when the main session removes it. If one is to go before that, it needs `rm`, which no session runs.

## Development 1

Developer (contracts owner), step 3, iteration 1, on the branch `task/019-contracts-step-log-state`, begun at f044311, which stands on main 29ab853. The code is commit 75166a5; this section is the commit after it.

### What was done

| File | Lines (`git diff --numstat main...HEAD`) | What |
| --- | --- | --- |
| `crates/pero-contracts/src/state/step.rs` | 58 added, 0 removed | The enum `LogStopCause` with its `enum_text!`, directly after `StopCause` and its `enum_text!` (lines 238 to 246); the member `log_stop`, declared last in `StepResult`, with the comment and the attribute of section 4 (lines 270 to 275); the unit tests below |
| `crates/pero-contracts/src/state/mod.rs` | 2 added, 2 removed | `LogStopCause` among the names re-exported from `step`; the formatter rewrapped the two lines of the list |
| `crates/pero-wrapper/src/command.rs` | 1 added | `log_stop: None,` at line 215, in the literal that begins at line 206, the function that builds the result |
| `crates/pero-wrapper/src/tests/real.rs` | 1 added | The same line at line 52, in the literal that begins at line 43 |
| `crates/pero-wrapper/src/tests/listeners.rs` | 1 added | The same line at line 60, in the literal that begins at line 49 |
| `crates/pero/src/engine.rs` | 1 added | The same line at line 288, in the literal of the unit tests that begins at line 279 |
| `tasks/012-contracts-state/spec.md` | 29 added, 7 removed | T1 to T12 of section 8 |

The three documentation comments and the derives are those of section 4, line for line. `src/lib.rs`, `src/state/file.rs`, `src/state/text.rs` and every manifest are unchanged. No code sets the member and `command.rs` does not name `LogStopCause` (M6). There is no `match` on `LogStopCause` besides the one that `enum_text!` generates for `as_str`, which names every variant and so breaks, as it should, when a second cause is added without its text.

**The texts of 012** were not typed: the script `target/dev1-019/edit.py` cut each fenced block out of section 8 of `spec.md` of 019 and put it at its place, and it asserts that every old text and every anchor line occurs exactly once. `git diff -U0 main...HEAD -- tasks/012-contracts-state/spec.md` has 11 hunks, 29 added and 7 removed lines, as Q1 says. `tasks/012-contracts-state/test-cases.md` is unchanged.

**No fifth literal.** The compiler found no site besides the four of section 11 and the one in the unit tests of `step.rs` (line 471). The search of section 9.4 has 37 hits now: the 36 of the acceptance step and one new literal with `..` in the unit test of case 22.

### Unit tests, in `step.rs`

- Case 21: `the_plain_enums_have_their_texts` gained `assert_texts(LogStopCause::ALL, LogStopCause::as_str)`, the length 1 of `ALL`, and a `const TEXT: &str = LogStopCause::WriteFailed.as_str();`, which compiles only while `as_str` is a `const fn` (the acceptance author could not seed that fault).
- Case 22: `a_step_result_leaves_out_the_stop_cause` keeps its checks, with `log_stop: None,` in its complete literal, and gained the value with `stop: Some(Requested)` and `log_stop: Some(WriteFailed)`: the end of its `to_json` text and the read back.
- Case 23: `the_schemas_are_closed_and_inline_the_step_key` gained: the schema of `StepResult` has `properties.log_stop`, and `required` holds `exit` and not `log_stop`.
- Beyond the cases: `a_step_result_with_the_log_stop_twice_is_not_read`, for the fault the acceptance author could not seed (an accepted duplicate member): the member twice, also with `null` first, is an error (R4), and the same text with the member once reads.

### Departures

None from a statement. One thing the reviewer may want to know: `mod.rs` shows 2 removed and 2 added lines and not one added name, because `cargo fmt` rewraps the list; K1 allows the file.

### What ran

All in the task worktree, on macOS, output under `target/dev1-019/`.

- `scripts/check.sh` on the clean tree at 75166a5: exit 0 (`check-1.out`). 60 test results, 2 623 tests passed, 0 failed, 0 ignored. `contracts_step_log_state` 20, `contracts_state` 50, `skeleton` 43, `state_runs` 76.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0 (`clippy-linux.out`).
- The new target five more times (`new-1.out` to `new-5.out`): 20 passed each time.
- `cargo test -p pero-contracts`: 162 unit tests passed (`contracts-unit.out`).
- `git diff --exit-code f044311 HEAD -- tests/acceptance`: empty.
- Cases 35, 37 and 38 of `test-cases.md`: the filter of case 35 prints nothing and counts 4; 11 hunks, 29 and 7; no manifest, lock file, `CLAUDE.md` or concept file differs from main.
- After the runs `pgrep` found no `pero` process.

### What did not run

- Nothing ran on Linux; only the lint was built for the Linux target.
- The branch was not merged with main, as the main session said. Task 122 changes `crates/pero-wrapper`; whoever updates the branch repeats the search of section 9.4.

### Left under `target/`

`target/dev1-019/`: `edit.py` and the output files named above. Build output in `target/debug/` and `target/x86_64-unknown-linux-gnu/`. Nothing was written outside the worktree and nothing was deleted.

## Publish

Developer, step publish, attempt 1, on the branch `task/019-contracts-step-log-state`. No code and no test was changed.

### The merge

`git fetch origin`, then `git merge origin/main` at 9a879cb: clean, no conflict. The merge commit is 44322c8; it brings main e03e266 (122, 156, 135 and 113 since 29ab853).

### Case 39

`git cat-file -e HEAD:tasks/300-assembly/spec.md` on the merged tree fails (exit 128, the path does not exist), as statement F2 expects.

### The search of section 9.4, on the merged tree

`grep -rn "StepResult {" tests crates --include="*.rs"`: 38 hits, against 25 at 29ab853 and 37 on this branch before the merge. The one hit that came with main is a function signature, `tests/acceptance/tests/wrapper_grace_group/support.rs` line 297 (task 122).

- 12 complete literals: the 11 of sections 9.1 and 11, and the one of the new target (`contracts_step_log_state/examples.rs` line 127). Each names `log_stop`. Main brought no complete literal.
- 3 literals with `..`: `contracts_state/strictness.rs` line 185, and lines 477 and 484 of `crates/pero-contracts/src/state/step.rs`.
- The declaration, and 22 function signatures.

`cargo build --workspace --all-targets --locked`: exit 0, no "missing field `log_stop`".

### What ran, on the merged tree, on macOS

Output under `target/publish-019/`.

- `scripts/check.sh`: exit 0 (`check.out`). 64 test results, 2 866 tests passed, 0 failed, 0 ignored: the 2 845 of main, the 20 of the new target and the one new unit test of `step.rs`. `contracts_step_log_state` 20, `contracts_state` 50, `skeleton` 43, `state_runs` 76, `wrapper_grace_group` 5, `state_prune` 73.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0 (`clippy-linux.out`).
- `cargo build --workspace --locked`: exit 0 (`build.out`).
- After the runs `pgrep` found no `pero` process of this worktree.

### The freeze

- `git diff --exit-code f044311e62d12276d4a010f6d44f79b12b015178 HEAD` over `contracts_step_log_state`, `contracts_state`, `skeleton` and `state_runs` under `tests/acceptance/tests/`: empty.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: the eight added files of `contracts_step_log_state/` and the three changed files `contracts_state/examples.rs`, `skeleton/harness.rs` and `state_runs/support.rs`, nothing else.
- `git diff --numstat origin/main...HEAD` for the three: 5 and 1, 1 and 0, 1 and 0.

### Left under `target/`

`target/publish-019/`: the output files named above and the body of the pull request. Nothing was written outside the worktree and nothing was deleted.
