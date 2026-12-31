Verdict: approved

# Design review 2 of 139-config-links-macos-26

Reviewed: design iteration 2, commit 11344cf on 60c4d7d. `tasks/139-config-links-macos-26/spec.md`, `test-cases.md` and `notes.md` (its section “Design 2”), and the section `## 139-config-links-macos-26` of `docs/open-questions.md`. Read as the difference to design 1, and the sections 2.4, 3 to 7, 9 and 11 of the specification as a whole.

While the review was written, the run of `check-macos` that the main session had started on main 76c2cb5 ended (run 52986044610, on macOS 26, with `--no-fail-fast`). Three targets failed there: `config_links` in the same four cases, `config_open` in six cases, `platform_open` in two. Section 5 rules on the eight new failures. In short: the six of `config_open` have the cause that the design names, and the change closes them; the two of `platform_open` are the failure that section 13 of the specification foresaw, in another crate, and are a task of their own. The run confirms the design and changes no statement of it.

No P0, P1 or P2 finding is open. Both P2 findings of review 1 are closed, its twelve P3 findings are taken, and nothing that design 2 changed opens a finding above P3. Five P3 findings are listed in section 3; none asks for a third iteration, and none stops step 2a or the development.

Every path below is relative to the root of the repository.

## 1. The findings of review 1

### Finding 1 (P2), one of the seven unit tests changes a result: closed

Design 2 took all four parts of what review 1 proposed.

- Section 9: the last part of the test of case 42 of 137 gets one staged answer, the first question about `g` is answered “a regular file”, and keeps `Err(Halt::OutOfDate)`. The section ends with the rule that guards the rest: a unit test of main whose expected result would have to change is a finding against the specification and is not changed.
- Section 8.3 (c): the starting state of case 42 of 137 gets the clause, with a mark of 139. The expected result of that case stands.
- Section 5: the doubles may stage an answer of `about` for one question by its number, as a value or as an error, and nothing may change what a double answers in a test of main.
- Section 9 and case 34: the test of 136 gets a third part, so that 136 X8, case (a), is still driven from end to end by one unit test.

This was checked by a run and not taken from the account of the design. In a scratch copy of 11344cf, with the change of K1 to K4, the seven tests with their new counts and the staged answer, and the cases 32, 34 and 30 (b) written out from the text of design 2 alone, `cargo test -p pero-config --lib --locked` on macOS 27.3.1 gave 126 passed and 0 failed. The numbers of case 34 hold as written: the text of `p` asked 2 times, `p` asked about 2 times, the entry `c` asked for its text 2 times. With wrong rules seeded into the walk:

| The rule of the walk | Result |
| --- | --- |
| The rule of main: `InvalidInput` from the text adds the part | Case 34 fails at the questions about `p`, 1 for 2. Case 32 fails at the questions for the text of `c`, 2 for 1. Case 30 (b) fails: the read returns the file `<c>/d/x` |
| The attempt ends at the first question without a text | Case 32 fails at the questions for the text of `c`. Case 34 passes, as it should: its first attempt is out of date by the look |
| A link without a text at the end check is taken for a link that did not change | Case 33 fails, 2 questions for 4, and no other of the 126 tests |

So the observation that case 32 got does show its one attempt, and case 33 is the one case that holds D6, as T6 says.

### Finding 2 (P2), no outcome for a run that did not run, and the time of day: closed

Section 11 was rewritten, and it now says when a run counts, what the publish session does on each outcome, and when it stops.

- V2, point 1, has three kinds of run, told apart by the one step `Build, formatting, linter and tests`, and says that the conclusion of the run as a whole decides nothing. Points 2 to 5 have the two conditions of a start, the one command, the wait of 45 minutes, the three starts in all, and the rule that a run that ran is never started again.
- V4 has the condition of merge and the way out when no run showed the three targets: the merge on the Linux check, the task open on the board, the next nightly run that ran decides.
- V5 has ten rows, two of them for a nightly run after the merge, and sends nothing back to design by itself.
- The numbers are assumption A7, in section 15 and in `docs/open-questions.md`, and the start of the run is the seventh entry for the person.

Checked against the repository and against GitHub, by reading only:

