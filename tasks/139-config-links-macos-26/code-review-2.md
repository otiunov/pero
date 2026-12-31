Verdict: changes requested

# Code review 2 of 139-config-links-macos-26

Reviewed: development 2, the diff of `1dd2794` against the head `4d988a7` (`b61edfe` the tests, `4d988a7` the notes), and the branch as a whole against main `76c2cb5`.

In short: no line of product code changed, and the product code is right at every question of a step; I ran it there. The five rules of review 1 now fail, each in one of the three new tests. The new tests stage the second question about an entry, and an attempt of the bound 1, and nothing else. The same five rules moved to the third question, to the sixteenth, or to a larger bound pass all 123 unit tests again, and two of them would bring the fault of main back. So one P2 is open, on the tests alone. It is closed by turning the three tests into loops; the last section of the finding says exactly how, and where the seeding ends.

## The findings of review 1

| Finding of review 1 | State |
| --- | --- |
| 1 (P2), no test at a later question about an entry, none for a late text in a full attempt | **Closed as it was written.** Each of the five rules fails one new test. Its closure named the second question only. That wording was mine, and the developer did what it asked; what it left open is finding 1 below |
| 2 (P3), case 26 (b) is not the layout of its row | Open, for the backlog. Named in the notes; the row is the designer’s |
| 3 (P3), the number of `test result` lines | Open: the notes were changed to 94, and the number is 79. Finding 2 below |
| 4 (P3), two rows of `test-cases.md` | Open, for the designer |

## Findings

### P2

**1. The three new tests hold K1 and K4 at the second question and for the bound 1, and nowhere else.**
`crates/pero-config/src/links.rs:3512-3658`; the staging at `:3526` and `:3528` (the error at the second question), `:3561` and `:3586` (“no link” at the second question), `:3612` and `:3640` (an attempt of the bound 1, the text at the second question). Specification K1 points 1 to 3, K2 (“When the sixteenth answer is `InvalidInput` and the entry is a symbolic link by K1”), K4 point 1, T2.

Ten rules that are the five of review 1 at another number of the question, or at another bound, pass all 123 unit tests of the branch:

| Seeded rule | Failed tests of the branch | Could give |
| --- | --- | --- |
| An error of the question about the entry is “no link”, from the third question on | 0 | **A third file or a mixed tree** |
| The same, at the sixteenth question only | 0 | **A third file or a mixed tree** |
| That error is dropped and the text is asked again, from the third question on | 0 | The error of K1 point 1 lost |
| That error ends the attempt as out of date, from the third question on | 0 | A refusal in the place of the error |
| The same, at the sixteenth question only | 0 | A refusal in the place of the error |
| An entry that is no link ends the attempt as out of date, from the third question on | 0 | A refusal against K1 point 2 |
| The same, at the sixteenth question only | 0 | A refusal against K1 point 2 and K2 |
| A late text that does not fit into the kept texts is followed, from the third question on | 0 | **A mixed tree** in an attempt at its bound |
| The same, at the sixteenth question only | 0 | **A mixed tree** in an attempt at its bound |
| The same from the second question on, in an attempt whose bound is larger than 1 | 0 | **A mixed tree** in an attempt at its bound |

This is more than a game with seeded rules at one place. K2 ends the attempt at the sixteenth question only for an entry that is a symbolic link. What the walk does when the sixteenth question about the entry fails, or says “no link”, is K1 points 1 and 2, and no test asks it: case 25 has a link at every question. A walk that judges the bound before it looks at what the entry is differs from the branch by the order of two arms of one `match`, and for an entry that is no link it passes every test. T2 asks that the unit tests hold every statement K for certain.

The branch is right at every number. Three tests of my scratch copy pass on the unchanged product code, and each of the ten rules fails exactly one of them:

- the error of the question about the entry at question `n`, for every `n` from 1 to 16 and for `PermissionDenied`, `NotFound` and `InvalidInput`: the walk ends with that error, the count is 0, the text was asked `n` times and the entry `n` times, and nothing is asked after it;
- “no link” at question `n`, for every `n` from 2 to 16, after `n` − 1 answers “a symbolic link”: the part is added, for a folder on the way through the walk and for a file at the last part through a read in one attempt;
- a text that comes at question `n`, for every `n` from 2 to 16, in an attempt of the bound 1 and of the bound 3 that has kept that many texts: the error of the bound, and nothing asked behind the link; with room for one text more it is kept, followed, and held by the end check.

