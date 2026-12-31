Verdict: changes requested

# Code review 3 of 139-config-links-macos-26

Reviewed: development 3, the diff of `24620a4` against the head `9208d4e` (`5866207` the tests, `9208d4e` the notes); the branch as a whole against main `76c2cb5`; and the eight answers of run 53008539593 of the workflow `check-macos`, which ran the walk of main on macOS 26.7.3.

In short:

- No line of product code changed, and the product code is right in every place this review looked at; I ran it there.
- Finding 1 of review 2 is closed as it was written. All sixteen rules fail, each at the question it starts at.
- The eight answers of the runner are all the fault that this task removes. None shows a gap in the design. On each of the eight schedules the branch gives an answer that the frozen case allows.
- One P2 is open, on the tests alone, and it comes from an omission of mine. Review 2 said that the three loops close the space of the changed arm. They close it for two of the four answers of the question for the text. An error of another kind from a later question for the text is staged by no test at any number, and a walk that takes such an error for “no link” passes all 123 unit tests. Four looped stagings with the doubles that exist close it. Finding 1 has them, and a table that shows the space whole.

## The findings of the reviews 1 and 2

| Finding | State |
| --- | --- |
| Review 1, 1 (P2), no test at a later question about an entry | Closed in review 2 |
| Review 1, 2 (P3), case 26 (b) is not the layout of its row | Open, for the backlog; the row is the designer’s |
| Review 1, 3 (P3), the number of result lines | Closed with finding 2 of review 2 |
| Review 1, 4 (P3), two rows of `test-cases.md` | Open, for the designer |
| Review 2, 1 (P2), the three tests hold K1 and K4 at the second question and for the bound 1 only | **Closed as it was written.** The three tests are loops over every question from the second to the sixteenth, the third also over the bounds 1 and 3 and with room for one text more. Each of the fifteen rules fails exactly one of them, and the sixteenth fails three tests. Point 1 below has the runs |
| Review 2, 2 (P3), the notes say 94 lines | Closed. The notes say 79 in the four places, and say how the 94 and the 106 came about. My check of this head has 79 |

## Findings

### P2

**1. No unit test stages an answer of the question for the text other than a text and `InvalidInput` at a later question, except `PermissionDenied` at the second.**
`crates/pero-config/src/links.rs:466-475`, the two arms; `:3323-3390`, case 29 (b), the only test that stages such an answer at a later question, by its script at `:3360-3366`; `:3514`, `:3578` and `:3649`, the three loops. Specification K1 point 3 (“an error of another kind is treated as 136 X3 and X14 say”), K4 point 3 (“by whichever question”) and point 4 (“from any of the questions for the text”), K6, D1, T2.

The question for the text has four kinds of answer, and the loop of `walk_from` has an arm for each: a text, `InvalidInput`, `PermissionDenied`, and an error of another kind. The loops of development 3 hold the first two at every question. For the other two I seeded fourteen rules, each chosen by an environment variable in my scratch copy:

| Seeded rule | From which question | Failed tests of the branch | Could give |
| --- | --- | --- | --- |
| An error of another kind is “no link”, and the part is added | the second on | **0** | **A third file or a mixed tree** |
| The same | the sixteenth only | **0** | **A third file or a mixed tree** |
| An error of another kind is dropped, and the text is asked again | the second on | **0** | The error lost, and a refusal after the bound |
| An error of another kind ends the attempt as out of date | the second on | **0** | A refusal in the place of the error |
| `PermissionDenied` is “no link”, and the part is added | the second on | 1 (case 29) | |
| The same | the third on | **0** | **A link that may not be read becomes a part: a third file or a mixed tree** |
| The same | the sixteenth only | **0** | **The same** |
| `PermissionDenied` ends the attempt as out of date | the second on | 1 (case 29) | |
| The same | the third on | **0** | A refusal in the place of the error of 136 X14 |
| `PermissionDenied` is returned as it is, not as the error of 136 X14 | the second on | 1 (case 29) | |
| The same | the third on | **0** | An error that does not name the link |
| The error of 136 X14 is returned without the question about the entry | the second on | 1 (case 29, by its count) | |
| The same | the third on | **0** | The error of X14 for an entry that is no link |
| The rule of 136 X13 is not applied to a text of the third question or later | the third on | **0** | **A link of another user in a shared folder is followed** |