- `.github/workflows/check-macos.yml` has the job `check (macos-latest)`, the step `Build, formatting, linter and tests`, the limit of 30 minutes and the one group with `cancel-in-progress`, as section 11 says.
- `gh run view <id> --json jobs` shows the status and the conclusion of every step of a job. It was read for the run on main while that run was in progress: the five steps in front were `success`, and the step of the check was `in_progress`. So V2, point 1, can be decided from that record as written.
- `scripts/check.sh` writes `==> dashboard: install` as its first line, the line by which V2 decides whether a cancelled step had started.
- On main 76c2cb5 the test step is `cargo test --workspace --locked --no-fail-fast`, and it is the only line of the script that holds the flag: case 55 finds exactly that line.
- `config_links` has 20 tests, the number of V4 and of case 53.
- `.claude/settings.json` allows `gh run *`, which includes `gh run rerun` and `gh run cancel`. V2, point 5, forbids both by itself, which is right: the settings would not stop them.

The condition agrees with `CLAUDE.md`, “Tests”: the workflow gates nothing, and a run without a runner is ignored. No bound of A7 can hold the merge: each of them ends in the merge on the Linux check. That a red run in the three targets stops the merge is a finding from a run, as a failed integration test is one.

### The P3 findings 3 to 14: taken

| Finding of review 1 | In design 2 |
| --- | --- |
| 3. Case 32 does not show the one attempt | Case 32 counts the questions for the text of `c`. Ran, above |
| 4. No unit case for the end check | Case 33, and a row in T6. Ran, above |
| 5. K5 and K8 for a part with a NUL byte and `..` behind it | K5, K8, the new text of 136 X3 in 8.1 (c), case 30 (b). Ran, above |
| 6. Reading 43 cannot hold | Case 43 and the head of section 8 name the five old texts that stay |
| 7. A stale sentence in 136, section 10 | 8.1 (h) |
| 8. Section 14 does not name every place that follows a link | The list is there, with the second matter beside it: the reading of `InvalidInput` lived in `walk_from` alone |
| 9. “Nothing was kept” | The rows of the cases 27 and 20 in section 3 |
| 10. The flag is a precondition | Decided by the main session and merged as `005-check-no-fail-fast`; V1 and case 55 |
| 11. The start of the run needs the person | “The start” in section 11, V2, point 3, and the seventh entry for the person |
| 12. A red run after the merge | V5, the last two rows |
| 13. Section 5 too narrow for the doubles | Section 5 |
| 14. Case 25 hangs under a rule without a bound | Case 25: the double fails the test at the 1 001st question |

## 2. What design 2 changed, and whether it opened something

- **The staging of section 5.** It needs no change of the trait `Ask` and none of what a double answers in a test of main. In the scratch copy the double of main was enough as it is: a function with a counter in the place of its answer about an entry gives “the first question about `x`”. The words “by nothing that changes what a double answers in a test of main” are the right limit. Nothing opened.
- **The third kind of run, cut off.** It is needed: a newer run of the group or the limit of the job ends a step that had started, and such a run may have shown everything or nothing. Reading its log before a new start is right, and it stays inside the three starts. One outcome of it has no row: finding 1 below, P3.
- **The bounds of A7.** They are read from three runs and say so. They are for the person, and none contradicts the concept or a rule of `CLAUDE.md`. The run on main fits them: its step ran for 5 minutes with twelve failing cases. Nothing opened.
- **Case 55.** Right, and by now true: 005 is merged. It stays useful as the check that the branch was updated with main before the push.
- **The two new changes of section 8,** 8.1 (h) and 8.3 (c), and the two widened texts. A program applied all 22 changes to copies in memory: each old text stands exactly once in its file, each new text stands exactly once after the change, and an old text is left only in 8.1 (b), 8.1 (h), 8.2 (i), 8.2 (k) and 8.3 (c), where it is the start of the new one. That is what case 43 says. The pointer paragraphs count rightly: seven places in 136, ten in 137.
- **Section 3, T6 and section 14** say what review 1 found, and say it as it was found.

## 3. Findings

### 1. P3: two outcomes of a run have no row in V5

Specification, section 11, V2, point 5, V4 and V5; `CLAUDE.md`, “Tests” and “Push once per task”.

- A run ran, and one of the three targets failed without naming an answer: a round that the watchdog ended (Q4, 137 T4), or a case that is no swap case. The rows 3 to 6 all speak of a named answer, V2 forbids a further start “whatever it shows”, and V4 is not met.
- A run was cut off, and its log shows a failure only in a target in front of `config_link_premise`. By V2, point 5, it is “a run that ran” and is never started again, though it showed nothing about the three targets. Only the general sentence of V4 covers it.

