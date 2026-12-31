Verdict: changes requested

# Code review 1 of 139-config-links-macos-26

Reviewed: the local diff of main `76c2cb5` against the head `b5f9046` of `task/139-config-links-macos-26` (development 1: `8b455e5`, `4162036`, `b5f9046`; the freeze is `14d3aa0`).

In short: the product code does what K1 to K4 say, and I found no path through it that adds a link as a part, loops without a bound or returns a third file. The verdict rests on one finding about the unit tests: what the walk does at a second or later question about an entry is run by no test of the branch, and one wrong rule there, which would bring the fault of main back, passes all 120 unit tests. The arm in question runs only on a system that answers as the runner does, so here the doubles are all that ever runs it. The finding is closed by unit tests alone; no line of product code has to change.

## Findings

### P2

**1. No unit test runs K1, points 1 and 2, at a later question about an entry, and none runs a text that comes late into an attempt that is full.**
`crates/pero-config/src/links.rs:3110-3145` (unit case 26), for the product lines `458-463` and `450-452`. Specification K1 points 1 to 3, K4, T2 (“Unit tests hold every statement K for certain”), T6 (the row “The question about the entry is asked where it must not be, or its error is lost”), `test-cases.md` case 26.

Every test that stages an answer of the question about an entry other than “a symbolic link” stages it at the first question about that entry: case 26 (a) and (b), case 30, and the two staged answers of section 9. After K1 point 3 the walk comes to points 1 and 2 again, and there no test follows it. Five wrong rules that I seeded into a scratch copy pass all 120 unit tests of the branch:

| Seeded rule, applied from the second question for the text of one entry on | Failed tests of the branch | What it would do |
| --- | --- | --- |
| An error of the question about the entry is taken for “no link”, and the part is added | 0 | The fault of F4 again: a link becomes a part and the system follows it, so a third file or a mixed tree, on a system on which `symlink_metadata` fails for a link that is being replaced (N4) |
| An error of the question about the entry is dropped and the text is asked again | 0 | The error of K1 point 1 is lost |
| An error of the question about the entry ends the attempt as out of date | 0 | The error of K1 point 1 is lost; a refusal in its place |
| An entry that is no link ends the attempt as out of date | 0 | Against K1 point 2: a refusal where a file and a link take turns under one name (`config_open`, cases 22 and 23, on a system with B1) |
| A text that does not fit into what the attempt may keep is followed all the same | 0 | A link that was read and is not kept is not asked by the end check of 137 E2, so a mixed tree in an attempt that is at its bound |

The first is the one that weighs: it is the merged rule of main for exactly the moment that only the runner produces. The branch itself is right in all five places. My scratch tests show it: with the first question about the entry answered “a symbolic link” and the second answered with an error of the kind `PermissionDenied`, `InvalidInput` or `NotFound`, the walk ends with that error, the count is unchanged, the part is not added and nothing is asked after it; with the second answered by the system for a regular file or a folder, the part is added and the walk goes on through it.

To close it, with the staging that section 5 already allows (an answer of `about` for one question by its number, as a value or as an error), so without a change of the specification:

- the text of an entry gives no text two times, the first question about it says “a symbolic link” and the second is an error: the walk ends with that error, of the same kind, the part was not added, the text was asked 2 times and the entry 2 times, and nothing was asked after them; with `PermissionDenied` and with `NotFound` at least;
- the same with the second question about the entry answered “no symbolic link”: the part is added, the walked path goes through it and the count is 0;
- a text that comes at the second question for an entry while the attempt has kept as many texts as its bound: the error of the bound, as for a text that came at once.

### P3

**2. Unit case 26 (b) is not the layout of its row.** `crates/pero-config/src/links.rs:3132-3144`; `test-cases.md` case 26. The row has a regular file `g` and the walk of `<c>/g`; the test has a folder `g` with a file `h` and walks `<c>/g/h`. The test is the stronger of the two, because it shows that nothing is asked below the part. The row and the test should say the same.

**3. “106 `test result` lines” is not the number of result lines.** `tasks/139-config-links-macos-26/notes.md:288` and `:436`; `test-cases.md` case 50. The whole check writes 79 lines that start with `test result:`. The 106 counts every line that holds the two words, and 27 of those are names of tests. The sums, 3 932 and 3 944 passed, are right.

**4. Two rows of `test-cases.md` do not fit what the tests have to do.** `tasks/139-config-links-macos-26/test-cases.md`, reading 45 and case 22. Reading 45 says that the second part of the test of 136 “changed only in the one number”, and reading 42 asks that no comment still calls `InvalidInput` “no link”; the developer changed the comment at `crates/pero-config/src/links.rs:1788-1789`, which is right, and is the developer’s departure (2). Case 22 expects 3 questions for the text of the link, which the rule “the attempt ends at the first question without a text” gives too; the developer added the observation of the one attempt at `links.rs:2913-2914`, departure (3). Both changes are right and within what a developer may do with a unit test. The rows are the designer’s; nothing here is for development.