Ten rules pass all 123 unit tests. Four of them add a link as a part, which is the fault that this task removes, and a fifth follows a link that 136 X13 forbids.

This is not a matter of the number of a question alone. D1 is the decision of the task: “An error from the question for the text is never proof that an entry is no link.” The unit tests hold it for `InvalidInput` at every question, for `PermissionDenied` at the first and the second, and for every other error at the first only. K1 point 3 says what a later question does with an error of another kind, and no test asks it at any number. T2 asks that the unit tests hold every statement K for certain. On the runner the later questions are asked for exactly the link that is being replaced, and N4 says that nobody knows which other answers that system gives.

The branch is right in all of it. Four tests of my scratch copy pass on the unchanged product code, each for every `n` from 2 to 16, and each of the ten rules fails at least one of them.

To close it, the same four as tests of the branch, with the doubles that exist (`text_at` and `about_at` of `Staged`, and `Scripted` with the built values of case 29) and nothing new in a double. Each loops `n` from 2 to 16:

- (a) *An error of another kind.* The text of a link gives no text `n` − 1 times, and its question of the number `n` answers with an error of another kind: `NotFound`, and one kind that is none of `NotFound`, `PermissionDenied` and `InvalidInput`. The walk ends with that error and the count 0. The text was asked `n` times and the entry `n` − 1 times, the last question is the one for the text, and nothing names a path through the link or the folder behind it.
- (b) *`PermissionDenied` for a link.* With `Scripted`: `InvalidInput` `n` − 1 times and then `PermissionDenied` for the link `dark`. The walk ends with the error of 136 X14, with its text. The text and the entry were asked `n` times each.
- (c) *`PermissionDenied` for an entry that is no link.* The questions about a folder below the number `n` are answered “a symbolic link”, its text gives no text `n` − 1 times, and the question of the number `n` for the text answers `PermissionDenied`. The walk ends with that error itself, without the words of X14, once when the question of the number `n` about the entry says “a folder” and once when it fails. The text and the entry were asked `n` times each.
- (d) *136 X13 for a late text.* With `Scripted`: the text of the link `l501` comes at its question of the number `n`. The walk ends with the error of 136 X13, with its text. The text was asked `n` times, and the entry `n` − 1 times by K1 and once by X13.

Where it ends. Review 2 answered this with a sentence, and the sentence was wrong: “With the three loops every rule that depends on the number of the question or on the room fails a test.” I had seeded rules for a text and for `InvalidInput` and had not laid the four answers side by side. The developer did all that review 2 asked. Here is the table instead of a sentence. The loop reads the number of the question, the answer for the text, the answer about the entry where it asks it, and the room of the kept texts, and nothing else:

| The answer for the text | Then | What the walk does | Held at the first question by | Held at every later question by |
| --- | --- | --- | --- | --- |
| A text | There is room | Kept, followed, counted once | The tests of 136 and 137 | The third loop, with room |
| A text | No room | The error of the bound | A test of 137 | The third loop, for the bounds 1 and 3 |
| `InvalidInput` | The question about the entry fails | That error | Case 26 | The first loop |
| `InvalidInput` | The entry is no link | The part is added | Case 26 and every test with a folder on its way | The second loop |
| `InvalidInput` | The entry is a link | The text is asked again; at the sixteenth the attempt is out of date | The cases 20 to 25 | Case 25, and every loop on its way to `n` |
| `PermissionDenied` | The entry is a link | The error of 136 X14 | A test of 136 | Case 29 at the second; **nothing from the third: (b)** |
| `PermissionDenied` | The entry is no link, or its question fails | The error itself | A test of 136 | **Nothing: (c)** |
| An error of another kind | | That error | The tests of 136 | **Nothing: (a)** |
| Behind the loop: a text at the last part in a shared folder | | The rule of 136 X13 | The tests of 136 | Case 29 at the second; **nothing from the third: (d)** |