Neither can do harm. The first is a red check on GitHub, which `CLAUDE.md` makes a finding that goes to development, and the second ends in the merge on the Linux check with the task open. But the publish session has to guess. What would resolve it: one row for a failure of the three targets that names no answer, saying whether the one further run that `CLAUDE.md`, “Tests”, gives a failure that may be flaky is allowed here within the three starts; and in V2, point 5, a cut-off run counts as a run that ran only when its log has a failure in one of the three targets or their three `test result` lines.

### 2. P3: a green run does not say whether the fault was met

Specification, section 2.4, Q5, V3, V4 and V5, the first row.

The first row of V5 reads three green targets as “the fix held on that system in that run”. That is certain only when the run met B1, and the first line of `config_link_premise` says whether it did: `<unanswered>` above zero. Both runs on macOS 26 that had these targets met the fault, the second in ten cases within seconds; the nightly run that passed, on 2026-12-29, was of a commit that had neither target yet. So a run there in which `config_links` and `config_open` are green is strong evidence already. The count makes it certain. What would resolve it: V3 reports the count of case 1 in words beside the lines, and the main session notes it on the board when it closes the task; with a count of zero it notes that the task was closed on a run that did not meet the fault, and the nightly runs go on being read by the last row of V5.

### 3. P3: with the run on main as the comparison, the second row of V5 is too mild for a target that passed there

Specification, section 11, V5, the second row; `CLAUDE.md`, “Merge”.

The second row merges the task whenever the three targets passed, whatever else failed, and leaves the comparison with main to the fix task that follows. It was written before any run with the flag existed. Now there is one: on main 76c2cb5 every target passed on that runner but `config_links`, `config_open` and `platform_open`, and `platform_open` failed in its cases 24 and 25 alone. So on the branch run:

- `platform_open` red in the cases 24 and 25 is known, is not of this task, and does not hold the merge.
- Any other red target passed on main. If it calls the walk of `pero-config` (the targets `config_*` and `preflight_*`, and those that start the daemon over a space folder), it points at this change, and it is read as the sixth row: no merge, a finding for development. If it calls no walk, it is a race that the run on main did not meet, and it gets its own task as the row says.

By K8 nothing of this is expected. What would resolve it: the main session gives the publish session the three red targets of run 52986044610 with their cases as the comparison, in words, as V2 lets it, and reads the second row in this stricter way when it merges. No text of the specification has to change for it.

### 4. P3: the specification does not hold the second run

Specification, sections 2.1, 2.3 (N5), 3, 13 and 15, and case 28 of `test-cases.md`.

The design was written from one log. The second run leaves a few of its sentences behind the facts; no statement K, Q, W, T or V is among them.

- Section 3 has the verdicts of four failures. Six more of `config_open` have the same cause; section 5.1 below has their verdicts.
- N5 and the third entry for the person say that nobody knows what the 39 other targets do. They are known now: two more targets are red, and the rest passed.
- Section 13 proposes the id `031-platform-open-follow-macos-26` for a task “only when a run shows the failure”. The run showed it, the id 031 is taken, and the main session opens it as `034-platform-open-macos-26`.
- Case 28 has the layout of the cases 20 and 21 of `config_open`, a path that crosses the replaced link two times, and does not say so. Its cell for the merged walk could name the third file, as the cases 21 to 24 name the answers of the first log.

Nothing of this is needed to build or to test the change: `config_open` is in D2, T6, section 9 and V4 already, by the target and not by its cases, and the changes of section 8 change a rule of 136 and name no case. So it is a note and not a change before approval. The verdicts are in this review, which travels with the task. If the task returns to design for another reason, the designer takes them into sections 2, 3 and 13. The developer carries one line: `notes.md` names run 52986044610 beside the run of F1 where it lists what the change answers.

### 5. P3: two things for the main session while the publish session waits

Specification, section 11, “What is on record” and V2; `CLAUDE.md`, “Push once per task”.

- V2 says that no other role session starts a workflow run. The main session is no role session, and it starts runs of `check-macos` itself. A run that it starts while the run of this task is queued or in progress ends that run, whichever branch it is for. The same holds for the run of 034. The main session starts none between the push of a task and the report of its publish session.
- “Publish one task at a time”: the pull request of this task stays open while its publish session waits for the macOS run, up to three runs of 45 minutes and the hour and a half around the nightly run. Every other publish waits for that long, the one of 034 too. That is the price of the condition of merge, and for a red main it is acceptable; it is named here so that it is expected.

