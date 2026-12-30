Verdict: changes requested

# 019-contracts-step-log-state: design review 1

Reviewed at c022798 (one commit on main 29ab853): `spec.md`, `test-cases.md`, `notes.md` and the section `## 019-contracts-step-log-state` of `docs/open-questions.md`, against `docs/concept.md` (“API and MCP”, “State files”, “Workflow definition”, “Process tracking”, “Logs”, the build plan), `CLAUDE.md` of this worktree, the specifications of 012 (S2, S3, S6, S13, sections 5.1, 5.5, 6, 10 and 11), 013 (D12, B13 to B20, the note for 152) with the wording of 021, 120 (section 10), 121 (D13, D15, G4, G9, H5, J1 to J5, section 11, LIM13) and its design review 1 (finding F3), the code of `crates/pero-contracts/src/state/` and `src/api/`, `crates/pero/src/engine.rs`, the three literal files of `pero-wrapper`, every file under `tests/acceptance/` and `crates/` that names `StepResult`, the local task branches (read with `git diff` and `git grep`, never checked out), and the board (branch `board`, read only).

This review is also the specification review of the eleven places of `tasks/012-contracts-state/spec.md` and of the seven lines in frozen acceptance files of 012, 020 and 110.

One finding blocks, of level P2: the rule that the task writes into S2 of 012 ends at “the first release of Pero”, and nothing in the repository says when that is. Everything the designer measured was measured again and holds. The member, its form, its bytes, the seven frozen lines, the four lines outside the contracts crate and the eleven texts need no change in substance; the other six findings are P3 and are small corrections of wording, best made in the same pass.

## What was run

All in the task worktree; no signal, no network (`cargo build --offline`), nothing as root, no file of the source tree touched.

- **A probe**, `target/dr1-019/probe/` (a crate with a workspace of its own and a path dependency on the real `crates/pero-contracts`; output in `run.out`). It defines the step result with the member as section 4 gives it, beside the real type of main, and takes the texts of X1, X2 and of the two schema blocks from the fenced blocks of `spec.md` itself. Result: `to_json` and `serde_json::to_string` of X1 and X2 are the four texts of section 6, byte for byte; without the member the new type writes E4 and C10 to C12 as main does; R1 to R7 hold input by input (absent, `null`, present in any order and with CRLF, sixteen wrong values, the member twice, the four near names, format 2 before the member, 288 prefixes of the 289 bytes of X1, and 100 000 brackets, which give `Invalid` without a stack overflow, on the main thread of the probe); V2 rejects its twenty inputs; `properties.log_stop` and `$defs.LogStopCause` equal the two blocks of section 10, and with those two removed the schema equals the schema of main as a JSON value; the validator accepts the eight documents of case 19 and refuses the twenty-one. The type of main answers `Invalid`, “unknown field `log_stop`, expected one of …”, for X1 and X2, also with `null`, and `Unsupported` for X1 with format 2 (statement F3).
- **The other choice of section 7**, in the same probe: the same type with `FORMAT` set to version 2. `from_json` reads E4 and X1 with `"format": 1` as they stand, with the one reader that exists (finding F4).
- **The edits of 012**, `target/dr1-019/apply012.py`: the seventeen fenced blocks of section 8 applied to a copy of the specification of 012. Every old text and every anchor line occurs exactly once; `diff -U0` gives 11 hunks, 6 removed and 28 added lines, 5 of them empty; the result is identical to the designer’s copy.
- **The searches.** `grep -rn "StepResult" tests crates --include="*.rs"`: 98 lines in 22 files. `grep -rn "StepResult {"`: 25 hits, of which 11 are complete literals (one in the contracts crate, three in `pero-wrapper`, one in `pero`, six in frozen files), two are literals with `..`, one is the declaration and eleven are function signatures. No alias of the type, no pattern that names its fields, no file that is not Rust names it, no stored schema or golden text holds a step result other than E4 and C10 to C12, and the only list of its member names is `REQUIRED` and `OPTIONAL` in `contracts_state/examples.rs`. The same search with `git grep` on the five task branches: no further complete literal.