With (a) to (d) every row is held at every question. Review 4 seeds the ten rules that survive here and no other. It seeds the sixteen of this review again only if one of the three loops changes.

### P3

None is new. The findings 2 and 4 of review 1 stay for the backlog.

## The eight answers of run 53008539593

The run was on a tree with the walk of main: `InvalidInput` from the question for the text makes the entry a part (F4). `config_links` ended with 17 passed and 3 failed, `config_open` with 26 passed and 5 failed, and each failure names an answer.

I traced each answer by reading, and staged each as one schedule in a unit test of my scratch copy. B1 is staged as “the first question for the text of the replaced link gives no text”. A move of the swapper is a rename at a named moment. With the rule of main seeded, the test must get the answer of the runner. Without a rule the same schedule runs on the branch. `<t>` is the temporary folder of a case.

K9 names three premises: (a) `symlink_metadata` says of the replaced name that it is a symbolic link, and does not fail; (b) `read_link` gives one of the texts of the link or `InvalidInput`, and nothing else; (c) it does not give `InvalidInput` sixteen times in a row.

| Case | The answer of the runner | How the walk of main gives it | Staged, main | Staged, the branch | Ruling |
| --- | --- | --- | --- | --- | --- |
| `config_links` 27, round 1, call 18 623 | `CannotEnter` for `<t>/cur/apps/app` with `NotFound` | B1 at `cur`: it becomes a part, and nothing is kept. The look at `<t>/cur/apps/app` goes through the link into the first tree and finds the folder. The swapper moves. The question whether the folder may be entered, `read_link` of `<t>/cur/apps/app/.`, goes through the link into the second tree, which has no `apps/app`. The attempt kept no text, so its end check holds without a question | That answer | `Ok(<t>/main/app)`: the end check throws the first attempt away, the second reads the second tree, which has no `apps/app`, and the main root answers | Closed; rests on (a) and (b). The refusal is allowed here, so (c) is not needed |
| `config_links` 20, round 1, call 20 | The sources `b` and `c`; `b/pero/x.yaml` of 1 byte and `c/pero/x.yaml` of 2 bytes; a fault `Read` for `b/pero/z.yaml` with `NotFound` | B1 at `cur`: a part, nothing kept. The space folder and `b/pero` are listed through the link in the second tree. A move. The two entries of `b/pero` are asked through the link in the first tree: `x.yaml` has 1 byte there, and `z.yaml` is not there, which the scan returns as the fault `Read` of that file (137 E5). A move back, and `c/pero` is read in the second tree | That answer, to the file and the fault | The result of the second tree, whole | Closed; rests on (a) and (b) |
| `config_links` 23, round 2, call 2 103 | `a.yaml` of 1 byte and `b.yaml` of 2 bytes, no fault | At the first file B1 at `cur`: a part, and the look goes through the link into the first tree. A move. At the second file the text of `cur` comes, `r2`, and is kept; the end check holds it | 1 and 2 bytes | 2 and 2 bytes: both files are read by the one kept text | Closed; rests on (a) and (b) |
| `config_open` 20, call 1 953 | `Ok` with `made-up-four`, the file `r2/a.env` | B1 at the first crossing of `cur`: a part. The text of `prod.env` is read through the link in the first tree: `../cur/a.env`. A move. At the second crossing the text of `cur` comes, `r2` | The bytes of `r2/a.env` | The bytes of `r1/a.env`: the kept text is the answer at the second crossing | Closed; rests on (a), (b) and (c) |
| `config_open` 21, call 391 | `Ok("three")`, the file `r1/files/b` | The same with the trees in the other order | The bytes of `r1/files/b` | The bytes of `r2/files/b` | Closed; rests on (a), (b) and (c) |
| `config_open` 31, call 21 658 | `Read` for `<t>/k/cur/prod.env` with `InvalidInput` | B1 at `cur`: a part, so the walked path is `<t>/k/cur/prod.env`. The look or the open goes through the link, and the system answers `InvalidInput` (B2). The walk of main cannot return that kind itself, because it takes it for “no link” | `InvalidInput`, with B2 staged as the answer of the look | The bytes of `r1/prod.env` | Closed; rests on (a), (b) and (c) |
| `config_open` 35, call 7 774 | The refusal of 136 X8 | The link is the last part. B1: a part, and the look finds a link, so the attempt is out of date. The second attempt meets the same | The refusal, with its text | The bytes of `files/one`, from one attempt with three questions for the text | Closed; rests on (a), (b) and (c) |
| `config_open` 36, call 697 | `Read` for `<t>/cur/space/src/pero/a.yaml` with `InvalidInput` | As case 31 | `InvalidInput` | The bytes of `r1/space/src/pero/a.yaml` | Closed; rests on (a), (b) and (c) |