## 4. Can the acceptance test author and the developer work from the text

Yes, both.

- **The acceptance test author** has Q1 to Q7, the three names of section 5, the cases 1 to 3 and case 54. Nothing of them changed in design 2. The helpers that the target is told to use exist: `pero_acceptance::wait_for`, `pero_platform::Platform::current()`, and `tempfile` and `pero-platform` among the dependencies of the acceptance crate, so no manifest changes (W3).
- **The developer** has K1 to K9, the unit cases 20 to 34, the seven tests of section 9 with what changes in each, and 22 changes of section 8 with exact old and new texts. Every unit case of 20 to 34 but case 25 with its count of 1 001 has now been written out and run against the change, by review 1 or by this review, from the text of the case alone. The one thing nobody ran is the unit cases on Linux; case 52 does that, and nothing in the cases depends on the system.

## 5. The run on main 76c2cb5, and the eight new failures

Run 52986044610, started by the main session, on the image with macOS 26, with the flag. Its step ran from 15:02 to 15:07 UTC and failed. Cargo names three targets: `config_links`, `config_open` and `platform_open`. Every other target passed. `config_links` failed in the cases 27, 20, 23 and 30 again, each with an answer of the shape it had in the first log.

### 5.1 The six failures of `config_open`

They are frozen cases of 136, and each names an answer. The code that was walked is `attempt`, `walk_from`, `look`, `open_step` and `twice` in `crates/pero-config/src/links.rs` as on main.

| Case | The answer | How the rule of main gives it | With K1 |
| --- | --- | --- | --- |
| 30, a secrets link that is replaced | The error `a symbolic link took the place of a part of the path while it was read` | The name is a link at every moment. An attempt ends as out of date only when the look finds a link at the end of the walked path, and the link is there only when `read_link` gave `InvalidInput` for it and the walk added it as a part. That happened in both attempts. The shape of case 30 of `config_links` | The entry is asked, it is a link, the text is asked again and followed: one of the two files |
| 35, a workflow link that is replaced | The same error | The same | The same |
| 20, a secrets path that crosses the replaced link twice | `Ok({"A": "made-up-four"})`, the file `r2/a.env`, which the path names at no moment | One walk used two targets of `cur`. A kept text is used again at the second crossing, so one crossing kept none, and a walk keeps none only on the arm for `InvalidInput`. The shortest way to this answer: no text for `cur` at the first crossing, `cur` became a part, the system followed it to `r1` and gave the text `../cur/a.env` of `r1/prod.env`; at the second crossing `read_link` gave `r2` | One text of `cur` is kept and serves both crossings: `r1/a.env` or `r2/b.env` |
| 21, a workflow path that crosses the replaced link twice | `Ok("three")`, the file `r1/files/b` | The same, the other way round: the first crossing by the system to `r2`, the second by the text `r1` | The same |
| 31, a link above a secrets file that is replaced | A read error with `Os { code: 22, kind: InvalidInput }` | No text for `cur`, `cur` became a part, and a later question of the attempt named a path through `cur`: the text of `prod.env`, the look or the open. The system followed `cur` in the moment of a rename and failed (B2). The shape of case 27 of `config_links` | `cur` is never a part of a walked path; no question goes through it |
| 36, a link above a workflow file that is replaced | The same | The same | The same |

**What is deduced and what is inferred.** The cases 30, 35, 20 and 21 follow from B1 alone, under the one premise of section 3 of the specification: the system answers rightly about entries that nobody changes. The two third files are deduced in the way that review 1 deduced case 23 of `config_links`. The cases 31 and 36 need B2 too, as the cases 27 and 20 of `config_links` do; B2 is no longer only inferred, see 5.2.

**The two third files, by a run.** A unit test in the scratch copy has the layout of case 20: `r1/s` with the text `../cur/a`, `r2/s` with `../cur/b`, the four files, `cur` with the text `r1`. The first question for the text of `cur` gives no text, and the link is replaced before the second is answered. Under the rule of main the read of `<c>/cur/s` returns the bytes of `r2/a`, the third file of the log. With K1 it returns the bytes of `r2/b`, with 2 questions for the text of `cur`: a file that the path named. K1 does not refuse there; it answers rightly. A refusal is possible only by K9 (c), sixteen questions without a text in one step, in both attempts.

