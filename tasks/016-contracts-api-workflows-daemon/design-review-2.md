Verdict: approved

# 016-contracts-api-workflows-daemon: design review 2

Reviewed: `spec.md` and `test-cases.md` at commit 361da65 and what iteration 2 changed in them (`git diff 767e8a8 HEAD`), `notes.md` (“Design, iteration 2”), `design-review-1.md`, and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md` (A23 to A49, nine questions passed on, the note for the person), against `docs/concept.md`, `CLAUDE.md`, the record and run types of `crates/pero-contracts/src/state/` and the board on the branch `board`. The designer’s prototype and model in `target/design-016/` were run, and the rules of the reload were written a second time, from the text of B38 to B41, as an independent model.

Findings: P0 none, P1 none, P2 none, P3 seven (findings 1 to 7, all new). The P2 finding of review 1 is closed, and its twelve P3 findings are resolved.

The reload is now exact. Four steps decide every combination of files and records; what they do does not depend on the order of the files; a second reload changes nothing; and no step accepts a file that fails a layer, raises a version without a new hash or lets an accepted copy and its record disagree. The one place where a broken file still costs a running workflow is recorded as an assumption and is finding 1. The seven P3 findings are for the backlog; none needs a change before the acceptance tests are written.

## The findings of review 1

| # | Level | State | Where |
| --- | --- | --- | --- |
| 1 | P2 | Closed | B38 to B41 as four steps; D43; the comments of `ReloadOutcome::Removed` and `ReloadedFile::workflow`; `Ex27`; A46 to A48; case 173 (kind A) and cases 174 to 204 (kind B); the notes for 111, 150, 220 and 222. See point 1 below |
| 2 | P3 | Resolved | M3 excepts the list form and a member of an inner object; cases 135 and 136 have `["0.1.0"]` and `{"later":{"version":"9"}}`; the reader of the prototype is written by hand and keeps the statement |
| 3 | P3 | Resolved | Cases 127, 134 and 137 give the equal keys in falling order; cases 170 to 172 are lists of 60; case 151 and Q15 have `version` in a show request |
| 4 | P3 | Resolved | `Ex22`: `sandbox` lists `browsers` and `db` with the numbers of `team`; case 138 |
| 5 | P3 | Resolved | The comments of `WorkflowListResponse::new` and `DaemonReloadResponse::new` |
| 6 | P3 | Resolved | B36, B37, D42, A40; a question passed on to 131 and 211 |
| 7 | P3 | Resolved | The notes for 111, 221 and 222; the two questions in `docs/open-questions.md` |
| 8 | P3 | Resolved | “Board” of section 11: the rule and a row for 100, 101, 111, 131 and 140. See point 4 |
| 9 | P3 | Resolved | The notes for 152 and 153 |
| 10 | P3 | Resolved | A49; B23; the note for 100 |
| 11 | P3 | Resolved | B35 and D31 promise the request; the coverage table names case 147 |
| 12 | P3 | Resolved | A44 says what no command reads |
| 13 | P3 | Resolved | The note for the person; D28 and the note for 220 use its words. See point 5 |

## Findings

### 1. P3: a fault of layer 1 removes a workflow whenever its record names a path that is gone, and only the form “in one change” is recorded

- Specification: B39, step 4 and the bullets after it (“a rejected file changes nothing”; “a file that is moved and broken in one change”); D43; A48; cases 187 and 188.
- Rules: concept, “Preflight check” (gate on reload: “the daemon does not accept the new version, keeps the last valid one”), “Workflow version” (“a file that fails the check on reload therefore changes nothing”), “Investigation commands” (a workflow of a folder-managed space is deleted by removing its file); `CLAUDE.md`, “Design rules” (the daemon keeps the last valid version).

Step 4 keeps a workflow by two links: a file that names it, and the file of its record when that file was rejected. A file that fails layer 1 names nothing. So once a record names a path that no longer exists, the workflow is held by the name alone, and the next fault of layer 1 in the file that named it removes it. Case 188 and A48 record this for a rename and a fault in one change. It also happens over two reloads, from every state in which a record keeps a path that is gone because the files that name the workflow were rejected (the ends of cases 185, 187 and 189). Case 187 ends with `nightly` at version 2 and a record that names `P/pero/nightly.yaml`, which is gone; when `P/pero/night.yaml` then gets a fault of layer 1, the answer is `rejected(P/pero/night.yaml, –, –; L1)` and `removed(P/pero/nightly.yaml, nightly, 2)`. The same two faults in a file that was not renamed keep the workflow at version 2 both times (both sequences were run on the model). So whether a broken edit stops a running workflow or keeps its last valid version depends on the path of the file alone.

This does not block: the rule is exact, the daemon cannot see a rename, the reading taken is the simplest one that the concept allows, and it is recorded. But it is the one place where the reload gives up “keeps the last valid one”, and neither a case nor A48 shows the form in two steps.

Resolved by a case of kind B that starts from the end of case 187 with the file as `X`, and a sentence in B39 and A48 that says it in general: a workflow whose record names a path that is gone is removed as soon as no file that passes layer 1 names it. If the person wants the gate to hold here too, that is a later contracts task; one way is that a file that fails layer 1 but whose `name` still reads counts as naming its workflow in step 4.

### 2. P3: nothing binds 150 and 222 to the cases of kind B

- Specification: `test-cases.md`, “Kinds” (B) and “The reload: kind B”; section 7, first paragraph; the notes for 150 and 222; case 202.
- Rules: `CLAUDE.md`, “Tests” (acceptance tests are written from the approved specification of their task and frozen with it) and the table of what each role leaves behind.

The kind is sound (point 2 below). What the process does not give is the check that the cases are taken over. The acceptance test author of 150 writes from the `test-cases.md` of 150 and not from this file, so a case of kind B becomes a test only if the designer of 150 lists it there as an acceptance test and the design reviewer of 150 looks for it; the same holds for 222. Two things in the cases cannot be arranged from outside a daemon process: action (1) of case 202 sets the order in which the files are read, and the cases have two callers, `bob` and `carol`, and start from a record that a third user, `alice`, accepted at `T0`. And 150 gets a model of B39 in its stub with 31 tests, next to the server.

Resolved by one sentence in each of the two notes, or in what the main session records on the board for 150 and 222: the design of the task lists the cases 174 to 204 in its own `test-cases.md` as acceptance tests; its design review checks that none is missing; the task chooses the level at which the order of the files, the caller and the records at the start can be set; and the designer of 150 judges whether the reload part of the stub needs a split.

### 3. P3: the note for 222 can be read as ruling out the check of file dates

- Specification: the note for 222 (“the same four steps for the periodic check”; “so it cannot decide by file dates alone which files to look at”); B39 (“reads every workflow file of the space”); B41.
- Rules: concept, “How the daemon learns about changes” (“a check of file dates every half a minute”); `CLAUDE.md`, “Design rules” (“a periodic check of file dates”; the lightness budget, close to zero CPU for an idle daemon with 100 workflows).

The sentence about file dates has the command as its subject, and for the command it is right. Read together with “the same four steps for the periodic check” it suggests that the periodic check reads and checks every file every half minute, the rejected ones included. The rules need only the outcome of the four steps: a check that remembers the path and the date of every file it has seen finds a new path, a missing path and a changed date, and has to read nothing else.

Resolved by saying so in the note: the periodic check may pass over a file whose path and date it has already seen, and whether it looks again at a rejected file whose date did not change, because the environment may have been repaired, is 222’s to decide within the budget.

### 4. P3: a run that is under way can lose or change its source root, and no task is told

- Specification: B31 (case 2; “Runs that were started before the command keep the copy they started from”), B32 (“go on to their end”), B39, step 3 (b) and step 4; section 11 has no note for 200.
- Rules: concept, “Spaces and sources” (a working directory that starts with `./` is relative to the root of the source; the source root of an applied workflow); `CLAUDE.md`, “Design rules” (“The resolved path is recorded in the step state”; steps survive a daemon restart); 012, `RunContext` and `ActiveRunMarker`.

The source root is kept in the record alone: neither the run context nor the active run marker of 012 holds it. Several rules change or remove the record while runs go on: an apply and a record that follows its file give it another root, and a delete and step 4 remove it. A later step of such a run whose working directory starts with `./` then runs from another clone, or resolves to nothing, also after a restart of the daemon. This is no defect of a type of this task, and B31, B32 and the removal by the reload had it in iteration 1; iteration 2 adds one more way into it, step 3 (b).

Resolved by a question in `docs/open-questions.md`, passed on to 200, and a note for 200: from which root does a step of a run under way resolve `./` after the record has changed or is gone? If the answer is the root that the run started with, the run context needs it, and that is a contracts task.

### 5. P3: two documentation comments do not cover what step 2 and B40 do

- Specification: section 5.6, the comments of `ReloadedFile` (“found changed, new, broken or gone”) and of `ReloadOutcome::Rejected` (“the daemon keeps the version it had accepted before”); B39, step 2; B40; X11.

By step 2 an unchanged file, the accepted copy itself, is listed as `rejected` because another file names its workflow (case 180): it is none of “changed, new, broken or gone”. And a rejected file can name a workflow that does not exist, so that no version is kept (cases 181, 191 and 201). X11 makes these words the public documentation. Resolved by a clause in each comment.

### 6. P3: one clause of the note for the person can be read two ways

- Specification: the note “For the person” in `docs/open-questions.md` (“with the secrets of the space that the step names”); A32, D28.
- Rules: concept, “Preflight check” (layer 2: a secret “exists in the space or its parent”), “Space inheritance”.

“The secrets of the space that the step names” reads as the secrets that the step names, or as the space that the step names, and it leaves out the secrets inherited from the parent. The sentence after it states the whole reach, so nothing is understated. Resolved by: “with those secrets of the space, the ones inherited from its parent included, that the step names”.

### 7. P3: the version of a workflow that comes back after a removal is open, and B31 reads as if it were not

- Specification: B31, case 1 (“one more than the accepted one, and 1 for a workflow that never existed”); B39, step 3 (c); the notes for 111, 150 and 221; the question passed on about what a removal keeps.
- Rules: concept, “Workflow version” (the version is stored in every run).

Neither half of the parenthesis holds for a workflow that existed and was removed. The question is rightly passed on to 111, 221 and 222, with the advice of review 1 that the count goes on, and no case of kind B accepts a workflow that existed before. But 150 is told to cover B21 to B43 with its stub, and a stub has to give some number: a test of 150 for a delete followed by an apply, or for a file that is gone and back, would freeze that number before 111 decides. Resolved by a clause in B31 and a sentence in the note for 150: no test fixes the number until 111 has decided.

## The points that were asked

### 1. The P2 finding of review 1: closed

Each sequence was followed by hand against B39 to B41 and run on the independent model. `P` and `Q` are the two sources of `test-cases.md`; the start is S1, `nightly` at version 2 with the copy `N2`, accepted by `alice` from `P/pero/nightly.yaml`.

| Sequence | The answer | Accepted afterwards, as `workflow_list` and `workflow_show` give it | A live workflow removed? |
| --- | --- | --- | --- |
| Two files of one source name `nightly` (case 179) | Both `rejected`, each with a finding that names the other; the same in every later reload | Version 2, the hash of `N2`, by `alice` at `T0`; `yaml` is `N2` | No |
| Two files in two sources, both with the accepted bytes (case 180) | Both `rejected`: the file of the record has no priority | Unchanged | No |
| The duplicate is taken away again | The copy goes: no entry, or `accepted` with version 3 when the remaining file has new bytes. The original goes: no entry, and the record follows the copy | Version 2, with the new `source_file` and `source_root` when the record followed; or version 3 | No |
| A duplicate appears while a run is under way | As in the first two rows: nothing is recorded | The run goes on from the copy it started from, and the schedule still starts version 2 | No |
| Renamed, bytes unchanged (case 183) | No entry | Version 2 by `alice` at `T0`; `source_file` is the new path | No |
| Moved to the other source (cases 184 and 185) | No entry when layer 2 passes under the new root; `rejected` with the workflow and version 2 when it fails there | The record with the new file and root; or unchanged, with the old root for `./` | No |
| The `name` inside the file changed (cases 190 and 191) | `accepted` for the new name with version 1, then `removed` for the old one; `rejected` under the new name when layer 2 fails | The new workflow at version 1 and the old one gone; or the old one unchanged | No: the folder no longer holds the old name |
| The file is gone and another file names the workflow (cases 186, 187 and 189) | Other bytes: `accepted` with version 3 and no `removed`. The same bytes: no entry. It fails layer 2: `rejected`. Two files appear: both `rejected` | Version 3 at the new place; or version 2, unchanged | No |
| Two records name one path (cases 196 to 199 and 204) | A fault of layer 1 in that file keeps both workflows; when the rejected files are gone, the workflow that no file names is `removed` | Two workflows show one `source_file` for as long as a rejected file holds the older one | No |
| The same after a restart of the daemon, and in the periodic check | The four steps use the files, the records and the environment and nothing that the daemon remembers between two reloads, so the answer is the same; the periodic check records `Actor::Daemon` | As above | No |
| The file is gone for one check and comes back (case 178, then the file again) | `removed`, then `accepted` | The version that comes back, the paused state and the last interval are passed on to 111, 210, 221 and 222 | Yes, as the concept has it: a file that is gone is a deleted workflow. The advice of review 1 stands, and finding 7 is about the number |
| Renamed with a fault of layer 1, in one change (case 188) or in two (the end of case 187, then the fault) | `rejected` without a workflow, and `removed` | No workflow | Yes: finding 1 |

Against the rules on versions, copies and the gate:

- A version rises only in step 3 (c), by one, for a hash that is not the accepted one. A record that follows a file (step 3 (b)) keeps its version, its hash, who accepted it and when, and the accepted copy is not written. So the equalities of B23 hold in every state, also while two records name one path.
- No file that fails a layer becomes an accepted copy or changes a record: step 1, step 2 and both failing branches of step 3 reject, and a rejected file changes nothing. An unchanged file is not put through layer 2 again, which is what the concept asks: the gate runs “on the changed workflows”.
- A workflow is never removed while a file that passes layer 1 names it, nor while the file of its record is rejected. Runs start from the stored copy throughout.

On the independent model, 20 000 random sequences of six reloads each (four paths in two sources, three names with three contents each, two contents that fail layer 1, layer 2 failing under random roots) kept these, checked after every reload: every order of the files gives the same entries and records; a second reload changes no record and answers with exactly the `rejected` entries of the first; an answer without a `rejected` entry leaves files and workflows one to one; a file that alone names its workflow and passes layer 2 is the accepted copy after one reload; a record changes only as step 3 (b) or 3 (c) says, and never to a rejected file.

Each rule is checkable: every branch of the four steps and every clause of B40 has a case with the exact entries and records. One branch has none, step 3 (b) for the same path under another root, which the setting of the cases cannot build; the rule is clear without it. What the concept does not decide is recorded: A46 (several files), A47 (a moved file), A48 (when a workflow is removed, the two entries of one file, moved and broken), and as questions passed on the audit record when a record follows its file, the notifications, a change of the management mode and what a removal keeps.

### 2. The kind B

It is a sound thing for this task to carry. Section 7 already held rules that no function of the module can check, with a coverage table that names the tasks that owe the tests; 013 was approved in that form. Kind B is the same hand-over with the expected answers written out, at the place where the rules are decided, so the stub of 150 and the daemon of 222 are tested against one reading. Nothing of it weakens what the acceptance test author of 016 writes now: “Kinds” says in so many words that nobody of 016 writes or runs a case of kind B, the cases of kind A are complete by themselves and now include 170 to 173, and every statement that iteration 2 changed in section 6 has its case of kind A (M3: 135 and 136; O1, M2 and M4: 127, 134, 137 and 170 to 173; M5: 138 and 173; K11: 158; Q15: 151).

Who writes them is clear at the level of the task (150 for the stub, 222 for the daemon). Who checks that they are taken over, and at which level they can be run, is not: finding 2.

The expected results are right by the rules. The entries and records of cases 174 to 201 and 204 were followed by hand, compared line by line with the output of the designer’s model, and the model itself was read against B39 and B40; case 203 was read in its test. The list of case 202 of the cases without a `rejected` entry (174, 175, 178, 183, 184, 186, 190, 194, 195, 198, 199 and 200) is complete, and the order of the entries agrees with M4 in every case.

### 3. The changes for the twelve P3 findings

No new defect, no contradiction with an unchanged part, and no rule without a case or a task that owes one.

- B23 and A49; B35 with D31 and case 147; B36 and B37 with D42, A40, the comment of `SpaceStatus::pools` and `Ex22`: each agrees with the others.
- The texts of `Ex22` and `Ex27` in `spec.md` are byte for byte what the prototype prints. `Ex27` agrees with B39 and B40 and with the record `AW`.
- “The long order” of cases 170 to 172 is right (the keys `d`, `b`, `a`, `c` in turn with the numbers falling from 100), and the designer’s test shows that an unstable sort and a tie-break by the number each give another order.
- The message of case 151 for the show request, with column 40, is what the prototype gives.
- M3 can be kept by a short reader written by hand, as the prototype now has it.
- A40, A41 and A44 read the same in section 12 and in `docs/open-questions.md`.

Two comments that the new rules outgrew are finding 5.

### 4. The board

Right and complete by the design’s own reason. Section 11 has notes for eighteen tasks, and “Board” accounts for each: 111 and 131 get 016 in “Depends on”; 100, 101 and 140 get a note only; 150, 161, 210 and 220 already name 016; 211, 221, 222, 152, 153, 132, 231 and 300 reach it through a task they depend on; 160 has nothing new. This was checked against the “Depends on” column of the board as it is now. The three notes carry what their tasks must keep without a type of 016. The note for 101 gives the form of a message by pointing to the note for 100; both are recorded together and 101 depends on 100, so nothing has to change. If finding 4 is taken, 200 reaches 016 through 112 and 132 once 111 and 131 depend on it.

### 5. The note for the person

It now states the reach of a probe fully and plainly: who runs what, as which user, with which secrets, in which directory, that the reach is everything the daemon’s user can read and write, that this is the reach every step has, and that what the check adds is who can use it. Finding 6 is one clause. The final wording, from `docs/open-questions.md`:

> **For the person:** a member of a folder-managed space cannot change its workflow files through the API, but can make the daemon run a command of their own. `workflow_check` takes the text of a file from the caller and runs its probes, and a probe is a shell command that the caller wrote. It runs as the operating system user of the daemon, with the secrets of the space that the step names, in a working directory under the apps root or, for a directory that starts with `./`, under any absolute path that the caller sends as `source_root`. So what a probe reaches is not limited to the space: it reaches everything that the daemon’s user can read and write, the secrets file of another space included. This is the same reach that a step of any workflow has, which the concept names as a known limitation in “Access to spaces” (“every step runs as the daemon’s operating system user”, so developers who share one daemon trust each other). What the check adds is who can use it: a member who cannot write to the folder of the space, and so could not add a step there, can still run a command through a probe. The design follows the concept here: the check is a member command, and its third layer runs probes with the real environment. If a member of a folder-managed space should not be able to do this, the check needs a rule of its own, for example probes only for the accepted file, and that would be a change of the concept. The specification advises 220 to log who ran a check with probes.

### 6. Anything of level P0 to P2 that review 1 missed

Nothing was found. Looked at again for this: the new rules against the record type of 012 (`source_file` and `source_root` carry step 3 (b) without a change); against B31 and B32 (the same words for a record that keeps its version and for a removal); against the design rules on the one writer, the stored copy and the file dates; and whether a reload that is cut off between two records leaves a state from which the next reload goes wrong (it does not: on the model, a reload that stops after any part of its record changes is completed by the next reload to the same records, up to who and when, in 20 000 random sequences). Findings 4 and 7 are the two points that are older than iteration 2; both are P3.

## How this was checked

- Read the files named at the top in full where iteration 2 changed them, and sections 5.6, 6, 7, 8 (`Ex22`, `Ex23`, `Ex27`), 11 and 12 of `spec.md` and the whole of `test-cases.md` as they stand.
- In `target/design-016/`, each command with a time limit and offline: `cargo test --offline -p probe --test iteration2` (7 pass), `--test statements` (19), `--test extra` (11), `--test review1` (4), `--test examples print_examples` (passes; its texts of `Ex22` and `Ex27` compared with `spec.md` by `diff`: equal).
- An independent model of B38 to B41 in Python, written from the text of the specification and not from the designer’s model: `model.py` (the rules, the checks named in point 1, 20 000 random sequences), `sequences.py` (the sequences of the table in point 1, among them the two of finding 1) and `partial.py` (a reload that is cut off, point 6).
- The board was read with `git show board:tasks/board.md`; no branch was switched.

## Scratch files

Nothing was deleted with `rm`. The build output of the prototype, which this review created again by running it, was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`; its sources are as the designer left them. These stay in place and are listed in `notes.md`:

