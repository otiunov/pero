Verdict: approved

# 030-contracts-reload-open-points: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 030-contracts-reload-open-points` of `docs/open-questions.md`, at `ecc560b`, against `docs/concept.md`, `CLAUDE.md`, the specifications of 016, 023, 155, 131, 134 and 111, and main `40cd2fb`.

Open: 0 P0, 0 P1, 0 P2, 6 P3.

The design is approved. The form of point 1 is the one that `CLAUDE.md` prescribes, every measured claim of the design held when I repeated it on main `40cd2fb`, and the list of frozen lines is complete there. Three things are for the person, and none of them blocks: the rule of A3, the consequence A4, and A5. They are under “For the person”.

## Findings

### F1 (P3). Nothing tells an operator the rule of A4

`spec.md`, section 14 and section 15 (A4); `docs/concept.md`, “Who owns the workflow files” and “Deleting a workflow”; 131, D22 and A16; 134, D13.

A4 says what a change of the management mode from `api` to `folder` does: the first periodic check after the restart removes every workflow of the space that no file names. The rule for the operator, “files first, then the restart that changes the mode”, stands only in `docs/open-questions.md` and in section 15. Section 14 has no note for 302-readme or 232-ops-install, and its note for the main session names the rows 222, 152, 153 and 165 only. Resolved by a board note on row 302 (and on 232 if its design writes text for an operator about spaces); the wording is under “Board”.

### F2 (P3). Two clauses of N3 and N4 have no kind B case

`spec.md`, N3 and N4; `test-cases.md`, the cases 224 to 236 and the coverage rows of N3 and N4.

Measured with my own model of the rules: two wrong rules pass every case of 016, 023 and 030.

- “A file that 3 (c) rejected for the lack of a next version number keeps a workflow whose record has no file.” N4 forbids it, and its coverage row names 230, 231 and 236, of which none has such a file. The missing case: S8 and `report` at 4294967295 with `R1`, read from `P/pero/report.yaml`; that file = `R2`. Expected: `removed(–, nightly, 2)`, `rejected(P/pero/report.yaml, report, 4294967295; V)`; `report` unchanged.
- “Two files that name the workflow whose record has no file do not keep it.” N3 keeps it, because files name it; case 231 has two files that name another workflow. The missing case: S8; `P/pero/a.yaml` = `N2`, `Q/pero/b.yaml` = `N3`. Expected: `rejected(Q/pero/b.yaml, nightly, 2; also(P/pero/a.yaml))`, `rejected(P/pero/a.yaml, nightly, 2; also(Q/pero/b.yaml))`; the record unchanged, still without a file.

Resolved when 165 and 222 take the two cases with the others; a board note is enough.

### F3 (P3). Two neighbours of the order pass every test

`spec.md`, O1 and O2, M4 as AM5 words it; `test-cases.md`, the cases 9 to 11 and 20.

Of twenty faults that I put into `DaemonReloadResponse::new`, two were caught by no test, old or new. (a) An entry without a file compared as the empty text: O2 says that it stands before every entry of its space that has a file, `Some("")` is such an entry (I2, `T4`), and no list holds one beside an entry without a file. (b) The spaces compared without their `-`: no list has a pair such as `team-eu` and `teamb`. Both are far from the code, whose sort line does not change. Resolved by one entry more in the unit list of case 20 for each, in a later task or in this one’s development.

### F4 (P3). The module documentation says “exactly when” and then gives another condition

`spec.md`, section 4.2 and T2; AM13; N4.

The new lines of `mod.rs` keep “A workflow is removed exactly when no file of the space names it and the file of its record is neither a rejected path nor below one”, and the next sentence gives a record without a file a condition that the first one does not hold: read alone, the first sentence removes it whenever no file names it. That next sentence also leaves out that only a rejected path of the same space counts (N4, case 236). AM13, AM23 and AM30 say both correctly. T2 fixes the lines, so the wording reaches the source. Resolved by “A workflow whose record names a file is removed exactly when …” and “… the reload rejected in that space neither …”, here or in the next contracts task that touches the module.

### F5 (P3). The anchor of AM25 is not the text of the file

