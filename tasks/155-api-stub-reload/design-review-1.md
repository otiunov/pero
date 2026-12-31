Verdict: approved

# 155-api-stub-reload: design review 1

Reviewed at `32e25e1`: `spec.md`, `test-cases.md`, `notes.md`, and the section `155-api-stub-reload` of `docs/open-questions.md`. Read against 016 (B21, B25 to B28, B31, B32, B38 to B41, M4; kind B cases 174 to 204), 023 (its specification, its kind B cases 205 to 221, its design review 1), the contract types in `crates/pero-contracts/src/api/`, the stub of main (`crates/pero-api/src/stub/`, the specifications of 154, 156, 151, 158 and the split of 150), `pero-access` (140), the note of 131 on a changed management mode, and the frozen tests under `tests/acceptance/`.

No P0, P1 or P2 finding is open. Five P3 findings go to the backlog. The proposed contracts task is needed: yes, add it (below).

## Findings

**1. P3. No frozen case tells the root of the file from the root of the record.** `test-cases.md`, every row that accepts `N3` (2, 9, 13, 19, 34, 37, 43) and the cases 63 to 65, 67, 74 and 83; `spec.md`, RL10 and section 7 (the row of B39, step 3); 016, B39 (“run with the root of the file as the source root”). `N3` is the one text that has a finding when no root is passed, and every case that accepts it starts from a record that already has a root. So the frozen cases catch a stub that passes no root, and not one that passes the root of the record. One case would close it as far as a stub can: `N3` accepted where no record exists (row 57 with `N3`), or the first accepted seed of case 82 with `N3` as the text of the record and of the file.

**2. P3. Three liberties of the seed are frozen that no daemon has.** `spec.md`, SC3 (“a later task keeps accepting these”) with the cases 78 and 82; 016, B38 (“which files of that folder these are is decided by 131 and 222”); `CLAUDE.md`, design rules (“a source is a repository clone whose workflows live in its pero/ folder”). A root at any depth below the folder, a workflow file with any name (`README`, `.hidden`) and the folders of two spaces at one path are accepted and held by acceptance cases, while section 12 of the specification itself says that a daemon has a root only at the folder or directly in it (134). They bind the stub alone and break nothing, but a later task that narrows the seed to what 134 and 222 decide must change frozen cases. Tagging these three *shown* and holding them by unit cases would leave that free.

**3. P3. The messages of case 67 do not hold the folder.** `test-cases.md`, case 67 (`M3`); `spec.md`, D4; 023, the setting of its kind B cases (“`FS` … a message that holds `S`”); `CLAUDE.md`, “Errors” (a message names the offending value). D4 leaves the wording to the test, so nothing is wrong in the stub; but a frozen example that the tests of 152 and 153 will copy states findings that a daemon may never give. Put the path of the folder into the three messages; they can still stand out of the order of their texts.

**4. P3. The text of `NoFinding` names the wrong mark for a folder.** `spec.md`, 5.3 and SC2 (5); `CLAUDE.md`, “Errors”. “the seed marks {path} as unreadable … and gives no finding for it” is also the text for a folder that `cannot_be_read` marks without a message, which is no unreadable path in the words of 016, B38. The text is *shown*; a wording that fits both marks (“… gives no finding for {path}”) can be taken at development.

**5. P3. The estimate of the acceptance tests is low.** `spec.md`, section 11; `CLAUDE.md`, “a task fits one pull request that a reviewer can read in one session”. 1 900 lines with 500 of helpers are estimated; the four stub targets on main have 2 734, 2 785, 5 007 and 4 944 lines, and their helper files 488 to 1 058. Expect about 2 800 or more. That is still within what 156, 151 and 158 were reviewed as, so no split is asked; the number on the board should not be taken as a limit.

## What was checked, and how

A scratch crate of this review, `target/dr1-155/check/` (not committed), depends by path on `pero-contracts`, `pero-workflow`, `pero-access` and `pero-api` of this worktree. It holds a model of B38 to B41 written for this review from the rules and from `spec.md`, without the prototype of the design: layer 1 is `pero_workflow::check_bytes`, the rest of layer 2 is `workflow_check` of the stub of main asked in the process, and the spaces of a command are what `pero_access::admit` gives for a `DaemonReloadRequest`. Every seed of a row or a case was also given to `Stub::new` of main, so each passes the eight steps that exist. The program reads the three `test-cases.md` files at run time. Result of the last run: 174 answers compared, 1 197 checks, 0 problems.