**The planned unit cases have all three shapes.** Case 21 is the refusal of the cases 30 and 35: under the rule of main it gives that error, which the run of this review showed again. Case 22 is the question through the link of the cases 31 and 36. Case 28 has the layout of the cases 20 and 21 and holds that the second crossing takes the kept text and asks nothing; among the 22 seeded rules of review 1, “a text that came at a second question is not kept”, which would bring the third file back, failed that case.

**Must the text of the design name the six cases.** No: finding 4, P3. V3 reports every failed target with its lines, V4 has `config_open` as a target, the sixth row of V5 speaks of “a case of `config_links` or `config_open`”, and the changes of 136 in section 8.1 change the rule X3 and what follows from it. None of them is wrong or incomplete without the case numbers.

### 5.2 The two failures of `platform_open`

Cases 24 and 25, frozen cases of 135 and 026 in the crate `pero-platform`. In both, the name `p` is a symbolic link that is replaced by a rename with another link, and `open_regular` is called with `LastLink::Follow`. The answer was `Io` with `Os { code: 22, kind: InvalidInput }`: at call 11 in case 24, at call 868 in case 25.

**It is the same behaviour of that system, seen from the other side.** B1: `read_link` of a link that is being replaced gives `InvalidInput`. B2: when the system itself has to follow such a link, the question fails with `InvalidInput`. The design inferred B2 from two answers of the first log and predicted these two cases by reading (section 13); the run is the first direct sight of B2. The line of case 3 of `config_link_premise` will count it for a link above the last part.

**What it reaches, by the same run.**

| The open | Seen |
| --- | --- |
| `Follow`, the last part is a link that is replaced by a link | `InvalidInput`: cases 24 and 25 |
| `Refuse`, the name is a file itself and a link in turn | No `InvalidInput` in 182 540 calls: case 43 passed. By reading, the system does not read the text of a link that it refuses |
| `Follow`, the name is two files themselves in turn | No error in 40 000 calls: case 44 passed |
| `Refuse`, the name is two files themselves, or a file and a named pipe, in turn | No error: the reads of `config_open`, cases 33, 34 and 38, passed |
| Either mode, a link that is replaced stands above the last part | Not tested by a case of `platform_open`. The system follows such a link in both modes, so B2 reaches it. The cases 31 and 36 of `config_open` and 27 and 20 of `config_links` are that, through the walked path of main |

**The callers in the product.** `open_regular` is called in one place outside tests: `open_step` in `crates/pero-config/src/links.rs`, with `Refuse`, with the walked path. `Follow` has no caller in the product; one unit test of `pero-config` uses it. On main the walked path can hold a link that is replaced, by the rule of 136 X3, and that is how B2 reached the product. With K1 no part enters a walked path unless `symlink_metadata` said of it that it is no link, so the system follows nothing on the path that is opened.

**Does 139 depend on an open that can answer so.** No. K1 asks `read_link` and `symlink_metadata` for a walked path and one part more, and the last part is not followed. The open of the read stays `Refuse` on a path without a link. The reads whose name is a file and a link in turn, two files, or a file and a named pipe passed on that runner in this run (`config_open`, cases 22, 23, 33, 34 and 38), and so did the two with a folder that is moved away (32 and 37). What stays is a limit that 136 has on every system: a folder of the walked path that becomes a link after the walk asked. That is no name that is a link at every moment, and no frozen case has it.

**A second top-priority fix task: yes.** `platform_open` red on main is a red main in a crate that 139 does not own, with frozen tests of other tasks (W2, W4). 139 cannot take it. It is the row that section 13 foresaw, under the id that the main session gives it: `034-platform-open-macos-26`.

**Its smallest remedy** is to widen the two frozen cases, and with them the limit that `open_regular` documents, by the answer that was seen: on macOS, an open that has to follow a link which is being replaced by a rename can fail with `InvalidInput`, and nothing is handed out. That is what 026 did for the answer of Linux on ext4. The reasons:

- Nothing in the product is wrong: no code of the product follows a link through this function, and the function promises to report what the system did. Its documentation already tells a caller that must read through a replaced link to read every link itself and to call with `Refuse`.
- Opening again with a bound changes what 135 says of the function, “opened once”, cannot tell a replaced link from the other causes of that error, and still has an answer after the bound that the two cases would have to allow. It contains the widening and adds a behaviour that no caller needs.
- Taking `Follow` out changes the interface of 135, every frozen case of `platform_open` that opens with it, the cases 24, 25 and 44 among them, and a unit test of `pero-config`. That is a decision for 028, whose walk may leave the mode without a caller, and for the person (the sixth entry of section 15). It is not the smallest remedy for a red main.