## The eight points

**1. The rule, against K1 to K4 and W5.** It holds. `walk_from`, `crates/pero-config/src/links.rs:439-484`.

- The counter `asks` is a local of one step, set to 0 when the step has no kept text for its entry (`:445`). It is per entry and per step, never per walk or per attempt.
- A step asks `read_link` at most 16 times and `symlink_metadata` at most 16 times: the question in place is asked only while `asks < MAX_TEXT_ASKS` (`:462`), and the sixteenth answer without a text for a link ends the attempt as out of date (`:463`). No path through the loop goes on without a new question, so there is no loop without a bound.
- The part is added in one place (`:480-483`), reached only by `break None` at `:460`, after the entry itself said that it is no symbolic link. No other arm reaches it: an error of the entry question returns (`:459`), a link asks again or ends the attempt, `PermissionDenied` returns (`:466-474`), any other error returns (`:475`).
- A text is kept in one place (`:450`), before it is counted, whichever question gave it. A text that comes at a later question runs the same lines as one that came at once: the keep, the rule of the shared folder (`:486-501`), the count, the empty text, the parts. A question without a text keeps nothing and counts nothing.
- An entry with a kept text is asked neither question (`:440-443`).
- The end check (`:708-713`), the two questions for a path followed by `/.` (`:426-431`, `:699-702`), the look, the open step, `twice` and `two_attempts` are as on main. The second attempt is a new walk, or a new `Attempt`, through the same `walk_from`, so it sees the same rule.
- At the bound a caller sees: for the open of a secrets file or of a workflow file, after two attempts, an error of the kind `Other` with the text `a symbolic link took the place of a part of the path while it was read`, carried as the read error of each of the two; for a scan, `ScanError::Read` with the folder as given and a source with the text `a symbolic link changed during each of the two attempts to read it`; for a lookup, `WorkdirError::Read` with the working directory, the candidate of the first root and that same source. Unit case 25 holds all three, and I read `sources.rs` and `workdir.rs`, which the branch does not change, for how they carry them.
- No new error variant, no public item, no constant that another crate sees. Outside the test module the file has no `target_os`, no `unsafe`, no `unwrap`, `expect` or `panic`, no clock, no sleep, no thread.
- W5: the comment of the module (`:16-23`), of `Ask::text` (`:96-98`) and of `walk_from` (`:400-407`) say what K1 to K3 say and name the task. No comment calls `InvalidInput` “no link” for an entry; the comment of `enter` (`:695-697`) speaks of a folder’s own entry `.`, which is D7.

**2. Other places that read an error of a question as a property of the entry.** `walk_from` was the only one. In `pero-config`, `InvalidInput` is read in three places, all in `links.rs`: the changed arm, and the two questions for `/.`, which D7 keeps. The other crates only build errors of that kind (the conversions to C strings in `pero-platform`, and `pero-wrapper`), and `read_link` is called in one other place of the product, for `/proc` on Linux in `pero-platform`. `Attempt::entry` (`:659-672`) rests on `symlink_metadata` alone, as on main, which is premise B3.

**3. The unit tests.** The 15 unit cases test what their rows say, with the one difference of finding 2. The seven tests of section 9 changed only in numbers and lists of questions, in the two stagings that section 9 names, and in the third part of the test of 136; no expectation of a result changed. Departure (1), the count of 1 000 questions in every `Staged` double, is within section 5: it changes no answer of a double in a test of main. Departure (3) is a tightening of a unit test and needs no specification review; finding 4 has it. The wrong rules are in the next section; finding 1 has the survivors.

**4. The third file.** Rebuilt in a unit test of my scratch copy: the layouts of `config_open` cases 20 and 21, with a relative and with an absolute text, under a double that gives no text for the replaced link in every pattern over its first four questions, with the link replaced at up to two moments of the call, and 20 000 schedules more that were drawn at random: 68 400 schedules.

| Rule | The first file | The second file | A third file | A refusal |
| --- | --- | --- | --- | --- |
| The branch | 43 367 | 25 033 | 0 | 0 |
| The rule of main | 35 248 | 21 098 | 12 054 | 0 |
| The attempt ends at the first question without a text | 31 473 | 19 857 | 0 | 17 070 |

On the real file system, with a stand-in in `System::text` of the scratch copy that answers `InvalidInput` once for a link whose text differs from the text that the system gave for the same entry the time before, the frozen targets gave:

| Rule | `config_open` | `config_links` |
| --- | --- | --- |
| The rule of main | 27 passed, 4 failed: case 20 returned the value of the third file; the cases 21, 30 and 35 returned the refusal of 136 X8 | 16 passed, 4 failed: the cases 20, 23, 27 and 30, the four cases of F2, with a scan of two trees, two files of two sizes, an error for a candidate through the link (here `NotFound`), and the refusal |
| The branch | 31 passed, with more than 131 072 answers without a text | 20 passed, with more than 131 072 |

So the stand-in fails the rule of main in the four cases of `config_links` that failed in the run of F1, and in `config_open` with the third file, and the branch returns one of the two files the path named, or a refusal where a case allows one, and never a third file. The stand-in is mine and is not macOS 26: it hides a text that the system gave, at the moment of the question, and it does not make B2, so case 27 fails with another error than the one of the log.

**5. The 22 amendments.** A program of my own applied the changes of section 8 in memory to the three documents as they are at `14d3aa0`: 8 in `tasks/136-config-open/spec.md`, 11 in `tasks/137-config-scan-links/spec.md` and 3 in `tasks/137-config-scan-links/test-cases.md`. Each result is byte for byte the file at the head. Each new text stands once and carries its mark of 139. An old text still stands only in 8.1 (b), 8.1 (h), 8.2 (i), 8.2 (k) and 8.3 (c), where it is the start of its new text. Nothing else changed in the three files.

**6. The commands and the readings.**

- Case 50: `scripts/check.sh`, once, whole: exit 0, “all checks passed”, 3 944 passed, 0 failed, 0 ignored; the unit tests of `pero-config` 120; `config_link_premise` 3, `config_links` 20, `config_open` 31. No swap case failed. The four lines of my run:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 8243 moves, 401711 times the text one, 398289 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 15605 moves, 800000 times a symbolic link; the text after it: 401423 times one, 398577 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 10198 moves, 399608 times the file of 1 byte, 400392 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- Case 51: against main the branch adds exactly the five files of `tests/acceptance/tests/config_link_premise/`, and `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/` exits 0. Below `crates/` only `crates/pero-config/src/links.rs` changed. No `Cargo.toml`, not `Cargo.lock`, nothing of `scripts/`, of `.github/` or of `crates/pero-platform/`.
- Readings 40, 41 and 42: point 1 and point 2 above. Reading 43: point 5. Reading 46: case 51.
- Reading 44: the premise target calls no function of `pero-config`, writes its lines in the form of Q5 and Q6 directly to `std::io::stderr()`, has no `cfg(target_os)` and no `unsafe`, starts no process, waits only with `wait_for`, and reads outside its temporary folders only the two files of Q6. Case 3 judges no answer; the cases 1 and 2 judge every answer when it comes, and the loop of case 1 counts as the walk does.
- Reading 45: point 3, with finding 4.
- Case 52 is the integration tester’s. The developer ran it; I did not.

**7. The cost.** One `symlink_metadata` more for every part of a walked path that is no link, and nothing else: no memory that outlives a step, no descriptor, no dependency. Counted in the scratch copy: a scan of one source with 100 workflow files, below a space folder whose text has `p` parts, asks 2`p` + 103 questions (`p` for a text, `p` + 102 about an entry, one listing): 119 for the 8 parts of the test, 113 for 5 parts, which is the number of section 9, where 137 had 108. A lookup with two roots and candidates of 9 parts asks 37 questions, 19 for a text and 18 about an entry. That is 5 to 8 `lstat` calls more for a scan that runs every half a minute, and nothing for an idle daemon between scans. The lightness budget is not touched.

**8. What must still run, and what the publish session must know.**

- Development 2 adds the unit cases of finding 1. Then `scripts/check.sh`, the Linux lint and code review 2.
- The integration tester runs case 52: on Linux, on ext4, in a container, the unit tests of `pero-config` and the targets `config_link_premise`, `config_links` and `config_open`, with the four lines of the premise target of both systems in `integration-N.md` (V1).
- The flag of V1 is there: the test step of `scripts/check.sh` at the head has `--no-fail-fast`.
- Nothing here ran on macOS 26. Section 11 holds: the Linux check green, then one run of `check-macos` on the pushed branch that ran, with `config_link_premise`, `config_links` and `config_open` passed. `platform_open` cases 24 and 25 may be red in that run until their own task is merged; they are no part of the condition (V4, V5, section 13).
- What to read first in that run is the line of premise case 1: `<unanswered>` says whether the runner met B1 at all in that run, and `at most <run> of them in one call` says how far the bound of 16 is from what the system does. A run with `<unanswered>` 0 says nothing about the fix.
- What a bound that is too small looks like, from an experiment of mine: with the stand-in changed to hide the text 15 times in a row after every replacement, and armed again by every further replacement, six cases of `config_open` that allow no refusal failed on the branch, the cases 20, 21, 30, 31, 35 and 36, each with the refusal `a symbolic link took the place of a part of the path while it was read` and none with a third file. For example: `case 20: call 391 of the reader gave an answer that is not allowed: Err(Read { space: SpaceName("prod"), file: "<t>/k/cur/prod.env", source: Custom { kind: Other, error: "a symbolic link took the place of a part of the path while it was read" } }), which is the error of a second attempt that ended as out of date (X8).` With 3 in a row the target passed, 31 of 31, with more than 524 288 answers without a text. This is the limit that section 14 names and K9 (c) allows, not a fault of the code; on the runner it would be the fourth or the sixth row of the table of V5. It was a run with a seeded stand-in in the scratch copy, and it was not run again.

