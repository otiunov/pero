Verdict: approved

# 159-api-stub-run-changes: design review 1

Reviewed: `spec.md` and `test-cases.md` of design iteration 1 (commit bf2f72f), the section `159-api-stub-run-changes` of `docs/open-questions.md` and `notes.md`. Read against the concept, `CLAUDE.md`, the contracts 013, 016, 012, 020 and 032, the stub tasks 154, 151, 156, 158 and 155, the access task 140, the engine specification on `task/200-engine-core`, and main at f0ba9cf, which holds 032, 030 and 028 beyond the base of the branch.

No P0, P1 or P2 finding is open. Nine P3 findings follow for the backlog; none changes a case or a line of code. The rulings on the seven points of the main session come after them, then what binds the acceptance test author and the developer.

The usual checks, in short. Every statement agrees with the concept and with the design rules and code rules of `CLAUDE.md`: callers go through `pero_access::admit`, time comes from the clock, the entropy of a run id is passed in, nothing is printed or logged, and no dependency is added. Nothing of the second or third wave is built: a start with `interval` or `run_id` and a rerun with `params` do not read (case 5). The assumptions A1 to A15 are in `docs/open-questions.md`, and none contradicts the concept. The task stays in `pero-api` and in one new acceptance target. It is compatible with main at f0ba9cf: 030 changed `crates/pero-api/src/stub/reload.rs` only where a file name is wrapped, and the counts of UT3 hold there (three places that read the clock, two `parse(`, one `check_bytes(`).

## Findings

### F1 (P3). “The stub never answers `internal`” stays in four merged places, and the design names one

`spec.md`, D5, section 7 and section 10, point 3; 013, B7.

From this task on the stub answers `internal` in one case (ID3). The sentence that says it never does stands as a general fact in four merged specifications: `tasks/151-api-runs/spec.md`, section 12 (the hand-over to 152 and 153) and section 7 (the row “013, B7”); `tasks/154-api-stub/spec.md`, section 7 (the same row); and `tasks/158-api-stub-run-log/spec.md`, section 7 (the same row). Section 10 of this design lists only the first as “read with ID3”, and its own section 7 has no row for 013, B7 at all. Three more places say the same of one command and stay true: 151, section 12 on the log, 156, D10 on an apply, and 158, D4 and its section 12 on a log.

What resolves it: a row “013, B7: kept in one case, ID3” in section 7, the four places in section 10, and the marker of ruling 4 at the note of 151.

### F2 (P3). The note for 152 and 153 does not say what their cases may not rest on

`spec.md`, section 12, “152 and 153”; FS1, FS2 and 5.7.

151, section 12 gave the clients such a list. This note gives only what is reliable, so a client designer has to collect the rest from the tags. The list that is missing:

- a second resume of one run (RE4, *shown*): a daemon answers `conflict` once the first has taken effect;
- the status in the answer of a resume and of a cancel (RE3, CA3): it stays as it was because nothing happens in a stub (CG8), and a daemon may already answer `running` after a resume;
- that a created run stays `queued` and a request stays unanswered for ever, so a second start of the workflow is refused for ever (CG8, LM2);
- the parameters of a rerun (RR8, *shown*);
- the limit outside the states of LM2, a run that needs attention among them (LM1, *shown*);
- a base of a rerun that is `queued` or needs attention (RR5, *shown*);
- a NUL in a parameter value and which of two faulty parameters is named (ST3, ST4, *shown*);
- the texts of 5.5;
- that nothing is recorded behind `internal`: 013, B6 lets a daemon leave a part of the effect;
- that the empty interval of a workflow with a schedule is the stub’s and not the daemon’s (ST6; section 7, the row “020, A9”).

What resolves it: the list in the note. Until then the main session gives this finding to the designers of 152 and 153 with their start.

### F3 (P3). Three sentences tagged `[frozen: 013, section 7]` are a reading of 013 and not its letter