To close it, the three tests become loops, with the staging they have and nothing new in a double:

- `an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error`: for every `n` from 2 to 16, `no_text_times(l, n)` and the error at the question about the entry of the number `n`; the text asked `n` times and the entry `n` times;
- `an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part`: for every `n` from 2 to 16, “a symbolic link” for every question about the entry below the number `n`; asked `n` and `n` in the walk, `n` and `n` + 1 in the read;
- `a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed`: for every `n` from 2 to 16, `no_text_times(b, n − 1)`, in an attempt of the bound 1 and in one of a larger bound that has kept as many texts as its bound; and the same staging with room for one text more, which is followed.

Where the seeding ends. The changed arm of `walk_from` reads four things: the number of the question in its step, the answer for the text, the answer about the entry, and the room of the kept texts. With the three loops every rule that depends on the number of the question or on the room fails a test. A rule that depends on something the arm does not read, such as which of the three readers called the walk or where the part stands in the path, is a rule about code that is not there; I seeded none and will seed none in review 3. Review 3 seeds the five rules of review 1 and the ten of this finding again.

### P3

**2. The notes now say 94 lines, and the number is 79.**
`tasks/139-config-links-macos-26/notes.md:288`, `:436`, `:499`, `:527`; finding 3 of review 1; `test-cases.md` case 50. A fresh run of the whole check at `4d988a7` starts 79 test programs, counted by its lines `Running` and `Doc-tests`, and writes 79 result lines, one for each. Three counts of that one log:

| The search | Lines | What it counts |
| --- | --- | --- |
| A line that starts with `test result: `, with the space | 79 | The result lines |
| A line that starts with `test result:` | 94 | The 79, and 15 names of tests in a module `result`, which are written `test result::case_…` |
| A line that holds `test result` | 106 | The 94, and 12 names of tests in a module `result_check` |

So the 94 of development 2 counts 15 names of tests, as the 106 counted 27. The sentence of the notes “The review counts 79; the three logs here have 94” compares two searches, not two logs. It also fits the 93 that another task counted on a branch without the target `config_link_premise`: one test program fewer, 78 and 15. The sums, 3 932, 3 944 and 3 947 passed, are right.

## The five points

**1. The five rules, and their neighbours.** Seeded as review 1 had them, in a scratch copy of the head, from the file of review 1 with the 165 new lines added; the added block is byte for byte the block of the head. With no rule: 127 passed, the 123 of the branch and the 4 of review 1.

| The rule of review 1 | Failed tests of the branch | The test |
| --- | --- | --- |
| An error of a later question about the entry is “no link” | 1 | `an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error` |
| That error is dropped and the text is asked again | 1 | The same |
| That error ends the attempt as out of date | 1 | The same |
| An entry that is no link at a later question ends the attempt as out of date | 1 | `an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part` |
| A late text that does not fit into the kept texts is followed | 1 | `a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed` |

The neighbours: the ten of finding 1 survive. Four more are caught:

| Neighbour | Failed tests of the branch |
| --- | --- |
| A late text is never followed, also when it fits | 10 |
| A late text is refused one kept text too early | 2 (case 27 and the new test for a late text) |
| A late text is kept one beyond the bound | 1 (the new test for a late text) |
| The bound is judged before the entry is asked, at the sixteenth question | 1 (case 25, which has a link at every question) |

So a late text that fits is followed and one that does not is refused, and both sides are held, for the bound 1 and the second question.

**2. The three tests as code.** They test what the statements say, and their expected values are those of the specification:

- the error of the question about the entry, of the same kind, with the count 0 and without the words of 136 X14, and nothing asked behind the entry (K1 point 1);
- the part added and the walk going on through it, with two questions for the text and two about the entry, and for a file through a read the bytes in one attempt (K1 points 2 and 3, K8);
- the error of the bound with the text of 137, `more than 1 symbolic links were read`, carried as `WorkdirError::Read` with the candidate, and the folder when there is room (K1 point 3, K4 point 1).