Not run: the acceptance crate was not compiled with the seven lines and the member, because this role edits no source file and no copy of the repository was made; that the seven lines are enough rests on the search. `scripts/check.sh` was not run: the branch changes nothing that it checks. The macro `enum_text!` is private, so `as_str` and `Display` of the new enum were not run. No real wrapper was started.

## Rulings on the eight matters

### 1. The format version (A2)

**It is a decision this task may take, and it is the right one. No finding on the decision; F1 (P2) is about how its end is worded.**

- **Whose decision.** S2 of 012 is a decision of a contracts specification. It is not in the concept and not among the technical decisions of `CLAUDE.md`, which say only that a state file carries its version in `format`. 019 is a contracts task by the contracts owner, the one kind of task that may change a contract (`CLAUDE.md`, “Roles and the loop”), and 021 and 102 reworded merged specifications in the same marked way. The design rule “state files carry a format version” is kept: the file still carries `"format": 1`. The purpose the concept gives the version, “so a newer daemon can read older files”, is kept by R1, measured. The rewording is marked, recorded as A2 for the person, and section 7 says what happens if the person refuses.
- **Which builds can meet.** Call a build *old* when it is from before 019, *019* when it has the member and never sets it (M6), *123* when it sets it. A wrapper is the file at the daemon’s path at the moment a step starts, and it outlives a restart of the daemon. There are three ways to a mixed pair:
  1. Upgrade: the binary is replaced and the daemon restarted. Steps that were running finish under the newer daemon. The wrapper is older than the daemon.
  2. The binary is replaced and the daemon is not restarted. It starts newer wrappers. The wrapper is newer than the daemon.
  3. Rollback: the binary is replaced by an older build and the daemon restarted, while steps that the newer build started still run. The wrapper is newer than the daemon. Section 7 does not name this way (finding F3).

| The daemon | The wrapper | The result file | What the daemon reads |
| --- | --- | --- | --- |
| Any | The same build | With or without the member | The result |
| 019 or 123 | Old, or 019 under 123 (way 1) | Never has the member | The result, `log_stop` absent (R1). Absence then says nothing about the log (M6) |
| Old | 019 (ways 2 and 3) | Never has the member | The result, the bytes are those of main (W1) |
| 019 | 123 (ways 2 and 3) | May have the member | The result: 019 knows the member |
| Old | 123 (ways 2 and 3) | Has the member only when the wrapper gave the log up | `ReadError::Invalid` for such a result, every other result reads |

- **What the one losing pair shows.** By 120 a result that does not read counts as no result. In the engine stub of main (`crates/pero/src/engine.rs`, `end_attempt`) the attempt gets the end time at which the daemon looked, the reason `lost` and the detail “the step result does not read: the step result is not valid: unknown field `log_stop`, …”; the step is `lost` and the run `needs_attention`. With the concept’s rule for a lost step, a step that is safe to restart would be run a second time, and any other waits for resume or cancel. Is a finished step lost? Its work is not: the command ran to its end, its output files are there, and the result file stays on disk with the true exit, where a person or a newer build reads it. What is lost is the daemon’s record of the outcome: a step that succeeded is shown as lost and the run does not go on by itself. It is also a step whose log already could not be written.
- **Whether “nothing is released” carries the argument.** It carries the choice between `Invalid` and `Unsupported` wholly. Only an old build can see the difference between “version 1 with one more member” and “version 2”, an old build exists only as a development build with a stub engine, and the first build a user gets holds 019. It does not carry the reworded S2 as a standing rule: that needs an end that can be checked (F1). One more reason for the design’s choice, which the specification does not give: with version 2 the losing pair would lose every result of the newer wrapper, each being `Unsupported`, and not only the results of attempts whose log was given up.
- **Whether a note is enough.** Yes, for this task. A rule of the contracts cannot reach a build that is already built, the only rule that would help an older reader is to ignore unknown members, which `CLAUDE.md` forbids (“Serialization”), and the pair needs a development build from before 019 that runs real steps. The note for 300 and 232 should name way 3 too, and what a raised version does after the release; the notes below have the text.

