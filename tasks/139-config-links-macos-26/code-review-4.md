Verdict: approved

# Code review 4 of 139-config-links-macos-26

Reviewed: development 4, the diff of `2849490` against the head `763e204` (`ac7d76c` the tests, `763e204` the notes), and the branch as a whole against main `76c2cb5`.

In short:

- Finding 1 of review 3 is closed. Each of its ten surviving rules now fails a test of the branch, at the question the rule starts at.
- The space of the changed arm is closed. Every cell is in the table of the notes, and the test named for each cell holds it at every question from the second to the sixteenth. I checked that by reading and by seeding.
- No line of product code changed since development 1, and no test that the branch had was changed.
- No P0, P1 or P2 is open. Two P3 are new, for the backlog.
- The fix has still never run against the fault. That is the known limit of section 14 of the specification, and the run on the runner decides it (V2 to V5).

## The findings of the earlier reviews

| Finding | State |
| --- | --- |
| Review 1, 1 (P2), no test at a later question about an entry | Closed in review 2 |
| Review 1, 2 (P3), case 26 (b) is not the layout of its row | Open, for the backlog; the row is the designer’s |
| Review 1, 3 (P3), the number of result lines | Closed in review 3 |
| Review 1, 4 (P3), two rows of `test-cases.md` | Open, for the designer |
| Review 2, 1 (P2), the three tests hold K1 and K4 at the second question and for the bound 1 only | Closed in review 3 |
| Review 2, 2 (P3), the notes say 94 lines | Closed in review 3 |
| Review 3, 1 (P2), no test stages another answer of the question for the text at a later question | **Closed.** Five tests, each a loop over `n` from 2 to 16. Point 1 below has the runs |

## Findings

### P0, P1, P2

None.

### P3, for the backlog

**1. The eight tests that the reviews asked for have no row in `test-cases.md`.**
`crates/pero-config/src/links.rs:3514`, `:3578`, `:3649` (development 3) and `:3838`, `:3896`, `:3924`, `:3985`, `:4036` (development 4); `tasks/139-config-links-macos-26/test-cases.md`, the rows 20 to 34. Specification T2; `CLAUDE.md`, “Process”: the test cases are the designer’s.
The comments of the tests say “No number of the test cases” and name their statements, and the notes describe each test. The document that lists the unit cases still ends at case 34. It is the designer’s to add the rows, together with finding 4 of review 1.

**2. The three ways in which the questions of 136 X13 themselves can end are not staged for a text that came late.**
`crates/pero-config/src/links.rs:486-501`; the test at `:1408` holds them for a text of the first question, and (d) at `:3985` holds the refusal and the user’s own link for a late text. Specification K4 point 3.
The ways are: the question about the folder fails, the question about the entry fails, and the entry is no link any more, which ends the attempt as out of date. This is no cell of the changed arm. The code that asks these questions stands behind the loop and cannot see the number of the question: `asks` is local to the loop at `:445`. I can name no slip in the product code that would make them differ for a late text, so by the rule of the brief it is a P3. It needs no task of its own; the three lines fit into (d) when that test is next touched.

The findings 2 and 4 of review 1 stay for the backlog.

## The cell table: my statement

**The space is closed.** The loop of `walk_from` (`links.rs:445-477`) reads the number of the question, the answer for the text, the answer about the entry where it asks it, and the room of the kept texts. Behind the loop a text meets the rule of the shared folder (`:486-501`). The table of the notes, “The cells of the changed arm”, has thirteen rows. I compared it with the code and with the nine rows of my table in review 3:

- No cell of the arm is missing from it.
- It splits four of my rows in two, and each split is right.
- Each test it names holds its cell at every `n` from 2 to 16: every loop is `for n in 2..=MAX_TEXT_ASKS`, with `n` in every message.