`spec.md`, RE3, RE4 (first sentence), CA3 and CA6; 013, section 7, the rows `run_resume` and `run_cancel`.

- The status in the answer of a resume stays `needs_attention`, and in the answer of a cancel it stays as it was. That is CG8 (151, D1 and D8). 013 says only that the answer is the summary of the run. The same point of a start is tagged `[default: 5.7]` in ST7, “which 013 leaves between `queued` and `running`”.
- A resume of a run that has a cancel request is recorded (RE4, held by case 27). 013 says when a resume is a `conflict` and nothing about a run that is being cancelled; what a daemon does there is 203’s and 204’s (200, C8 and C11).
- A finished run that has a cancel request is `conflict` and not the success of A21 (CA6 before CA5 in CA1, held by case 33). 013 states both and not their order, and neither does 200, C1. The reading is the natural one: a `cancelled` run always has a cancel request, so the other order would never answer `conflict` for it.

None of the three contradicts 013, and no case changes. What resolves it: the tag `[default: 5.7]` for the first two, and a line in section 12 for 203 and 204 that the stub fixed these three readings, so that a daemon rule that differs comes back as a task of the stub with a reviewed test change.

### F4 (P3). LM2 tells runs apart by who made them, which the stub cannot do

`spec.md`, LM2 and CS3; 154, V4; `test-cases.md`, “What an acceptance case may check”, third point, and case 35.

LM2 covers “a run that a command of the stub created” and, of the seeded `queued` runs, only one beside at least `m` running ones. A stub that is made from a snapshot answers as the first does (154, V4; CS3), and in it every created run is a seeded run. So what LM2 promises for a created run already holds for every seeded `queued` run, and the exception for a lone seeded `queued` run is empty. Case 35 shows it: it starts `pair` on a stub made from a snapshot that holds one `queued` run of `pair` and no `running` one, which the third point forbids by its letter. The case holds all the same: one run or none of two, the answer is 200.

What resolves it: LM2 worded by state (“every `queued` run counts, whatever made it”), and the third point with it.

### F5 (P3). Check 54 also matches ordinary comments of the target

`test-cases.md`, case 54; FS2 and FS3.

The nine phrases are searched in every line of `tests/acceptance/tests/api_stub_run_changes/`, comments, doc comments and names of tests included. Two of them are plain English for this target: `has no step` is in “has no step state” (ST8, case 6), and `limit on parallel runs` is what cases 14 to 17 are about. A frozen file with such a comment fails the check, and the repair is a test change that goes through review.

What resolves it: binding 2 below, which is enough for this iteration; or a pattern that matches the phrases only inside a string literal.

### F6 (P3). Two small gaps in the acceptance cases

`spec.md`, RR6 and CC1; `test-cases.md`, cases 20, 21 and 26 to 29.

- RR6 promises that a `cancelled` base with an `ended_at` is accepted. Case 20 reruns a `failed` base and case 21 a `success` one; unit case 48 has `cancelled` only without an `ended_at`.
- CC1 says that a member passes in a folder-managed space as in an API-managed one. A start (7), a rerun (22) and a cancel (3, 30) are called in `team`; no resume is.

What resolves it: one assertion for the first, for example in a stub of `CH.run(R_E)`: `run_rerun(bob, E, report)` → 200 `{"run":S}` with `S` equal to `S_RR` but for `"based_on":"2026-12-07T00-00-00Z_gone"` and `"started_by":BOB`. Binding 6 lets the acceptance test author add it. The second is left as it is.

### F7 (P3). The value of `RUN_ID_TRIES` is “no promise”, and case 10 needs three tries

`spec.md`, 5.7, point 3; `test-cases.md`, case 10.

Case 10 passes two taken addresses and takes the third, so it holds only while the constant is at least 3. What resolves it: “at least 3” in 5.7.

### F8 (P3). Two slips of presentation

`spec.md`, D6 and 5.6.