- `/private/tmp/claude-502/s/192299795534/scratchpad/dr2-016/` in the system temp directory: `model.py`, `sequences.py`, `partial.py`, a `__pycache__` folder, and the four texts `ex22-proto.json`, `ex22-spec.json`, `ex27-proto.json` and `ex27-spec.json`.
- In `/private/tmp/claude-502/s/192299795534/scratchpad/`: `dr2-016-spec.diff`, `dr2-016-tc.diff`, `dr2-016-oq.diff`, `dr2-016-board.md`, `dr2-016-iter2.log` and `dr2-016-examples.log`.

## Backlog

The P3 findings that remain open. All thirteen findings of review 1 are closed or resolved.

| # | Finding | For whom | What would resolve it |
| --- | --- | --- | --- |
| 1 | A fault of layer 1 removes a workflow whenever its record names a path that is gone; only the form in one change has a case and a place in A48 | 016 backlog; 150 and 222; the person, if the gate should hold there | A case of kind B from the end of case 187, and a sentence in B39 and A48. A wider rule would be a contracts task |
| 2 | Nothing binds 150 and 222 to the cases 174 to 204, and two things in them cannot be set from outside a daemon process | Main session (board notes for 150 and 222); the designers and design reviewers of 150 and 222 | The cases are listed in the `test-cases.md` of each task as acceptance tests and its design review checks it; the task chooses the level; 150 judges a split |
| 3 | The note for 222 can be read as ruling out the check of file dates for the periodic check | Note for 222 | Say that the periodic check may pass over a file whose path and date it has seen, and that looking again at a rejected file is 222’s to decide |
| 4 | A run under way loses or changes its source root when the record changes or is removed; the run folder does not hold it | A question passed on and a note for 200; possibly a contracts task for the run context | Decide from which root a step of a run under way resolves `./` |
| 5 | The comments of `ReloadedFile` and `ReloadOutcome::Rejected` do not cover a file rejected for a second file of its name, nor a rejected file of a workflow that does not exist | 016 backlog | A clause in each comment |
| 6 | “With the secrets of the space that the step names” reads two ways and leaves out the inherited secrets | The note for the person | The wording of finding 6 |
| 7 | The version of a workflow that comes back after a removal is open, while B31 reads as complete and 150 could freeze a number | Note for 150; 111, 221 and 222 decide | A clause in B31 and a sentence in the note for 150 |

The entry that 016 took over from the backlog of 013 (design review 2 of 013, finding 20, four wordings of “Contracts” in `CLAUDE.md`) is unchanged: this task does not edit `CLAUDE.md`.