| Row of review 3 | Rows of the notes | The test named | How I checked that it holds the cell |
| --- | --- | --- | --- |
| A text, there is room | 1: kept, followed, counted once. 2: crossed again in the attempt | Loop 3 with room, for the bounds 2 and 4; (e) for the bound 1 and for the second crossing | Read. Seeded: “a late text is followed but not kept”, from the second question and at the sixteenth only; both fail (e) and loop 3 |
| A text, no room | 3 | Loop 3, for the bounds 1 and 3 | Review 3: four rules, all fail |
| `InvalidInput`, the question about the entry fails | 6 | Loop 1, three kinds of error | Review 3: eight rules, all fail |
| `InvalidInput`, the entry is no link | 7 | Loop 2 | Review 3: three rules, all fail |
| `InvalidInput`, the entry is a link | 8: asked again below 16. 9: out of date at 16 | Every loop on its way to `n`; case 25 | Review 1: the bounds 15 and 17 and no bound fail. Review 3: the bound judged before the entry is asked fails |
| `PermissionDenied`, the entry is a link | 10 | (b) | Read. Seeded: seven rules, all fail (b) |
| `PermissionDenied`, the entry is no link, or its question fails | 11: no link. 12: the question fails | (c), once with the answer of the system and once with an error | Read. Seeded: five new rules for these two rows, all fail (c) |
| An error of another kind | 13 | (a), three kinds of error | Read. Seeded: eight rules, all fail (a) |
| Behind the loop: the rule of 136 X13 | 4: the link of another user. 5: the user’s own link | (d), `l501` and `mine` | Read. Seeded: the rule skipped from the third question and at the sixteenth; and “every late text in a shared folder is refused”. All fail (d) |

Three rows of the notes are cells that my table did not hold apart: 2, 5 and 12. I seeded a rule for each. Row 5 is held by (d) alone: the test of my scratch copy for X13 had no link of the user, and passes under the rule that refuses every late text. The developer’s own link in (d) is what catches it.

This is my final answer to the question whether the space is closed. I open no further class of rules. What lies outside the arm is finding 2 above, a P3.

What “closed” does not say: the unit tests hold what the walk does with each answer. They do not say which answers macOS 26 gives. That is K9, and the premise target and the frozen swap cases answer it on the runner.

## The points of the brief

**1. The ten surviving rules of review 3.** In a scratch copy of the head: the file of review 3 with its rule switches, and the five tests and three helpers of development 4 cut from the head byte for byte. With no rule: 145 passed, the 128 of the branch and 17 of the reviews. Each rule ran under a time limit.

| Seeded rule | From which question | Failed tests of the branch | Where |
| --- | --- | --- | --- |
| An error of another kind is “no link”, and the part is added | the second on | 1 | (a), `question 2, NotFound` |
| The same | the sixteenth only | 1 | (a), `question 16, NotFound` |
| An error of another kind is dropped, and the text is asked again | the second on | 1 | (a), `question 2, NotFound` |
| An error of another kind ends the attempt as out of date | the second on | 1 | (a), `question 2, NotFound` |
| `PermissionDenied` is “no link”, and the part is added | the third on | 2 | (b) and (c), `question 3` |
| The same | the sixteenth only | 2 | (b) and (c), `question 16` |
| `PermissionDenied` ends the attempt as out of date | the third on | 2 | (b) and (c), `question 3` |
| `PermissionDenied` is returned as it is, not as the error of 136 X14 | the third on | 2 | (b) and (c), `question 3` |
| The error of 136 X14 is returned without the question about the entry | the third on | 2 | (b) and (c), `question 3` |
| The rule of 136 X13 is not applied to a text of the third question or later | the third on | 1 | (d), `question 3` |

**No rule survives.** The table of the notes, “The ten rules of review 3”, is right in every row.

Seven of the eight narrower forms that review 3 listed as not run fail too:

- an error of another kind, from the third question, as “no link”, as “asked again” and as out of date: (a), `question 3`;
- an error of another kind as out of date at the sixteenth only: (a), `question 16`;
- `PermissionDenied` as out of date, and returned as it is, at the sixteenth only: (b) and (c), `question 16`;
- the rule of X13 skipped at the sixteenth only: (d), `question 16`.

The eighth, the error of X14 without the question about the entry at the sixteenth only, I did not seed; its form from the third question fails (b) and (c).

Eight rules for the rows that are new in the table of the notes:

| Seeded rule | From which question | Failed tests of the branch | Where |
| --- | --- | --- | --- |
| `PermissionDenied`, the question about the entry fails: the error of that question is returned | the second on | 1 | (c), `question 2, the entry fails: true` |
| The same | the sixteenth only | 1 | (c), `question 16, the entry fails: true` |
| `PermissionDenied`, the question about the entry fails: the error of X14 | the second on | 1 | (c), `question 2, the entry fails: true` |
| `PermissionDenied`, the entry is no link: the error of X14 | the second on | 1 | (c), `question 2, the entry fails: false` |
| The same | the sixteenth only | 1 | (c), `question 16, the entry fails: false` |
| Every late text in a shared folder is refused, the user’s own link too | the second on | 1 | (d), `question 2: the own link was not followed` |
| A late text is followed but not kept | the second on | 6 | (e), `question 2, walk 2`; loop 3, `bound 1, question 2`; and four tests of development 1, the cases 22, 23, 24 and 28 |
| The same | the sixteenth only | 2 | (e), `question 16, walk 2`; loop 3, `bound 1, question 16` |