What is certain, and what is not:

- **Certain:** the way by which each answer came is closed. On main the question for the text alone made `cur` a part. The branch adds a part only after `symlink_metadata` said of the entry itself that it is no link (`links.rs:458-460`). It asks nothing through `cur`: in every staged schedule no question names a path in which `cur` is a part that is not the last (K6). And it has one text for the link in an attempt. So B1 alone, with moves of the swapper in any order and number, no longer gives a third file, a mixed tree or an error of a question through the link. For any of them the system must now give a second wrong answer, about the entry itself, and that is (a).
- **Not certain, for all eight:** (a) and (b). Nobody has counted them on macOS 26. The log supports (a): the cases 21, 22 and 24 of `config_links` (6 000 scans each, under 12 166, 12 771 and 17 842 moves) and case 28 (100 000 lookups, 44 640 moves) passed in this run too, and their first question about the replaced link is `symlink_metadata`; and the refusal of case 35 is two looks that said “a symbolic link” right after B1. It supports (b) weakly: case 30 of `config_open` passed 40 000 calls under 19 320 moves, and another error from the text of its link would have been its answer. Premise case 2 counts (a), and premise case 1 judges (b), in the first run of this branch there.
- **Not certain, for the five of `config_open`:** (c). These cases allow no refusal. Under main a refusal needs B1 at the one question of each of the two attempts. Case 35 met that once in 7 774 calls, and case 30, of the same shape, not once in 40 000. B1 alone came sooner: it is behind the third file at call 391 of case 21 and behind the answer at call 697 of case 36. So B1 mostly did not last from one attempt to the next. That is a reading of a few numbers and no count, and it says nothing about questions that follow one another at once, as those of K1 do. The line of premise case 1, `at most <run> of them in one call`, is the count.
- **The two answers that are new in kind,** `NotFound` in the cases 27 and 20 of `config_links`, need no new behaviour of the system. B1 and ordinary moves give them, as the first two rows show. In the run of F1 the same root gave `InvalidInput` in the cases 27 and 20, by B2. The stand-in of review 1, which made B1 on the real file system under the rule of main, got both answers too.
- **No answer of the eight is one that the branch can still give** while (a) to (c) hold. So none is a finding, and none shows a gap in the design.
- **The one forbidden answer that the branch can still give** is the refusal in a case that allows none, when (c) fails. K9 and section 14 of the specification name it, and the code does what they say. Nothing in this run speaks for it. If the first run of the branch shows it, V5 says what follows: its fourth row when case 1 of the premise target counts a call of sixteen questions without a text, and its sixth when the premise target passed and a case names the refusal. In both there is no merge, and the finding is against the bound (K2, A2), which development cannot close: it is the designer’s.