### 2. The member

Right as designed. No finding.

- **Name and type.** `log_stop: Option<LogStopCause>` beside `stop: Option<StopCause>`: the same form, and the form the decision “Contracts” asks for (an `Option` that is left out when empty; the value a lower-case `snake_case` string). A flag left out when false would be a second form for an absent member; a text of the system’s error would be a free text in a state file.
- **Absent, `null`, wrong type, unknown value.** Measured: absent and `null` read as no value; a number, a boolean, a list and every other string, also `"capped"` and `"timeout"`, make the whole result `Invalid`. So a cause that is added later has the same effect between builds as a new member; the reworded S2 covers it (“an enum text”).
- **Position.** Declared last, so written last (012, F3); a later member follows it.
- **The schema.** `log_stop` is a property that is not required and allows `null`; the definition names the one text. No schema that Pero publishes changes.
- **One value now.** Right. The cap of 123 needs none: a capped log goes on to the end of the output and names its dropped middle in its header and in the note, which the API gives as an entry (013, B17 and B19), so a client can already tell it. A failed replacement of the file after which 123 gives the log up is covered by M1. GA3 of 122 would be a member of its own; its assumption is “not in the first version”.
- **A shape that spares the frozen literals.** Not now, and no finding. A `Default` has no honest value for the run, the step, the times and the exit. A constructor `StepResult::new(…)` with every optional member empty would not offend “data types only” (013 has `RunDetail::new`), but it reverses S6 of 012, and to gain anything the six frozen literals would have to be rewritten into the constructor form now, several lines each in three frozen files, where the design adds one line each; the examples of 012 are complete literals on purpose. The list line of case 44 changes for every new member whatever the shape, and the literal in `pero-wrapper` should name every member, so that the compiler makes the wrapper decide each new one. Before the release at most one more member of the step result is in sight (GA3). What the design does take is enough: its own target builds every value through one literal.

### 3. The frozen files of other tasks

**The seven lines are exact, necessary and sufficient by the search; they agree with the specification and are approved with it. One of them is an expected value (finding F2).**

- Checked at c022798, line by line: `contracts_state/examples.rs` 110 is `    ["stop"]`; 414, 659, 675 and 692 are the `stop` lines of `e4`, `c10`, `c11` and `c12`; `skeleton/harness.rs` 251 and `state_runs/support.rs` 258 are the `stop` lines of the two other literals; all eight spaces deep. File, line, old text and new text are enough for the acceptance test author and for a freeze record.
- **Line 110 is an expected value.** `OPTIONAL` is used once, by case 44 of 012 (`schemas.rs` 71): the names in `properties` of the schema must be the required and the optional members, as a set. The line changes what that case expects of the schema of `StepResult`. The change is right: case 44 tests D1 of 012, and T9 amends D1. Lines 2 to 7 change no expectation: they build the values that the cases built before.
- No other frozen file needs a change. The texts E4 and C10 to C12 keep their bytes (W1, measured); `FORMAT` stays version 1; `REQUIRED` is unchanged; the seven enums of cases 29, 30, 47 and 51, the types of case 49 and the names of `skeleton.rs` are explicit lists that a new enum does not enter; no test looks at `$defs` or at a description of a state schema; the wrapper targets read results with `from_json` and compare single members.
- **Section 9.4** (the same line for a complete literal that appears before the merge) is approved as a class of change: one added line `log_stop: None,` directly after the line of the `stop` member, nothing else. A site in a frozen file is still made by the acceptance test author, and the main session records the commit.