The sixteen rules of review 3 were not seeded again: the three loops did not change, as review 3 said it would then leave them.

**2. The cell table** is above.

**3. The five tests as code.**

- *The expected values are those of the specification.*
  - (a) The error itself, of the same kind, with the count 0 and without the words of a link; the entry is not asked after it, and nothing names a path through the link or the folder behind it (K1 point 3, D1, K6).
  - (b) The text of 136 X14, `the symbolic link /pub/dark may not be read by the user of the daemon`; the entry asked after every question for its text (K4 point 4).
  - (c) `PermissionDenied` itself, also when the question about the entry fails with `NotFound`; the part is not added (K4 point 4, 136 X14, K6).
  - (d) The text of 136 X13 with the id 501, the folder asked and then the entry; the user’s own link followed to `/src/f` with the count 1 (K4 point 3).
  - (e) Two walks of one attempt end at the same place with the count 1; the second asks nothing for the link; the end check asks once (K1 point 3, K4 points 1 and 2).
- *The three helpers stay within section 5.* `io_at` takes the error out of a result, with a message. `scripted_pub` builds the values of case 29 (b) with one link more for the existing double `Scripted`. `pub_then` builds the expected record. None changes a double, and none changes what a double answers in a test of main.
- *No existing test changed.* Against `2849490` the file has one hunk, `@@ -3769,0 +3770,295 @@`, of added lines only, behind the last test of the module. Against the head of development 1 the file has 571 added lines and no removed line, all in the test module.
- *The departures the developer names.*
  - One test more than the four, (e): right, it holds row 2.
  - Three kinds of error in (a): right.
  - The user’s own link in (d): right, and needed for row 5.
  - The check ran with the notes not yet committed: the commit after it changes `notes.md` only, and my check of `763e204` is green.
  - The place of the section in the notes: no matter.
  - Shell calls that joined a test run and a search of its log with `;`: a matter of the process for the main session. It changes nothing in the branch.

**4. The runs** are below.

**5. For the integration tester and the publish session,** in one list. The integration tester has not seen the earlier reviews.

1. *What the task is.* On macOS 26 the system sometimes answers the question for the text of a link (`read_link`) with `InvalidInput` while the link is replaced by a rename. Main takes that for “no link”. The branch asks the entry itself (`symlink_metadata`) and asks for the text again, at most 16 times in one step; then the attempt is out of date. No system of the loop gives that answer, so the changed arm ran only against doubles.
2. *The swap rule.* A swap test that fails and names an answer is never flaky and is never run again. On this branch it is a finding against the change; report it with its lines.
3. *Case 50,* on the Mac: `scripts/check.sh` passes. At this head it has 79 result lines (lines that start with `test result: `, with the space) and 3 952 tests; the unit tests of `pero-config` are 128. The four lines of `config_link_premise` are in the output.
4. *Case 51:* `git diff --exit-code main -- tests/acceptance` names only new files below `tests/acceptance/tests/config_link_premise/`; below `crates/` the branch changes `crates/pero-config/src/links.rs` only; no manifest and no lock file.
5. *Case 52,* on Linux, in a container, with the temporary folders and the build on an ext4 volume: `cargo test -p pero-config --lib`, and the targets `config_link_premise`, `config_links` and `config_open` of `pero-acceptance`, each once.
   - All pass. `config_links` and `config_open` write “20 of 20 rounds passed” for every swap case.
   - The four premise lines go into `integration-N.md`, beside those of the Mac (V1).
   - On Linux case 1 is expected to count no question without a text. A count above zero is reported for the person, and is no failure.
   - `/tgt/139` on the volume `pero-linux-target-137` holds the unit tests of `pero-config` built from `763e204`. Run `cargo clean -p pero-config` there first all the same.
6. *The update before the push.* The branch is one commit behind main `355e126`, which is task 034.
   - Main changed no file of `pero-config`.
   - One file changed on both sides, `docs/open-questions.md`. It has the merge setting `union`, and a trial merge (`git merge-tree`) ends without a conflict. Look that the section of 139 and the section of 034 are both whole after the merge.
   - The check runs again after the update. Its sums change with what 034 added: `platform_open` has 30 tests on this branch and 31 on main.
   - The test step of `scripts/check.sh` has `--no-fail-fast` (V1); it is there now.