## The points of the brief

**1. The sixteen rules.** In a scratch copy of the head: the file of review 2 with its rule switches, the block of development 2 switched off, and the three tests of development 3 cut from the head byte for byte. With no rule: 129 passed, the 123 of the branch and 6 of the reviews 1 and 2. Each rule ran under a time limit.

| Seeded rule | From which question | Failed tests of the branch | Where |
| --- | --- | --- | --- |
| An error of the question about the entry is “no link” | the second on | 1 | The first loop, `question 2` |
| The same | the third on | 1 | The first loop, `question 3` |
| The same | the sixteenth only | 1 | The first loop, `question 16` |
| That error is dropped, and the text is asked again | the second on | 1 | The first loop, `question 2` |
| The same | the third on | 1 | The first loop, `question 3` |
| That error ends the attempt as out of date | the second on | 1 | The first loop, `question 2` |
| The same | the third on | 1 | The first loop, `question 3` |
| The same | the sixteenth only | 1 | The first loop, `question 16` |
| An entry that is no link ends the attempt as out of date | the second on | 1 | The second loop, `question 2` |
| The same | the third on | 1 | The second loop, `question 3` |
| The same | the sixteenth only | 1 | The second loop, `question 16` |
| A late text that does not fit is followed | the second on | 1 | The third loop, `bound 1, question 2` |
| The same | the third on | 1 | The third loop, `bound 1, question 3` |
| The same | the sixteenth only | 1 | The third loop, `bound 1, question 16` |
| The same, only in an attempt whose bound is larger than 1 | the second on | 1 | The third loop, `bound 3, question 2` |
| The bound is judged before the entry is asked | the sixteenth | 3 | The first and the second loop at `question 16`, and case 25 |

No rule survives. The table of the notes, “Development 3”, is right in every row.

Whether the loops cover the whole space: no. They cover two of the four answers of the question for the text. Finding 1 has the other two and the table of the space.

**2. The changed tests as code.**

- *The expected values are those of the specification.* The first loop: the error itself, of the same kind and without the words of X14, with the count 0, and nothing asked after it (K1 point 1). The second: the part added and the walk going on, the text and the entry asked in turn `n` times, and for a file through a read the bytes in one attempt (K1 point 2; K2 for `n` = 16). The third: `Halt::Full` with nothing asked behind the link, and through a lookup the text of 137, `more than <bound> symbolic links were read`, with the candidate of the first root; with room for one text more the link is followed with the count 1 and the end check holds (K1 point 3, K4 points 1 and 2).
- *No test is weakened.* The nine hunks all lie at line 3495 or below; against the head of development 1 the file has one hunk, of added lines only, behind the last test of that head. The 127 lines that went are the bodies of the three tests of development 2 for one number. Every assertion they had is in the loops, and holds there at `n` = 2 and the bound 1 with the values it had: 2 and 2, the six lines at the end of the record, 2 and 3 for the read, 2 and 1 for the late text, 3 for the lookup with room. The layout of the third test has other names (`a0`, `x0`, `l0`) and no other shape.
- *The three departures.* The first loop starts at the second question: right, the first question is case 26, and case 30 for `InvalidInput`. `io_of` and `unwrap` gave way to a `match` with a message that names the question and the bound: right, a test may use `panic!`, and the linter passes. The check ran at `5866207` with the notes not yet committed: the commit after it changes `notes.md` only, and my check of `9208d4e` is green.

**3. The runs** are below.

**4. For the integration tester and the publish session.**