`spec.md`, AM25 and T1; `tasks/155-api-stub-reload/spec.md`, line 5.

AM25 names the paragraph “that begins ‘016’ is `tasks/016-…`” with single quotation marks; line 5 of the file begins with double ones, `“016” is`. The line number that AM25 gives is right, and every other anchor and every “Old” text of AM1 to AM30 was found exactly once. Resolved by the developer going by the line number.

### F6 (P3). A change of A3 costs more than section 15 says

`spec.md`, section 15, “What a person should see”, point 1; section 3; N3, N4, N7.

The point says that the rule of A3 changes with “one sentence of step 4 and the cases 228, 229, 234 and 236”. The rule also stands in AM14, AM23 and AM30, in the lines of `mod.rs` (4.2), in N3, N4 and N7, in the third thing that section 3 lets a client rely on, in note 2 for 222 and in the cases 31 and 33. Before 030 is developed that is still a small edit of this design. After its merge it is a contracts task, because the module documentation is source. So the person’s answer is worth most before the development of 030, and it must be there before 165 and 222 freeze tests.

## The ten points

### 1. The form of point 1

Sound, no finding. `file: Option<String>` with `#[serde(default, skip_serializing_if = "Option::is_none")]` is word for word what `CLAUDE.md`, “Contracts”, asks of a field that may be absent: an `Option`, left out when empty, `null` read as absent. `deny_unknown_fields` stays, the path stays a `String` (“Paths”), and the schema is generated. Measured on the prototype: the schema has `required` = `space`, `outcome`, `findings` and `file` of the type `["string","null"]`; an entry with a file is written byte for byte as before (the frozen cases 138 and 173 still find the texts of `Ex23` and `Ex27`); absent and `null` read as `None`; `""` stays a value of its own.

It is the smallest truthful form. The five other forms of D1 are each larger or untrue, and the folder of the space as `file` would collide with the entry of a space that cannot be read.

Nothing else in the answer has to change. A reader knows “removed, and there was no file” by the outcome `removed` with no `file`; `workflow` and `version` are present in every `removed` entry (B40) and say what went. What a reader cannot know from the type is a faulty backend that left `file` out of an `accepted` or `rejected` entry: reading accepts it (D2; 016, J4). That is how 016 already treats `workflow` and `version`, so it is no new weakness. It gives 152 one duty beyond note 1 of section 14: print something sensible for any entry without `file`, never an empty path. MCP (153) passes the JSON on. The dashboard does not call the command. The daemon’s reload (222) writes the entry and does not read it.

### 2. The rule of step 4 (A3) and the operator’s consequence (A4)

**A3.** The concept does not decide it: it never speaks of a record without a file. Of the three readings:

- (i), as designed: remove when no file names the workflow and step 1 rejected nothing in the space. It follows “a file that fails the check on reload therefore changes nothing: the accepted copy stays and keeps running until a valid file arrives” for a workflow whose file cannot be told from a broken one. It removes least.
- (ii), remove whenever no file names it: it follows “the space folder is the source of truth” to the letter and 131 as merged, and 016 already removes the workflow of a file “moved and broken in one change”. It removes the workflow of a file with a typing error within half a minute of the restart.
- (iii), keep only while an unreadable path exists: the weakest. 016 and 023 give an unreadable path and a file that fails layer 1 the same entry, and (iii) treats them differently without a reason from the concept.

None contradicts the concept. (i) stands as the assumption, and I agree with it: a removal deletes the accepted copy (111, RM2, step 5), and a wrong “keep” costs one more reload while a wrong “remove” costs the file. The cost of (i) is real and D7 names it: one broken file anywhere in the space holds every such removal, and mending that file, which may be an unrelated act days later, sets them off.

**A4.** It is consistent with the concept (“Deleting a workflow. In a folder-managed space the file is removed in the repository or the folder”), with 131, D22 and A16 (a change of the mode converts nothing) and with the person’s choice (a). It is a consequence, not a new decision of this task.

The guard “the folder can be read and holds no file that fails layer 1” does **not** protect a half-finished migration, and the design does not claim that it does. What protects, and what does not:

- A space folder that does not exist: nothing is removed (134, D13). An API-managed space needs no folder under the spaces root, so the operator who only changes the mode is safe as long as nobody made one.
- An unreadable folder or path, or a file that fails layer 1: nothing without a file is removed (rule (i)).
- A folder that exists and is empty or half filled, such as an empty mount point, a clone in progress, a clone on another branch, or files copied after the restart: every applied workflow that no file names is removed by the first periodic check, about half a minute after the restart, without a command by anybody. This is the state “known and empty” that 134 (question 1) and 023 (note 8) already left to 222 and to the person; the change of the mode makes it likelier.

What is lost then is the accepted copy, which for an applied workflow is the daemon’s only copy of the file. The YAML of every version that ran is still in its run folder; a version that never ran exists only where it was applied from. The runs, the count of versions, the paused state and the audit record stay. Nobody reads the answer of a periodic check, so what an operator learns of the removal is what 222 logs and notifies (note 3 for 222).

It is not stated where an operator reads: F1.

### 3. The frozen lines

**The list of section 10.1 is complete on main `40cd2fb`.** `git diff --stat 12fe303 main` over the seven files, the two source files, the stub and the task folders of 016, 023, 155, 131, 134, 111 and 221 prints nothing: 024 and 117 changed none of them, and every line number of the design holds. I checked each of the 26 lines by number and text.

On a copy of main `40cd2fb`: with the type change alone the compiler stops at exactly the seven lines of `crates/` that section 12 names; with those, at 22 places in two acceptance targets, all among the lines of section 10.1; with the 23 lines that the compiler forces the workspace builds and exactly two tests fail, the cases 139 and 158; with the three lines of expected values all pass. The whole workspace then ran 3 949 tests in 65 programs with none failed. `git diff --numstat` gives 35 lines added and 26 removed in the seven files. No other target of the acceptance crate names the member.

Each change is the smallest that keeps what still holds. `Some(…)` around a value and `as_deref()` with `Some(…)` around the expected text keep the assertion as strict as it was. `unwrap_or("")` at three places (`daemon.rs` 219, `long_lists.rs` 127 and 184) weakens nothing, because no expected text there is empty. Line 267 of `expect.rs` now also asserts that the file is present. The two expected values that change are true of the new type: `file` leaves the required members, 52 becomes 51. What case 139 no longer holds for `file`, the new cases 2 and 4 hold as its opposite.

The new target needs no `Cargo.toml` change: Cargo found my probe target by its folder.

### 4. The thirty amendments

My own script applied AM1 to AM30 to the six documents as main `40cd2fb` has them. Every “Old” text and every anchor is there exactly once, but for the quotation marks of F5. All thirty apply, and the marks “of 030” come out as case 43 counts them: 15, 3, 2, 1, 5 and 1. The new texts agree with each other and with the rules around them, with the one loose place of F4, which is in the source and not in an amendment.

No amendment changes a rule that a frozen test of a merged task holds outside the list of point 3. AM6 is the cases 139 and 158. AM11 and AM12 say what the stub already does (RL8 (b), RL13), and the 83 tests of `api_stub_reload` pass unchanged. AM13 to AM17 speak of a record without a file, which the stub refuses in every seed with a stated folder (`stub/folder.rs`, check 7), so no test reaches them. AM30 changes a note of 131 for 221 and 222; `pero-config` has no test of a reload.

### 5. The points 2 to 5

- **Point 2**, four clauses in B38: right. They are what 134 builds and what the stub checks in its seeds; the contract now says it. No case changes (case 32).
- **Point 3**, no next version number: right. A reload deals with many files and the periodic check has no caller, so a rejected file with one finding of the layer `environment` fits B41 where an error of the command would not. The stub answers so already, and its unit case 87 agrees with the cases 237 and 240 to the member. In my model four wrong rules here fail the cases 238, 239 and 240.
- **Point 4**, the two cases: right, and right to number them on in 030 and leave 023’s rows alone. They agree with rows 52 and 51 and case 60 of 155.
- **Point 5**, the order of a text and a longer text that starts with it: the hole is real and the new cases close it. Four faults of exactly that kind (a longer space first, a longer file first, spaces and files compared with a `/` after them) pass all 64 tests of `contracts_api_workflows_daemon` on main and fail the new cases 9, 10 and 20. Of my twenty faults in `new`, eighteen fail a test; the two that do not are F3.