### 4. The lines outside the contracts crate

Handled the right way. No finding. “Work inside the crate your task owns” and “it must build and pass after every task” cannot both be kept to the letter by a new field of a shared type; the design takes the smallest reading: the same line in each complete literal, named file by file, no behaviour, held by K2 and by cases 27 and 35. Verified: `command.rs` 206 (the `stop` line is the shorthand `stop,`), `tests/real.rs` 43, `tests/listeners.rs` 49, `crates/pero/src/engine.rs` 279.

**122 does not touch them.** `git diff main...task/122-wrapper-grace-group` (79c514e, on main 29ab853) changes `lib.rs`, `sequence.rs`, `shell.rs` and four test files of `pero-wrapper` and adds the target `wrapper_grace_group`; it changes none of the four literal files, no file of `pero-contracts`, none of the three frozen files and not the specification of 012, and it adds no complete `StepResult` literal (one function signature in its new target). The only file that 019 shares with any branch in flight is `docs/open-questions.md`: 122 adds its section in the middle, so the two do not meet; 113, 135, 156 and 160 append at the end, as 019 does, which is the usual conflict of that file for whichever merges later.

### 5. The words of 012

All eleven places are marked, and no unmarked change exists: the diff of the copy has eleven hunks and nothing else. T1 is the pointer line in the form of 021; T2, T3, T4, T8, T9, T10 and T11 carry a parenthesis that names 019; T5 and T6 stand in a code block and are named by T7 under it. “Holds from the merge of 019” is the form 021 used. Three small points of wording are finding F5, and the term that F1 is about stands in T2 and T10.

### 6. Task 024

- **It is needed for the purpose on the board.** Confirmed in the code: `StepView::attempts` is `Vec<state::Attempt>` (`src/api/run.rs` 132), `RunLogResponse` has no place for the fact, and no type of `src/api/` names `StepResult`. With 019 and 123 the fact is on disk and reaches the daemon; a client of the API sees nothing until a member of `Attempt` exists and the engine copies it.
- **It is rightly a task of its own.** 019 could not reach the purpose alone in any case, because the copy is the engine’s. A member of `Attempt` changes the step state and what `run_show` answers, needs decisions that belong to a review of 013 (what the daemon copies and when, a sentence beside B20, whether `run_log` repeats it), touches at least nine frozen lines in files of 012, 110 and 112 and one in the frozen target of 113, which is in code review, and 123 and 300 wait only for the member of the step result.
- **What waits for it.** 200 must: it writes the end of an attempt, and designed before 024 it would need a follow-up task for the copy. 161, 152 and 153 should be designed after it, or each needs a small follow-up to show the mark. 151 need not wait: it passes `Attempt` through.

### 7. The test cases

Sound. Every statement that the acceptance target freezes has a case of kind A whose expected value was measured again here: I1 to I3, V1, V2, W1 to W3, R1 to R7, S1 to S3 and F1. Reading is covered for the member absent (10), `null` (11), present (12), of a wrong type and with an unknown value (13), twice (14), behind a newer format (15), under a near name (16), and for broken and deep input (17). Bytes are compared where the contract fixes bytes (6 and 7). No case needs a clock, a file or a process. I4, S4, M1 to M6, F2, F3, Q and K are of kind R or C, which is right: they are about the diff, about the writer of 123, or about a build that the branch no longer holds. Two cases of kind R are inexact (findings F2 and F6).

**A new target is right.** The cases in `contracts_state` would put twenty new tests and a module line into a frozen target of a closed task; a folder of its own keeps the frozen change of 012 at five lines of one file and gives 019 its own freeze. The price is one more test binary.

### 8. The size

Small in what it builds: about twenty lines of product code in one file, one re-export, five single lines in literals of three crates, eleven places of one specification, seven frozen lines and one target of twenty cases. One pull request. The specification is long for it, because it carries exact texts; that is the right kind of length here.