- Development 4 comes first, tests only, then code review 4.
- `/tgt/139` on the volume `pero-linux-target-137` now holds the unit tests of `pero-config` built from `9208d4e`. A session that builds there runs `cargo clean -p pero-config` first, as before.
- The branch is one commit behind main `355e126`, which is task 034. Main changed no file of `pero-config`. One file changed on both sides, `docs/open-questions.md`; it has the merge setting `union`, and a trial merge that changes nothing (`git merge-tree`) has no conflict mark: the section of 139, then the section of 034. The check runs again after the update, as the process says, and the sum of the tests changes with what 034 added.
- With 034 in the branch, the cases 24 and 25 of `platform_open` are expected to pass on the runner too: the target passed in run 53008539593. So the run on the pushed branch can pass as a whole, which is what V6 asks of main after the merge. V4 still asks for the three targets only.
- In the first run on the runner, read the four lines of the premise target first. Case 1 counts (c), with `<unanswered>` and `at most <run> of them in one call`; case 2 counts (a); case 3 says what B2 is there.
- A count of result lines is the count of lines that start with `test result: `, with the space: 79 for the whole check of this head.

## What was run

- `ls -d ~/.pero` at the start: “No such file or directory”. The free space of the data volume: 75 GiB before the whole build, 79 GiB before the container.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole, at `9208d4e`: exit 0, “all checks passed”; 79 result lines, 3 947 passed, 0 failed, 0 ignored; the unit tests of `pero-config` 123; `config_link_premise` 3, `config_links` 20, `config_open` 31. No swap case failed. The four lines:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 14702 moves, 800000 times a symbolic link; the text after it: 400580 times one, 399420 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 10195 moves, 399753 times the file of 1 byte, 400247 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 8338 moves, 401722 times the text one, 398278 times the text two, 0 questions without a text, at most 0 of them in one call
  ```

- The Linux lint, `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0. Against main the branch changes, below `crates/` and `tests/acceptance/`, only `crates/pero-config/src/links.rs` and the five new files of `tests/acceptance/tests/config_link_premise/`; no manifest and no lock file.
- On Linux, once, in the container `pero-linux-cr3-139-1` of the image `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), as an ordinary user, the worktree mounted read-only, the build in `/tgt/139`, the temporary folders in `/e/cr3-139` on ext4. `cargo clean -p pero-config` came first (235 files, 117.8 MiB), and Cargo then compiled `pero-config` from the worktree. `cargo test -p pero-config --lib --locked`: 123 passed, 0 failed, the three loops among them. `/home/pero/.pero` was absent before the tests and after them.
- In the scratch copy, the unit tests of `pero-config`: with no rule; with each of the 16 rules of point 1; with each of the 14 rules of finding 1; my four tests of finding 1, with no rule and under the rules; and the six tests that stage the eight answers of the runner, with the rule of main and with no rule. With no rule and all tests of the reviews: 139 passed.

## What was not run

- Nothing on macOS 26.
- On Linux only the lint and the unit tests of `pero-config`. The three acceptance targets on ext4 are case 52, the integration tester’s.
- Of the rules of finding 1, the fourteen of its table were run. Their narrower forms were not: for an error of another kind, the three rules that start at the third question and “out of date” at the sixteenth only; for `PermissionDenied`, “out of date” and the two rules of X14 at the sixteenth only; and the rule of X13 at the sixteenth only. Each is a part of a rule that survives, and no test of the branch stages the answer it reads at the question it starts at.
- No workflow on GitHub was started, run again or cancelled. Nothing was pushed.

## Leftovers

- In the task worktree, below `target/`, which git ignores, and removable only with `rm` or with the worktree: `target/cr3-139/`, with `head.tar`, the scratch copy `ws/` (its build output was cleared with `cargo clean`), `out/` with the logs, `summarise.py` and the two scripts of the container run. `target/cr1-139/` and `target/cr2-139/` are as they were; they were read and not written.
- The folder `/e/cr3-139` on the Docker volume `pero-linux-ext4`: three small files, the logs of the one container run. It is the person’s to remove.
- The one container ran with `--rm` and ended by itself. No image was built or pulled, no volume was made, and no process was ended with a signal.

## The home folder

`ls -d ~/.pero` at the start and at the end: “No such file or directory”.