- D6 quotes “the last completed interval” from “the concept, ‘Schedule and intervals’”. The concept has no section of that name; the sentence stands in “Intervals and memory between runs”. The quotation itself is right.
- The table of 5.6 is “in the order in which they are decided” and has M1 and M2 in the row `not_found`, above `forbidden`. They are decided after it, as CC2 says and case 4 holds; only the `not_found` of the space comes before. What resolves it: a row of its own for M1 and M2 below `forbidden`.

### F9 (P3). Case 17 gives three answers by their suffix only

`test-cases.md`, case 17; FS4.

“`run_start(bob, sandbox, wide)` three times → 200 with the suffixes `0003`, `0004` and `0005`” names no text, while FS4 asks for the whole body. The text follows from `S_NEW(wide, i)`; binding 4 says so.

## Rulings on the points of the main session

### 1. The contracts, and what a daemon would have to contradict

Every answer, status and error code follows the contract types and 013 and 016. Checked statement by statement: the four rows of 013, section 7 against section 4 and ST, RR, RE and CA; B1 to B3 against CC1 and CC2; the order of B4 and B5 against ST1, RR1, RE1 and CA1; B6 against CG3; A21 against CA5; 016, B31 to B33 against ST5, ST2, RR2, RE2, CA2 and ST9; 012 against ST5, ID5 and the summaries; 032 against D10 and ST8. The answers of a created run and of a recorded request were also read from a stub of main for seeds that hold them (“What was run”).

No statement was found that the daemon has to contradict at the level P0, P1 or P2. Where the stub and a daemon differ, each place with its level:

- **The interval of a manual run of a workflow with a schedule (ST6).** The daemon gives the last completed interval. Declared in section 7 and in A4. No level: ruling 2.
- **What follows a command (CG8).** A created run stays `queued`, a cancelled run is never stopped, a resumed run still needs attention. Declared (D1; section 7). No level; F2 for the note.
- **The status in the answer of a resume, a resume beside a cancel request, and a finished run with a cancel request.** F3, P3.
- **The parameters of a rerun, the bases of a rerun, the limit beyond LM2, the NUL rule.** *Shown*, held by unit cases only. No level.
- **`source_root` and the step states of a created run (ST8).** No answer of the API shows either difference: `run_show` gives `waiting` for every step in both, and `run_log` of a step that has not started is `not_found` in both (013, B12). No level.
- **`internal` behind the taken ids (ID3).** The same bound and the same code as 200, R7 with the mapping of 304. The stub records nothing behind it, which 013, B6 does not promise of a daemon: F2.
- **The order `invalid` before `conflict` (ST1, case 13).** The stub is right by 013, B4 and B5. The engine checks the parameters inside `start_run` (200, R4), and its section 8 has the `conflict` of the limit decided before `start_run` is called (the seam of R9). So 304 and 211 have to check the parameters before the limit, or a request with a faulty parameter for a workflow at its limit is answered `conflict` by the daemon and `invalid` by the stub. That is a note for 304 and 211, not a finding of this design.

### 2. The four points that are left to the person