## Findings

### F1 (P2). The reworded S2 ends at “the first release of Pero”, which no session can find in the repository

Specification D6, D7, F2, sections 7, 8 (T2 and T10), 12 and 13, assumptions A2 and A5, and the same entries of `docs/open-questions.md`. `CLAUDE.md`, “Design rules” (state files carry a format version) and “Process” (sessions share no memory); concept, “Workflow definition” (format version); 012, S2 and S3.

T2 writes into a merged contract specification a rule that holds “until that release” and turns around “from the first release on”. No file says what the first release is or how a session learns that it has happened: `CLAUDE.md` and the concept do not use the word, and the one sentence on it is the status line of `README.md` (“Nothing is released yet”), which no task owns. The exemption is the cheaper way for every later contracts task, because it changes no frozen expectation of 012, so nothing will end it by itself. If it is still taken when builds are installed, an installed older build answers “not valid” for a newer file where S3 of 012 promises “this format is newer”, which is the case the version exists for.

**What closes it.** T2, and with it D6, F2, section 7, T10 and A2 in both files, name the end of the window as an event that a session without memory can check in the repository. The wording is the designer’s; the advice is the merge of 300-assembly, which section 7 itself names with 232 as what is missing for “a Pero that a user runs”, with a sentence that the person may name another moment when answering A2, in a file on main. Any event of that kind closes the finding; the bare term does not.

### F2 (P3). “No expected value of a frozen case changes” is not true of line 1 of section 9.1

Specification D12 and section 9.1; test case 29; assumption A6 in `docs/open-questions.md`; `notes.md`, point 7. 012, D1 and case 44.

Line 110 of `contracts_state/examples.rs` is the set of optional members that case 44 of 012 expects in the schema of `StepResult` (ruling 3). Section 9.1 says so itself in the second half of the sentence that begins with the claim. Test case 29 has the reviewer expect seven lines that are “each `log_stop: None,`” and that “no expected value of a frozen case is changed”; the diff that section 9.1 prescribes meets neither. Case 36 has it right. To resolve: say in the four places that one expected value changes, the set of optional members that case 44 of 012 expects for `StepResult`, because T9 amends D1, and that the six literal lines change none; word case 29 as case 36.

### F3 (P3). Section 7 names one way to the losing pair; a rollback is a second

Specification section 7 (the table and the paragraph under it), section 13 (the note for 300, 301 and 232); `CLAUDE.md`, “Steps survive a daemon restart”.

“It needs … a binary of a later development build put in its place without a restart” leaves out way 3 of ruling 1: a daemon of a newer build starts a step, the binary is replaced by an older build and the daemon is restarted, and the newer wrapper finishes under the older daemon. D7 and A5 stand, since both ways need a build from before 019. To resolve: name the second way in the table, and in the note for 300 say that a downgrade with steps still running is the same pair, and that with a raised format version the older daemon reads no result at all of a newer wrapper.

### F4 (P3). The cost of the other choice is described wrongly

Specification section 7 (reason 3 and “If the person refuses”), assumption A2 in both files. 012, section 5.1 (`from_json`) and section 10.

“With version 2, `from_json` needs a second reader for version 1” is not so for an optional member. Measured: with `FORMAT` at version 2, the reader that exists reads E4 and X1 with `"format": 1`, because step 2 of F7 accepts every version up to `FORMAT` and the member has a default. What version 2 costs is a version argument for `state_file!`, the frozen expectations of 012 that reason 4 lists, the question which `format` a value read from an older file carries (`to_json` refuses the value as read), and that an older daemon then reads none of the results of a newer wrapper. The person decides A2 from this text. To resolve: correct the three places.

### F5 (P3). Three points in the texts that are copied into 012

Specification section 8, T1 and T2; statement F2; 012, S3.