- **The 48 owed cases, word for word.** For each of the 46 kind B cases with a start and files of their own, the program read the cell “Start and files” and the cell “Expected entries” from 016 and 023 and compared them with the rows that owe the case: the entries in their order with every member and the word of their findings (69 entries), the files and the unreadable paths (69 pairs), the start, and which file “fails layer 2 under” a root against the column “Lacks”. No difference. Case 202 is case 58 and case 221 is case 59; their lists of the rows without a `rejected` entry are those of 016 and 023, with row 32 added for the last reload of case 204, which B41 covers.
- **Every expected answer built from the contract types.** For each of the 57 rows the expected `Vec<ReloadedFile>` was built with the findings that the row names (`L1` from `check_bytes`, `F` from `workflow_check`, `FU` and `FS` from the seeded messages, `also` by its form), given to `DaemonReloadResponse::new`, which left its order as the row writes it, and compared with the answer of the model; then the state of the column “State afterwards”, the second reload by `carol` at `T2` (exactly the `rejected` entries, no change), and the one-to-one agreement where the first answer has no `rejected` entry. The three lists of the cases 58 to 60 (31, 18 and 8 rows) hold. The same for the cases 66 to 70, 74 and 82. The JSON of the cases 83, 84, 85 and 87 is byte for byte what the contract types write and reads back as the expected value; the texts of case 86 are those of the stub of main.
- **That the comparison notices a fault.** Three faults were put into the model, one run each: “below” as a bare prefix of the text (6 problems, in the rows 42 and 53 and in no other: the sole catcher 214 and the row this task adds), a rejected path that keeps nothing (33 problems), and no removal (52 problems).
- **Values.** The sizes and hashes of `N2`, `N3`, `N4`, `NP`, `R1`, `R2`, `E1` and `X` are as written; each passes or fails layer 1 as said and names what is said; `X` has one finding; `W(1)` to `W(25)` pass, with 72 and 73 bytes at the ends.
- **Callers (cases 61 to 65), which the design did not run.** Run through `pero_access::admit` with the users and the access map of `ACCESS`: every refusal has the code and the text of the case, in the order user, space, level; `dave` and `erin` without a space get no files; `bob` reloads `team` only; `carol` gets `archive` before `team`. The six bodies of case 65 are each `bad_request` from `decode_request`, also `{"space":7}` and `{"spaces":"team"}`, which the notes say were not tried, and the stub of main already answers each with exactly those bytes and 400 for `bob` and for the user id 1999, because the server reads the request before it calls a backend. `{}`, no body and `{"space":null}` read as one value.
- **The check of a seed (cases 75 to 81, 82, 90).** Run against the seven checks of SC2 as this review wrote them from the specification: every variant, every member and every “first of two faults” is as the cases say, and every folder that a case calls accepted passes.
- **`SeedError`.** `size_of` of the type on main is 112; a copy of its ten variants is 112, and with the seven new variants it is 112.

## The nine points

1. **Expected answers.** None contradicts B38 to B41, a fault rule of 023 or M4, and the contract types produce each. The rows 52 to 57 and the cases 66 to 70 follow from the rules: 52 is the last sentence of the last point of B39; 53 holds both prefix orders in one answer; 54 is step 3 (a) for a file that would fail layer 2 today; 55 and 56 are step 3 (b) for a record with the same file and another root, which B39 words as “another `source_root`”.
2. **The departure from the split of 150 (D1) is sound.** Every owed case can be seeded: “fails layer 2 under a root” is arranged by a variable or a secret that the space lacks, and the findings come from `workflow_check` of the same stub, so a reload and a check cannot disagree, which a scripted layer would allow against B39. No owed case needs a finding that `check_bytes` or the check of 156 cannot produce from seeded bytes. The cost for 152, 153 and the dashboard: a test that wants an answer without `rejected` must state the folder and give its records an absolute `source_file`; a finding with a free text exists only for an unreadable path and for a space that cannot be read; findings of the two layers are taken from the answer, not written. That is a fair price, and section 12 tells those tasks how.
3. **Frozen tests.** No frozen line must change, and none behaves differently. Searched under `tests/acceptance/` and `crates/`: the stub is named only by the four stub targets, `dashboard_ui/forward.rs` and the unit tests of `pero-api`; no acceptance test calls `daemon_reload` on a stub, walks `COMMANDS` against one or expects its `unavailable` (the 503 of `dashboard_ui` is a missing daemon); every match on `SeedError` has another arm; no seed calls `folder`, so SC1, SC4 and FO7 leave every frozen seed as it is. The unit tests of `crates/pero-api/src/tests/stub.rs` change by UT1, UT2 and UT4, which is the developer's file.
4. **Access.** `member` is the level of the contract (`DaemonReloadRequest::LEVEL`, the table of 016) and of 140. The cases 61 to 65 hold against `admit` (above).
5. **A4 and the contracts task.** The gap is real: 131 (its note for 221 and 222) lets the first reload after a change from `api` to `folder` remove a workflow whose record has no `source_file`; `ReloadedFile::file` is required, and B40 takes the `file` of a `removed` entry from the record and says that every `file` is an absolute path. Refusing the seed (D8, SC2 check 7) is the decision that invents nothing, and SC4 with RL4 keeps the seeds of 154 to 158 working. See “The proposed contracts task”.
6. **The source-search unit test.** The change is honest: 3 is the pause of 154, the apply of 156 and the one read of the reload (RL12; case 91 counts the calls of `now` at run time). UT2 names the two places that change and “no other”, and says what must still hold (`check_bytes(` once, `parse(` twice, one `await` per served command, the forbidden words); the cases 93, 99 and 100 hold it. The developer is not free to weaken the test.
7. **The test cases as a document.** Each A case can be written from the specification, the contract and the harness of the earlier stub targets: seeds, callers, times and expected values are exact, and the conventions say how each finding is compared. No case sleeps or measures time; time is a `ManualClock`. One pull request (finding 5).
8. **Rules.** Only `pero-api` and the new acceptance target; no contract changes; nothing of the second or third wave; every choice that the contract does not make is in `docs/open-questions.md`; `SeedError` stays at 112 bytes; the new errors are typed variants with the failing values; no print.
9. **Assumptions.** Below.