- **The empty interval of a manual run of a workflow with a schedule (A4, ST6).** It is the simplest rule that a stub without a scheduler can have. The alternatives are worse: to evaluate the schedule in the stub would bring the zone database of the machine into every client test and would model a rule that 210 has not designed; to refuse such a start would leave the clients without a start of a workflow with a schedule. It does not contradict the concept, whose sentence is about the daemon, and section 7 says that the stub does less. A client test that shows the interval of the answer stays true when the daemon gives another interval, because a client shows what the API answers. The statement is a *default*, so a later function of the seed can state an interval without a change of a frozen case. Accepted. The point stays with the person as the design has it.
- **The parameter defaults of a rerun (A7, RR8).** The smallest rule, and the right one for a model: the values of the base would need rules for a parameter that the current version added, removed or changed, which is the design of 203. It is *shown*, only unit case 48 holds it, and case 22 says that it does not compare the parameters. Nothing is frozen that a decision of 203 breaks. Accepted, with F2 for the clients.
- **A run that needs attention counts toward the limit (A5, LM1).** *Shown*, in the direction of the cautious assumption of 200, A18, and FS2 keeps every acceptance case out of such a state. I checked the seeds of cases 1 to 39: no case starts or reruns a workflow that has a run which needs attention. `RQ` holds such a run of `adhoc-report` and `SIX` one of `wide`; the cases on `RQ` start `typed` and start or rerun nothing of `adhoc-report`, and those on `SIX` and `ALL` start `typed`, rerun `B` of `adhoc-report`, and name `wide` only in a resume, a cancel or a rerun that is answered `not_found`. Accepted.
- **`internal` from the stub (A3, ID3).** It matches the engine (sixteen tries, then the error that 304 answers as `internal`), it gives the clients a reliable way to the one code that they could not reach, and a client test of that answer stays true whatever the daemon decides, since `internal` is an answer of every command of a daemon (013, B7). Accepted, with F1 for the merged sentences.

None of the four freezes a wrong behaviour into the tests of 152 or 153.

### 3. The audit record

`started_by` of a created run and `by` of a recorded request are `Admitted::identity.actor()` (CC3, D14). That is what is asked: 013, B1 (“a command that records who did something records `Actor::User` with the name of that identity”), 140, section 1, and the design rule that identity goes through the authentication interface; `admit` is called once and before the state is read (CC1). The concept puts “who started it and how” into the run context (“Parameters, context and variables”), shows it with a run (“Investigation commands”), and asks that history records who started or changed a workflow (“Access”, “Audit”); the run context is that record for a run (200, section 8, the note for 304), so a stub without a history file loses nothing that a client can see. A rerun records its own caller and not the one of its base (case 20), an administrator without a grant is recorded by name (case 9), and a second cancel keeps the first caller and records the second nowhere, which is 013, A21 and not a choice of this task.

### 4. The amendment of the note of 151

The design amends nothing in place: commit bf2f72f changes `docs/open-questions.md` and the three files of the task folder, and no file of 151. It records the change as a “read with” (section 10, point 3), in D5, in its own note for 152 and 153 and in an entry for the person. So the change is marked in the documents of 159 and not at the sentence itself.