### 6. The kind B cases 222 to 241

Exact enough for 222 and 165: each names its start, its files, its entries in order and its state. I wrote a model of B38 to B41 from the rule texts of section 7.1, apart from the designer’s, and transcribed the expected values from the tables.

- The 20 cases of 030 (22 reloads), each in both orders and with the second reload of case 241: no difference. The reloads without a `rejected` entry are exactly those that case 241 lists.
- 39 cases of 016 and 023 (41 reloads) under the amended rules: no difference. So no case of 030 contradicts one of 016 or 023, and the amendments change none of theirs. The rows and cases of 155 that 222, 223, 237 and 240 name agree with them.
- 22 wrong rules: 20 fail a case of 030. Alternative (ii) fails 228, 229, 234 and 236, and (iii) fails 228, 234 and 236, as `test-cases.md` says. The two that fail nothing are F2.
- 40 000 random spaces: the order in which files, paths and spaces are met changes nothing; a second reload is exactly the `rejected` entries of the first; a space without a `rejected` entry agrees one to one with its folder and has no record without a file; N5, N6 and N7 hold.
- The designer’s model gives the same entries, records and counts on all 40 000. So it is a sound formalization of the rules. What it could not show by itself is that the tables are right, since one author wrote both; the second model shows that.

### 7. The task 165 and the stub in between

The refusal stays in 030, rightly. Lifting it changes `SeedError::NoSourceFile`, which the frozen case 81 of 155 expects, adds a branch to step 4 and needs rows; that is behaviour of `pero-api`, not a line that the compiler asks for. The five `Some(…)` keep the stub’s answers byte for byte (83 tests pass unchanged), and the stub is narrower than the contract and never wrong: check 7 refuses every record without an absolute `source_file` in a space with a stated folder, so step 4 never meets one.

It is true that no test can show an entry without `file` against the stub until 165. It is not true of every test of a client: `tests/acceptance/tests/api_server/support.rs` and `dashboard_ui/support.rs` already serve a `Dispatch` of their own, and a test of 152 can serve an answer built with `DaemonReloadResponse::new` the same way.

**The row is sound; add it as section 13 words it.** `165-api-stub-reload-no-file`, crate `pero-api`, depends on 030 merged and on nothing else. **152 and 153 do not depend on 165**, and neither does 222.

### 8. Compatibility

Holds. No crate calls `daemon_reload` as a client: the hits of the search of case 34 are the stub, the tables over the commands, `not_served!` in `crates/pero/src/backend.rs` and tests. The binary of main answers the command with `unavailable`. So no pair of an old client and a new daemon can exist today, and an old client would refuse an entry without `file` and misread nothing (my probe held that with a model of the older type). `/v1/` stays by 013, D2. An API answer has no format version, and no state file is touched.

### 9. Size

One pull request for one session. The source change is 39 lines added and 25 removed in four files, the frozen lines are 35 for 26, the amendments touch about seventy lines of six documents, and there is one new target of eighteen cases. The amendments are long to read and quick to check, because each gives its old and its new text.

### 10. The assumptions

None contradicts the concept.

- Sound, nothing to decide: A1 (the form), A2 (the type checks no rule), A6 (no mixed pair), A7 (no file first), A8 (the four clauses), A9 (the forced lines), A10 (165), A11 (the three notes of 221 stay with 022 or 025; the board must keep them listed).
- For the person: A3, A4 and A5.

## Board