The widening is a change of frozen tests: it goes through specification review, as `CLAUDE.md`, “Tests”, says, and case 58 of `platform_open`, which holds the third answer to one shape on Linux only, has to be read with it.

**The order of 139 and 034.** Neither waits for the other. They change different crates and different files, and neither needs the other to pass its own cases. The sentence of `CLAUDE.md`, “Tests”, by which a task waits for the fix of other merged code, speaks of a task whose own tests fail by that code; no case of 139 fails by `platform_open`. Main is green on macOS only when both are merged (V6). Whichever is ready first is published first; they are published one at a time, and their macOS runs share one group (finding 5). If 034 is merged first, the branch run of 139 can be green as a whole.

**For 028,** whose design waits for this verdict: B2 is seen, at the last part with `Follow`; a refused link at the last part gave no `InvalidInput` in 182 540 calls; nothing in the run speaks against B3. Section 12 of the specification stands as written.

### 5.3 The condition of merge of 139

It does not change. V4 names `config_link_premise`, `config_links` and `config_open` and says that what other targets did is no part of the condition, and the second row of V5 is exactly this outcome, with the task of section 13 named in advance. `platform_open` red in its cases 24 and 25 on the branch run is expected until 034 is merged, and holds nothing. What gets sharper with the known comparison is the reading of every other red target: finding 3.

### 5.4 What the run says about the premises, and what it leaves open

- **B1** was met again, in ten cases of two targets. All ten answers are of the three shapes that the rule of main gives from it: the refusal, a question through the link, and a result of two states. No failing answer is of another shape, and no case failed in which no link is replaced.
- **B2** was seen directly.
- **B3** has no answer against it. By the code, the error of the cases 30 and 35 comes only when `symlink_metadata` says “a link” of the name at the end of the walked path, in the last attempt and, with files that are there at every moment, in the first too: so it said so of a name that was being replaced, right after `read_link` had refused its text. The run does not prove B3: `config_link_premise` does not exist on main, and its case 2 is the test.
- **N3, how long B1 lasts,** is as open as it was. The calls that failed with that error needed B1 twice within one call and met that once in 642 to 7 180 calls in this run, which fits a short race at every question and says nothing certain. The line of case 1, with its longest run of questions without a text, is the measurement, and the fourth row of V5 is the outcome if the bound of 16 is too small.

A later run would change the design if it showed, in a target that calls the walk, an answer that the rule of main cannot give from an `InvalidInput` of the question for the text: a failure of a case in which no link is replaced; `NotFound` for a name that is there at every moment, or an error from `symlink_metadata` for an entry of a path without a link (N4, B3); the refusal `a symbolic link changed during each of the two attempts to read it` in a case that allows none, which would be the end check that D6 leaves as it is. Neither run showed any of these.

## 6. What was run, and what was not

Ran, on the Mac of the loop, macOS 27.3.1:

- A scratch copy of 11344cf under `target/dr2-139/ws/`, with the file `crates/pero-config/src/links.rs` of the scratch copy of review 1 and four tests written for this review: the cases 32, 34 and 30 (b) from the text of design 2, and the layout of case 20 of `config_open`. `cargo test -p pero-config --lib --locked` six times: with the change (126 passed, and 127 with the fourth test), and with the three seeded rules of section 1 and the rule of main once more for section 5.1.
- The program of review 1 that applies section 8 in memory, against the 22 changes.
- Read from GitHub: `gh run list` for the workflow `check-macos` and `gh run view` for run 52986044610, once each, while that run was in progress; and `gh run view` for the nightly run of 2026-12-29, for its commit. Read from the two logs that the main session saved: the lines of the failing targets. No workflow was started, started again or cancelled.

Not run: anything on Linux; anything on macOS 26; the premise target, which does not exist yet; `scripts/check.sh`; case 25 with the double that fails above 1 000 questions.

`ls -d ~/.pero` at the start and at the end of the session: “No such file or directory”, both times.

## 7. Leftovers

Recorded in `notes.md`, section “Design review 2”: the folder `target/dr2-139/` in the task worktree, ignored by git. Its build output was removed with `cargo clean`. Nothing was deleted otherwise, no container ran, and no process was ended with a signal.