## The wrong rules that were seeded

All in a scratch copy of the head, one at a time, chosen by an environment variable, each run under a time limit; the unit tests of `pero-config`, 120 of the branch and 4 of mine. With no rule: 124 passed.

The developer’s eight, which I repeated, with the same numbers as `notes.md`:

| Rule | Failed tests of the branch |
| --- | --- |
| The rule of main | 18 |
| The attempt ends at the first question without a text | 10 |
| No text at the end check is no change | 1 (case 33) |
| No bound | 2 |
| A bound of 15 | 3 |
| A bound of 17 | 2 |
| An error of the question about the entry is “no link” | 3 |
| An error in place of “out of date” at the bound | 2 |

Mine, 26:

| Rule | Failed tests of the branch |
| --- | --- |
| The counter of the questions is shared by all entries of a walk | 4 |
| The counter of the questions without a text is shared by all entries of a walk | 4 |
| The question about the entry is asked once in a step and its answer used again | 3 |
| The answer about the entry is kept for the whole attempt | 7 |
| A text that comes at the sixteenth question is dropped, and the attempt is out of date | 1 (case 20, with 15) |
| `symlink_metadata` replaced by `metadata`, which follows the link | 15 |
| K1 in the first attempt and the rule of main in the second | 2 (case 25, and the test of 136) |
| The end check skips an entry that once gave no text | 3 (cases 22, 23, 24) |
| “No link” when the question about the entry itself answers `InvalidInput` | 1 (case 30) |
| A text of a later question is followed and not kept | 4 (cases 22, 23, 24, 28) |
| A question without a text counts as a link | 3 |
| The rule of the shared folder (136 X13) is not applied to a text of a later question | 1 (case 29) |
| `PermissionDenied` at a later question is not treated by 136 X14 | 1 (case 29) |
| K1 only for a part that is not the last | 11 |
| K1 only for the last part | 13 |
| K1 only in the walk of a read | 8 |
| K1 only in an attempt of a scan or of a lookup | 12 |
| At the bound the part is added | 1 (case 25) |
| At the bound the error of the kept texts in place of “out of date” | 2 |
| The end check asks again in place (against D6) | 1 (case 33) |
| After three questions without a text the part is added | 3 |
| **An entry that is no link at a later question ends the attempt as out of date** | **0** |
| **An error of a later question about the entry is “no link”** | **0** |
| **An error of a later question about the entry is dropped, and the text is asked again** | **0** |
| **An error of a later question about the entry ends the attempt as out of date** | **0** |
| **A text of a later question that does not fit into the kept texts is followed** | **0** |

The five that survive are finding 1. The second of them could let a third file or a mixed tree through, and the fifth a mixed tree in an attempt at its bound.

## What was run

- At the start: the free space of the data volume, 117 GiB.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole: point 6.
- The Linux lint, `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0.
- The program for section 8: point 5.
- In the scratch copy: the unit tests of `pero-config` with no rule and with each of the 34 rules; the frozen targets `config_open` and `config_links` under the stand-in, as point 4 and point 8 say: six runs.

## What was not run

- Nothing on macOS 26. No machine of the loop has it.
- Nothing on Linux but the lint. No ruling needed a container: the changed arm has no branch by system, the developer ran the unit tests and the three targets on ext4 and on tmpfs, and case 52 is the integration tester’s.
- No workflow on GitHub was started, run again or cancelled.

## Leftovers

In the task worktree, below `target/`, which git ignores, and removable only with `rm` or with the worktree: `target/cr1-139/`, with `head.tar`, the scratch copy `ws/` (its build output was cleared with `cargo clean`), `out/` with the logs, `check_section8.py` and `summarise.py`. No process of mine is left, and no container was started.

## The home folder

`ls -d ~/.pero` at the start and at the end: “No such file or directory”.