7. *What to read first in the log of the runner,* in this order:
   - The four lines of `config_link_premise`. Case 1: `<unanswered>` says whether the runner gave no text at all in that run, and `at most <run> of them in one call` says how long that lasted; 16 fails the case. Case 2: every answer must be “a symbolic link”. Case 3 judges nothing; it shows what a question through the link gets there.
   - The three result lines that V4 asks for: `config_link_premise` 3 passed, `config_links` 20 passed, `config_open` 31 passed.
   - `platform_open` 31 passed, now that 034 is in main. V4 does not ask for it; V6 does, for main.
   - The list of failed targets at the end of the test step, or that there is none.
8. *When a case that allows no refusal refuses.* The swap cases 20, 21, 30, 31, 35 and 36 of `config_open` allow the two files and nothing else. The branch can still give them the refusal `a symbolic link took the place of a part of the path while it was read` on a system where the text fails sixteen times in a row in both attempts (K9, section 14). Then V5 says:
   - its fourth row, when case 1 of the premise target failed with a call of sixteen questions without a text: no merge; a P1 against K2 and A2, the bound, which development cannot close;
   - its sixth row, when the premise target passed and the case names the refusal: no merge; a P0 or P1 with the answer and the four premise lines. It goes to development, which says whether the code does what K1 to K4 say. The reviews 1 to 4 say that it does, so the specification would not cover the answer, and the main session decides between the one return to design and a block.
   - The swap cases 20, 23 and 27 of `config_links`, which failed on the runner under main, allow the refusal.
9. *The other rows of V5 that end without a merge:* the third, when case 2 of the premise target saw something else than a link (against K9 and A3); and the fifth, when case 1 saw another text or another error (against K9). A run that ran is never started again.

## What was run

- `ls -d ~/.pero` at the start: “No such file or directory”. The free space of the data volume: 76 GiB before the whole build, 75 GiB before the container.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole, at `763e204`: exit 0, “all checks passed”; 79 result lines, 3 952 passed, 0 failed, 0 ignored; the unit tests of `pero-config` 128, the five new tests among them; `config_link_premise` 3, `config_links` 20, `config_open` 31, `platform_open` 30. No swap case failed. The four lines:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 812351 calls, 8157 moves, 407705 times the text one, 404646 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 14834 moves, 800000 times a symbolic link; the text after it: 401254 times one, 398746 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 9840 moves, 400910 times the file of 1 byte, 399090 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- The Linux lint, `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning.
- `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0. Against main the branch changes, below `crates/` and `tests/acceptance/`, only `crates/pero-config/src/links.rs` and the five new files of `tests/acceptance/tests/config_link_premise/`; no manifest and no lock file.
- On Linux, once, in the container `pero-linux-cr4-139-1` of the image `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), as an ordinary user, the worktree mounted read-only, the build in `/tgt/139`, the temporary folders in `/e/cr4-139` on ext4. `cargo clean -p pero-config` came first (235 files, 117.9 MiB), and Cargo then compiled `pero-config` from the worktree. `cargo test -p pero-config --lib --locked`: 128 passed, 0 failed, the five new tests and the three loops among them. `/home/pero/.pero` was absent before the tests and after them.
- In the scratch copy, the unit tests of `pero-config`: with no rule, 145 passed; then 25 runs with one seeded rule each, which are the ten of point 1, the seven narrower forms and the eight for the new rows. Each failed at least one test of the branch.
- A trial merge of the head with main `355e126` that touches no file of the worktree: no conflict.

## What was not run

- Nothing on macOS 26.
- On Linux only the lint and the unit tests of `pero-config`. The three acceptance targets on ext4 are case 52, the integration tester’s.
- The sixteen rules of review 3, and the rules of the reviews 1 and 2, were not seeded again: the tests that catch them did not change.
- No workflow on GitHub was started, run again or cancelled. Nothing was pushed, and the branch was not updated with main.

## Leftovers

They are listed in `notes.md`, “Code review 4”: the scratch folder `target/cr4-139/` in the task worktree, and the folder `/e/cr4-139` on the Docker volume `pero-linux-ext4`. The one container ran with `--rm` and ended by itself. No image was built or pulled, no volume was made, and no process was ended with a signal.

## The home folder

`ls -d ~/.pero` at the start and at the end: “No such file or directory”.