The staging is within section 5: an answer of `about` by the number of its question, as a value (`a_link`, `:3501`) or as an error, and `text_at`, which development 1 has. `git diff -U0 1dd2794 HEAD` has one hunk in `links.rs`, `@@ -3493,0 +3494,165 @@`, 165 lines added and none removed, behind the last test of the module: no test and no double of the branch changed, and no line outside the test module.

**3. The count.** 79. Finding 2 has the three searches.

**4. What ran.** Below.

**5. What changed in my view since review 1.**

- The closure that finding 1 of review 1 named was too narrow. It asked for the second question, and a rule at the third passes a test of the second. Finding 1 of this review names every number and says where it ends.
- Review 1 said that the branch is right in all five places. For the fifth, a late text in a full attempt, I had only read the code. Now it ran: at every question from the second to the sixteenth, for the bounds 1 and 3.
- Nothing changed in what I hold of the product code: `walk_from` is as review 1 read it.

## What was run

- `ls -d ~/.pero` at the start: “No such file or directory”. The free space of the data volume: 73 GiB before the whole build, 70 GiB before the container.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole, at `4d988a7`: exit 0, “all checks passed”; 79 result lines, 3 947 passed, 0 failed, 0 ignored; the unit tests of `pero-config` 123; `config_link_premise` 3, `config_links` 20, `config_open` 31. No swap case failed. The four lines:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 8425 moves, 402982 times the text one, 397018 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 15830 moves, 800000 times a symbolic link; the text after it: 400736 times one, 399264 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 10590 moves, 401720 times the file of 1 byte, 398280 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- The Linux lint, `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0. Against main the branch changes, below `crates/`, `scripts/`, `.github/`, `tests/acceptance/` and among the manifests, only `crates/pero-config/src/links.rs` and the five new files of `tests/acceptance/tests/config_link_premise/`.
- On Linux, once, in the container `pero-linux-cr2-139-1` of the image `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), as an ordinary user, the worktree mounted read-only, the build in `/tgt/139`, the temporary folders in `/e/cr2-139` on ext4. `cargo clean -p pero-config` came first (410 files, 176.8 MiB), and Cargo then compiled `pero-config` from the worktree. `cargo test -p pero-config --lib --locked`: 123 passed, 0 failed, and the three new tests are among them. `/home/pero/.pero` was absent before the tests and after them.
- In the scratch copy, the unit tests of `pero-config`: with no rule, with each of the 5 rules of review 1 and with each of the 14 neighbours, each run under a time limit; then my three tests for every number, with no rule and with each of the ten rules that survive.

## What was not run

- Nothing on macOS 26.
- On Linux only the lint and the unit tests of `pero-config`. The three acceptance targets on ext4 are case 52, the integration tester’s.
- No workflow on GitHub was started, run again or cancelled. Nothing was pushed.

## For the integration tester and the publish session

- Development 3 comes first, tests only, then code review 3.
- `/tgt/139` on the volume `pero-linux-target-137` now holds the unit tests of `pero-config` built from `4d988a7`. A session that builds there runs `cargo clean -p pero-config` first, as before.
- The flag of V1 is at the head: the test step of `scripts/check.sh` has `--no-fail-fast`. Section 11 of the specification holds as it is; what review 1 wrote for the publish session under its point 8 holds too.
- A count of result lines is the count of lines that start with `test result: `, with the space: 79 for the whole check of this branch.

## Leftovers

- In the task worktree, below `target/`, which git ignores, and removable only with `rm` or with the worktree: `target/cr2-139/`, with `head.tar`, the scratch copy `ws/` (its build output was cleared with `cargo clean`), `out/` with the logs, and the two scripts of the container run, `linux-outer.sh` and `linux-inner.sh`. `target/cr1-139/` of review 1 is as it was; it was read and not written.
- The folder `/e/cr2-139` on the Docker volume `pero-linux-ext4`: three small files, the logs of the one container run. It is the person’s to remove.
- The one container ran with `--rm` and ended by itself. No image was built or pulled, no volume was made, and no process was ended with a signal.

## The home folder

`ls -d ~/.pero` at the start and at the end: “No such file or directory”.