- T1 says “one sentence each in S2 and in the note for 120”; T2 adds three sentences and T10 two. “A parenthesis each” is exact.
- The last clause of the second sentence of T2, “a document written before the addition still reads, as the same value”, reads as a statement, while F2 of this specification words it as the condition (“when …”). It should be the condition in T2 too.
- S3 of 012 still ends “So a file of a newer Pero gives ‘this format is newer’, not ‘unknown field’”, which is no longer true between two builds inside the window. T10 says so in the note for 120, far from S3. One clause in T2 on what an older build then answers, or a mark at S3 named in T1, lets a reader of section 2 of 012 find it.

They are small, but the developer copies these texts character for character into a merged specification.

### F6 (P3). Two counts

Test case 28; `notes.md`, “What was run”.

- Case 28 says “the five rows and items T2, T3, T4, T9, T10 and T11”: six are named, and Q1 says six.
- The notes say that `grep -rn "StepResult {" tests crates --include="*.rs"` has 14 hits and that every branch has “the same 14”. It has 25 at c022798 (11 complete literals, 2 with `..`, the declaration, 11 signatures) and 26 on the branch of 122, the extra one a signature. The eleven sites and the conclusion are right; the acceptance test author is told to repeat this search and should not expect 14.

### F7 (P3). The note for 123 leaves three sentences of 121 that will be untrue

Specification section 13 (123) and assumption A4; 121, D15, LIM13 and A13.

The note has 123 reword J5 of 121. D15, LIM13 and A13 of 121 say that a client of the API cannot tell such a log from a complete one “until 019 and 123 are merged”; by A4 of this design that is so until 024 is merged and the engine copies the member. To resolve: add the three to what 123 rewords.

## For the person

1. **A2, the format version.** The design keeps the step result at version 1 and lets a contracts task add an optional member, a variant or an enum text to version 1 of any of the nine documents until the first release. The reviewer agrees with it: nothing is released, every older file still reads, and between two builds it loses less than a new version would. Two things are the person’s: the event that ends that window (F1; the advice is the merge of 300), and that the sentence decides this for all nine documents and not only for `log_stop`.
2. **A4, what a client sees.** With 019 and 123 a client of the API still cannot see that a log was given up. It needs `024-contracts-attempt-log-stop` and the copy in 200. The advice is to do 024 and to let the first version wait for it through 200.
3. Already with the person and not changed by this review: A11 and A13 of 121, and GA3 of 122.

## Notes

### For the main session and the board

- **019** keeps its line. Its purpose clause is reached only with 123, 024 and the engine’s copy in 200.
- **The freeze of 019**, once the design is approved: every file of `tests/acceptance/tests/contracts_step_log_state/`, and `contracts_state/examples.rs` (012; five lines, one of them the expected value of case 44 for `StepResult`), `skeleton/harness.rs` (020; one line) and `state_runs/support.rs` (110; one line). The three files reach main with 019, so the new freeze commit of 012, 020 and 110 is the commit of 019’s acceptance step.
- **024** stays on the board as a real task, part “Contracts”: the member `log_stop: Option<LogStopCause>` of `state::Attempt`, copied by the engine from the step result at the end of an attempt; the sentence beside B20 of 013; the decision whether `run_log` repeats the fact. Depends on 019, and should start after 113 is merged, because it adds a line to the frozen target of 113. Add 024 to what 200 depends on; note at 161, 152 and 153 that their designs come after it. 151 does not wait.
- **123**: add to its line that it rewords J5, D15, LIM13 and A13 of 121.
- Until 019 is merged, a branch that gains a complete `StepResult` literal needs the line of section 9.4 when it meets 019. Today none has one.

### For 123-wrapper-log-cap

- Set the member exactly as M1 to M5 say, in the function of `command.rs` that builds the result, which is the literal that 019 touches. State which failures give the log up, so that “exactly when” of M1 can be tested, and keep `exit`, `stop` and the times as J4 of 121 has them.
- The member reaches the daemon only when the result file can still be written in the folder where the log could not (121, design review 1, F3). A test of 123 should hold a failed append together with a result that is written.
- A wrapper of 123 under a daemon from before 019 loses the attempt when the member is present (ruling 1). That is between development builds and needs nothing of 123.