## The assumptions

- A1 stands. The concept puts workflows in the `pero/` folder of a source, and B38 leaves the files to 131 and 222. That a root may lie at any depth is finding 2.
- A2 stands. A restriction of the seed; point 2 of the contracts task.
- A3 stands. B38 says that no workflow file lies below an unreadable path; 023 left the choice to this task, and a seed is checked whole (154, S6).
- A4 stands. **For the person.**
- A5 stands. It agrees with B40 and B41 and changes no frozen seed. For the person only as information: every folder-managed space of an old seed now answers one `rejected` entry to a reload.
- A6 stands, as *shown*. 222 and point 3 of the contracts task decide it for the daemon.
- A7 stands (150, section 11).
- A8 stands. The real order of reading is 222's.
- A9 stands, as *shown* (111, D8 and D9; the notes of 156 and 151).

## The proposed contracts task

**Yes: add `030-contracts-reload-open-points` to the board.** The id is free, and it is of the right kind: the numbers below 100 hold the contracts, platform and harness tasks (010 to 029 are taken), and this task changes only the text of 016, section 7, its kind B cases and a test of `pero-contracts`.

- Dependencies: none (016 and 023 are merged). **222 depends on it**, because point 1 is a rule that the daemon needs and the stub refuses to model. 155 does not wait, and neither do 152 and 153.
- Its five points are right. Point 1 is the reason for the task. Points 2 and 3 are choices that the stub took as *shown* or as seed rules and that 222 would otherwise take alone. Point 4 gives 222 the two kind B cases that this task has only as rows 52 and 51 with case 60. Point 5 belongs to the contracts crate: here the prefix order is held only through the stub.
- One caution, for the person: `docs/open-questions.md` allows point 1 to end in an optional `file`, while `spec.md`, section 12 says “no type changes”. If the type changes, the frozen tests of this task, and of 152 and 153 if they exist by then, change through specification review. It is cheapest when 030 is designed before 152; nothing has to wait for that.

## For the person

- A4 with its two choices in `docs/open-questions.md`, and the contracts task above with its caution.
- Nothing blocks the task.

## What was not run

- Nothing of the workspace was built beyond the four crates that the scratch crate uses; `scripts/check.sh` was not run, no frozen target was run, and nothing ran on Linux. The task has no product code yet.
- The reload of the stub does not exist, so every answer above is that of this review's model, not of a stub. The access map of the model was built from the levels of the seeds; the map that the stub builds from a seed was not asked for a reload.
- The prose of the column “Expected state afterwards” of 016 and 023 was compared with the rows by reading; the program checked the state of every row against the model, not against that prose.
- The cases 71 to 73 (values, snapshots, the fourteen other commands) and the unit cases 88, 89 and 91 to 94 need the product code and were judged by reading.

## Leftovers

Under `target/` of the worktree, ignored by git; the build output of the scratch crate was removed with `cargo clean` there.

- `target/dr1-155/check/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/model.rs`, `src/rest.rs`)
- `target/dr1-155/board.md`, a copy of the board that was read
- `target/dr1-155/build.log`, `run1.log`, `run2.log`, `run-prefix.log`, `run-nokeep.log`, `run-noremove.log`