“Read with” is how the stub tasks have treated statements whose change the earlier task arranged (154, N3; 151, 5.7), and 158 was approved with it. This sentence is not of that kind: nothing in 151 arranged it, it is a hand-over to two tasks that are not designed yet, and from the merge of 159 it is false. For a merged sentence that stops being true the repository has a marker in place, `(Text of NNN: …)`, used by 123 and 124 in the specifications of 121 and 120 and by 030 in those of 155 and 131. That is the right way here too: a marker that begins “(Text of 159:” and says that the stub answers `internal` in one case, ID3 of 159, at the note of 151, section 12, and at the three rows of F1.

It does not block: the note of 159 for the same two tasks is explicit and newer, and F1 is P3. The marker is not work of the developer of this task, whose files are those of section 10. The main session gives it to the designer of 152, the first reader of that note, or opens a row for it.

### 5. The test cases

They hold every behaviour statement of section 6, the failures included; the table “Statements and their cases” was checked row by row, and the two gaps are F6. The acceptance test author can write cases 1 to 39 from the two documents and from the test cases of 154, 151 and 156 that they name, without reading code of the stub. The expected texts are given in full (`S_N1`, `D_N1`, `S_RR`, `S_L`, `S_P_C`) or as exact formulas over them; the one loose place is F9.

Every case was walked by hand against section 6: the entropies and suffixes, the counts of the limit, the order of the checks, the clock values and the states after each call. No error was found. The texts were then checked by a run, in a scratch copy of main (“What was run”): all of those that a stub of main can already produce agree with `test-cases.md`.

### 6. The frozen tests of earlier tasks

Verified on main at f0ba9cf. No frozen line calls one of the four commands on a `pero_api::stub::Stub`, and none expects the answer of 154, N1 from a stub: the search for `does not serve`, `not_served`, `NOT_SERVED` and `unavailable` over the five targets `api_stub*`, `contracts_run_source_root`, `contracts_reload_open_points` and `platform_walk` finds no line. The stub of `pero-api` is used by eight targets: the five `api_stub*`, `contracts_attempt_log_stop`, `contracts_run_source_root` and `dashboard_ui`. In them the names of the four commands and of their request types are found only in a helper `run_start()` of `api_stub_log` that builds a seed, in two lists of command names whose schemas are read (`contracts_attempt_log_stop/values.rs` and `contracts_run_source_root/values.rs`; the design names the first only, which changes nothing), and in `dashboard_ui`, where `pero ui` refuses the commands itself and forwards none (its case 30 serves a stub and expects that refusal for `workflow_pause`; its answers 503 are those of a socket without a daemon). Every other file under `tests/acceptance/` that names one of the commands is in a target that does not use the stub of `pero-api` (`contracts_api`, `contracts_api_workflows_daemon`, `contracts_state`, `api_server`, `access`, `skeleton`, `state_workflows`, `wrapper_run`, and the harness). No frozen seed calls `Seed::entropy`, so every frozen snapshot comparison holds with the entropy 0.

**No frozen line must change, and no diff file is needed.** In `crates/pero-api/src` the two texts of case 55 stand only in `stub/mod.rs` and `tests/stub.rs`, which this task rewrites; the macro of the same name in `crates/pero/src/backend.rs` belongs to the skeleton and is outside the path of that check.

### 7. The size

One pull request; no split and no new row. As merged, 151 has about 750 lines of product code, 800 of unit tests and 5 000 of acceptance tests, and 158 about 550, 890 and 4 900. The estimate of this task (400, 900, 4 000 to 4 500) is of that size or below it, and the argument of section 11 holds: the four commands share the callers, the address of a run and the removal of `not_served!`, and a half would rewrite the same two unit tests twice.

## What binds the acceptance test author

1. The branch is updated with main before the first test is written. Main is at f0ba9cf now; a trial merge of the branch with it is clean (`git merge-tree`), and the tests are written on the contract of 032.
2. The nine phrases of case 54 stand in no file of the target, comments, doc comments, names of tests and assertion messages included. “has no step state” and “the limit on parallel runs” are two that come easily; write “no state of a step” and “the limit” or “`max_runs`”.
3. No case rests on a *shown* statement, and none is added that does: no second resume, no parameters of a rerun, no NUL, no two faulty parameters, no start or rerun of a workflow that has a run which needs attention, no base that is `queued` or needs attention. Case 35 is written as it stands (F4).
4. Where a case names a text, the whole body is compared with it, read as JSON. The three answers of `wide` in case 17 are `{"run":S_NEW(wide, i)}` with the ids of the suffixes `0003`, `0004` and `0005`. Where a case gives a status and no text, only the status is asserted, and what the case says of the body beside it.
5. `RUN_ID_TRIES` is named and never written as a number, and no message of 5.5 is compared with a text.
6. The assertion of F6 for a `cancelled` base may be added, in its own test or beside case 20, with the text given there. It is not required.
7. No file under `tests/acceptance/` outside the new target changes, and none of the target is taken from another one.

## What binds the developer

1. LM1 is a count by status. The state keeps no mark of whether a run was seeded or created: a stub that is made from a snapshot answers as the first (154, V4; CS3; case 35).
2. The orders of ST1, RR1, RE1 and CA1 are kept as written: for a start `invalid` before the limit (case 13), and for a cancel the finished run before the run that already has a request (case 33).
3. The developer changes no merged specification. The marker of ruling 4 is not part of this pull request.
4. The search of the source (UT3) writes no number of `.await`, and the five places that read the clock are named in its comment.
5. Section 10 is the list of files. `crates/pero-api/src/stub/reload.rs`, which 030 touched on main, stays untouched.

## Notes that the main session carries to other tasks

- **152 and 153:** F2, and ruling 4 for the note of 151.
- **304 and 211:** the last point of ruling 1: the parameters are checked before the limit (013, B4 and B5).
- **203 and 204:** F3: the stub fixed three readings of the rows `run_resume` and `run_cancel`.
- **The person:** the four points of ruling 2 stand as the design has them in `docs/open-questions.md`; none needs an answer before this task goes on.

## What was run

All of it on the task worktree or on a scratch copy below it. Nothing was read from or written to the main checkout, and nothing was pushed. The two `cargo` commands were given the manifest of the scratch copy with `--manifest-path`, since a session of this loop runs one plain command per call and cannot change its directory first; their build output went to `target/` of the copy.

- `ls -d ~/.pero` at the start and at the end: no such directory, both times.
- `df -h` of the data volume before the build: 107 GiB free.
- Searches with `grep` and `git grep` over `tests/acceptance/tests/` of main, at 5390cdd and again at f0ba9cf, for point 6, and over `crates/pero-api/src/stub/` of main for the counts of UT3; `git diff --stat` of what 030 and 028 changed; `git merge-tree --write-tree` of the branch with main at f0ba9cf: clean.
- A scratch copy of main 5390cdd under `target/dr1-159/copy/` (`git archive`, unpacked), with one added file, `crates/pero-api/src/tests/dr159.rs`, and one `mod` line. `cargo test -p pero-api --lib dr159` there, through `--manifest-path`: 8 tests, all passed at the first run. What they hold:
  - the sizes and hashes of `YML`, `YM2`, `YM3`, `YM2B`, `YT`, `YW` and `YP`; every text reads, has no finding of layer 1 and has the limit that `test-cases.md` states;
  - `RunId::new` for the entropies of the cases, `k7f2`, `0000` for 1 679 616 and `41z3` among them;
  - `Stub::new` accepts `CH`, `SIX`, `ALL`, `RS`, `RQ`, the seeds of cases 9, 10, 11 and 13 to 16, and its snapshot equals each;
  - a stub seeded with each run that the cases expect (`N1`, `N2`, `N3`, `N4`, `N4D`, `RR`, `RR2`, the rerun of `F`, `L` and `P` with their requests, `N1` with its cancel) answers `run_show` and `run_list` with `S_N1`, `D_N1`, `D_N2`, `D_N3`, `D_N4`, `D_N4D`, `S_RR`, `D_RR`, `D_RR2`, `S_RP`, `D_L_R`, `D_L_CR`, `D_P_C`, `D_N1_C` and `S_ST(k)` as `test-cases.md` writes them, and `run_log` of a step of `N1` with 404 and `not_found`;
  - `space_vars` of `sandbox`, `team` and `system` gives `VS`, `VT` and no variable, which the prototype of the designer had not computed;
  - the messages `no_user`, `no_space` and `low` are those of the conventions, for an administrator and a space that does not exist too;
  - an apply of `YM2B` at `T(100)` gives the version 4, and a delete of a workflow with unfinished runs is answered 200 and keeps its runs (cases 12, 29 and 34);
  - every body of case 5 is refused by `decode_request` with the status 400, and the bodies of the other cases read;
  - `ParamDef::check_value` for the values of cases 13, 46 and 47, with the two texts of unit case 46.
- `cargo clean` of the scratch copy at the end: 635.6 MiB removed.

The four commands do not exist yet, so no expected answer of a command was produced by a run: those rest on the walk by hand.

## Leftovers

`target/dr1-159/` in the task worktree: the archive, the unpacked copy with the scratch test, three files read from other branches and one test output. It is under `target/`, which git ignores; `cargo clean` in the worktree removes it with the rest of `target/`. No `rm` was run. `notes.md` records it.