### For 024-contracts-attempt-log-stop

- `Attempt` is part of an API answer, and clients read answers strictly (013, the note for 152, A16): a daemon that writes the member and a client that does not know it meet as `ResponseError::Malformed` when the member is present. It is ruling 1 again, for the API.
- By the reworded S2 the step state stays at version 1 if 024 is merged inside the window that F1 asks to be named.
- The frozen sites today, a lower bound: six complete `Attempt` literals in `contracts_state/examples.rs`, one each in `state_runs/step_state.rs` and `state_logs/support.rs`, the list of case 45 of 012 in `schemas.rs`, which is an expected value, and one literal in `state_prune/support.rs` on the branch of 113. In `crates/`: `pero-contracts` (`step.rs`), `pero-state` (`file/logs/tests.rs`) and `pero` (`engine.rs`, where line 90 is product code, and `tests.rs`).
- Advice: keep to `Attempt`. `run_log` names the attempt, so a client can join the two answers, and a member of `RunLogResponse` would reach into the store of 112 and into 151.

### For 300-assembly, 301 and 232-ops-install (and 203, 212)

- A newer wrapper meets an older daemon in two ways: the binary is replaced and the daemon is not restarted, or the binary is replaced by an older build and the daemon restarted while steps of the newer build still run. The usual upgrade, replace and restart, gives only older wrappers under a newer daemon, which always reads.
- After the release, with a raised format version, the older daemon reads none of the results of the newer wrappers: every step that ends in that time is lost, run again when it is safe to restart, and otherwise its run needs attention. The instructions should say: replace the binary and restart the daemon at once; before a downgrade, let running steps end or cancel them.
- Worth a decision in 300 and a failure test in 301: whether the daemon checks, before it starts a step, that the file at its path is still the one it was started from.
- A lost attempt whose detail says that the result does not read still has its result file. 203 decides what resume does with it.

### For the acceptance test author

- The seven lines are exactly those of section 9.1. Record line 1 in `notes.md` as what it is: the expected set of optional members of case 44 of 012 for `StepResult`.
- Repeat the search of section 9.4 at the freeze. At c022798 it has 25 hits, 11 of them complete literals. The compiler is the last word: a literal that the search misses fails with a missing field as soon as the member exists.
- The crate does not compile until development. A stand-in for the type, with `StateFile` implemented by hand, is in `target/dr1-019/probe/src/main.rs` and in the designer’s `target/design1-019/proto/src/main.rs`, as long as the scratch folders are there.
- The text of X1 has 289 bytes with its line feed, so case 17 has 288 prefixes. Copy X1 and X2 from section 6; the probe compared those blocks with what the type writes.
- Keep to one complete literal in one helper and give no object for `log_stop`. Do not `match` on `LogStopCause` in the frozen target; compare with `==`. A second cause may come before the release and would break a `match` that names every variant, and a wildcard arm does not pass the linter while there is one variant.

## Left under `target/`

Scratch, ignored by git, inside the task worktree; nothing was written elsewhere and nothing was deleted.

- `target/dr1-019/board.md` and `board.err`: the board, from `git show board:tasks/board.md`.
- `target/dr1-019/grep-stepresult.txt` and `lit-*.txt`: the searches on main and on the five task branches.
- `target/dr1-019/apply012.py`, `apply012.out`, `012-spec-after.md`, `012.diff0`: the edits of section 8 on a copy.
- `target/dr1-019/probe/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `build.out`, `run.out`, `clean.out`. Its build output was cleared with `cargo clean` in that folder (1 688 files, 625.4 MiB).

They go with the worktree when the main session removes it; removing one before that needs `rm`, which no session runs.