- **New row** `165-api-stub-reload-no-file`: crate `pero-api`; depends on 030; scope as section 13 of `spec.md`. It takes the kind B cases 224 to 236, what of case 241 concerns them, and the two cases of F2. It changes the frozen case 81 of 155 through its own specification review. It freezes the rule of A3. Nothing waits for it. It and 163 both change `crates/pero-api/src/stub/`, so they are better not run at the same time.
- **Row 152**: no dependency on 165. Its design says what `pero reload` prints for an entry without `file`, of any outcome, and holds it with an acceptance case that serves a `Dispatch` of its own, or with the stub if 165 is merged by then.
- **Row 153**: no dependency on 165.
- **Row 222**: owes the kind B cases 222 to 241 of 030 and the two of F2 beside those of 016 and 023. It freezes the rule of A3. Its design settles what the periodic check logs and notifies when it removes a workflow whose record has no file, because nobody reads that answer.
- **Row 302** (and 232 if its design writes text about spaces for an operator): “Changing a space from `api` to `folder`: put the workflow files into the folder first, then change the mode and restart. After the restart the daemon removes, within half a minute, every workflow of the space that no file in the folder names. A folder that does not exist removes nothing; one that exists and is empty removes everything. Runs, version counts and paused states stay; the accepted copy does not.”
- The three notes of 221, section 12, stay on the list for 022 or 025.

## For the person

1. **A3, to decide.** Rule (i) stands until you say otherwise: a workflow that was applied and that no file names is removed only by a reload that rejected nothing in step 1 in its space. The alternatives are (ii), remove always, and (iii), keep only for an unreadable path. I recommend (i). The answer is cheapest before 030 is developed, and it is needed before 165 and 222 freeze tests (F6).
2. **A4, to accept or to ask for a guard.** After `api` to `folder` and a restart, a folder that exists and is empty or half filled loses every applied workflow that no file names, within half a minute, with nobody calling anything. A missing folder and a broken file are safe; an empty folder is not. This is question 1 of 134 again, now with a second way to get there. If you want a guard, it belongs to 222: treating a folder without any source as “nothing is known” needs no contracts task (023, note 8); leaving this removal to the reload command and not to the periodic check would be a sentence of B39. Without your word the rule stands as designed, with the operator’s rule of row 302.
3. **A5, to know.** A reload rejects a file whose workflow has no next version number, and an apply answers `internal` (221, D12). Knowingly different, and out of reach in practice.

## What I ran, and what not

All of it in a scratch copy of main `40cd2fb` under `target/dr1-030/` in the task worktree, on macOS; nothing in the main checkout.

- The guard `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before any change and again before the workspace run: passed. The crate `pero` of the copy was not changed. `~/.pero` did not exist at the start and does not exist at the end.
- `cargo check --workspace --all-targets` in three stages: the type alone, with the seven lines of `crates/`, with the 23 forced frozen lines.
- The two frozen targets and my probe of the cases 1 to 18 and 20, written from the tables: 83, 64 and 20 passed.
- `cargo test --workspace --locked --no-fail-fast`: 3 949 passed, none failed, none ignored.
- `cargo fmt --all --check`: only my probe differed. `cargo clippy --workspace --all-targets --locked -- -D warnings`: no warning.
- Twenty faults in `DaemonReloadResponse::new` behind a switch, each over the probe and the two frozen targets.
- `apply_am.py` over AM1 to AM30; `model_dr1.py` over the kind B cases, 22 wrong rules and 40 000 random spaces, with the designer’s `model.py` imported for the comparison.
- `cargo clean` in the copy at the end: 6.3 GiB removed.

Not run: anything on Linux; `scripts/check.sh` itself (its parts above, on main plus the prototype, not on the branch); `bun run check`; the kind B cases against a backend, since none serves them.

## Leftovers

Nothing in the tracked tree, nothing in the main checkout. I ran no `rm`, so these stay, all under the git-ignored `target/` of the task worktree:

- `target/dr1-030/`, 72 MB after `cargo clean`: `main-40cd2fb.tar`, the copies `orig/` and `ws/` (sources only), `applied/`, `apply_am.py`, `model_dr1.py`, `probe_dr1_main.rs.txt`, `daemon-prototype.rs.txt`, `daemon-with-faults.rs.txt` and the logs `01-…` to `15-…`.
- `target/design1-030/__pycache__/model.cpython-312.pyc`: written by Python when my model imported the designer’s `model.py`. It is the one thing I added to the designer’s scratch folder, which is otherwise as I found it (25 MB).
- The output files of background commands in the session’s temporary folder under `/private/tmp/claude-502/`.
