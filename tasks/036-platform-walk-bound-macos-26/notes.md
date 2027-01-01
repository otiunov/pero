# 036-platform-walk-bound-macos-26: notes

## Design 1

The designer’s working notes for iteration 1. The result is in `spec.md`, `test-cases.md` and `frozen-change.diff`; the assumptions are also in `docs/open-questions.md`, section `## 036-platform-walk-bound-macos-26`.

### The seven questions, and where each is answered

| # | Question | Answer | Where |
| --- | --- | --- | --- |
| 1 | Fault of the product or of the test? | Of the test, and of the statement S6 of 028 that it held. At sixteen holds in a row without a text the walk makes its second attempt; at thirty-two it answers `Changed`; it never hands out a third file. No crate outside `pero-platform` calls the walk yet | `spec.md`, sections 3 and 5 (D1) |
| 2 | Should case 86 fail where the walk does not refuse? | No. It counts and prints every run, with the runs by their length, and fails by another rule: more holds without an answer than replacements | D4, D5, P1 to P6 |
| 3 | The right bound? | 16 stays. No bound removes the race, none can be measured here, and for a link that is replaced once the answer is “never” at any bound. No pause, no other way of asking | Section 4, D3, section 6 |
| 4 | What does T5 allow on macOS 26, and do the frozen cases fail at one `Changed`? | They fail at the first `Changed`. On macOS their swapper gets a limit of eight moves while no call returns, so the race cannot fail them; they allow no new answer. One new case holds the limit | D6, C1 to C8, section 9, `frozen-change.diff` |
| 5 | The two gaps of 028 V5 | The table of section 12 (V5) has a row for any other unit test of the crate and sends a swap case that names an answer to design | Section 12 |
| 6 | The merge condition | One run of `check-macos` that ran, judged by five named unit tests and the target; at most three starts; merge on the Linux check when no run showed them. One run cannot tell the change from its absence by counting; the built sequence of case 12 and the line of the run stand in | Section 12 |
| 7 | The amendments | Twelve amendments of the specification of 028 and eight of its test cases, the new row of case 29 among them; four comments of `walk.rs`. No statement of 136, 137 or 139 changes | Sections 7.2 and 10 |

### What was read

- `tasks/028-platform-link-walk/`: `spec.md` (D18, S1 to S6, H1 to H3a, N2 to N5, T4 to T9, V1 to V5, section 14, M25 and AA4), `test-cases.md` (the swap, the rows 20 to 28 and 85 to 89, row 66), `design-review-1.md`, `code-review-2.md` (point 4), `notes.md`.
- `tasks/035-platform-open-slash-macos-26/spec.md` (sections 11 to 18, as the form), `tasks/034-platform-open-macos-26/` (its `frozen-change.diff` and how it is described), `tasks/139-config-links-macos-26/spec.md`.
- The code at main 07828a7: `crates/pero-platform/src/walk.rs`, `crates/pero-platform/src/sys/mod.rs`, `crates/pero-config/src/links.rs` and its three users (`secrets.rs`, `sources.rs`, `workdir.rs`), the frozen files `tests/acceptance/tests/platform_walk/swapped.rs` and `support/swap.rs`, `tests/acceptance/tests/config_link_premise/`, `.github/workflows/check-macos.yml`.
- `docs/concept.md` for links and for the systems: it says “Linux and macOS are supported” and nothing about symbolic links or a release of macOS.
- The three logs of the runs 53032967790, 53044055998 and 53061345296, which the main session had copied to the scratch folder.

### What the logs gave

All of it is in `spec.md`, section 2. The sums that the specification uses: 1 012 533 holds, 148 899 moves and 104 564 holds without a text in the three runs of case 86; 0.687, 0.709 and 0.718 holds without a text for every move; 92 848 paced moves in the cases 26 and 27 of the three runs; 1 500 000 calls of the cases 20, 21, 22, 25 and 28 without a `Changed`. The logs print only the longest run of each case, so the distribution of the runs is not in them.

### The prototype, and every run of it

The system of every run: macOS 27.3.1, build 26C91, arm64, 12 processors, an ordinary user. Nothing ran on macOS 26 and nothing on Linux.

A scratch copy of the tree at 07828a7 was exported under `target/design1-036/copy/` and built into its own build folder, `target/design1-036/copy/target/`. The prototype changed four files of the copy: `crates/pero-platform/src/sys/mod.rs` (the support and the tests of 7.3, and the stand-ins below), `crates/pero-platform/src/walk.rs` (case 88) and the two frozen files. No tracked file of the worktree was changed by a run.

The stand-ins are scratch code in `hold_link` of the copy, switched by a variable of the environment, and are in no committed file:

- *the model:* after the text was read, a handle whose link count is 0 is answered as `Hold::Nothing(NoAnswer::Text)`;
- *the slow reader:* the model, and a loop of `std::hint::spin_loop` after the open;
- *the burst:* the model, and every hold that it leaves without a text is followed by a fixed count of holds that give nothing;
- *nothing without a replacement:* a hold that gives nothing for the first of every two calls, whatever the entry.

| Run | What | Result |
| --- | --- | --- |
| unit-1 | The unit tests of `pero-platform` with the prototype | `ok. 124 passed`. Every count of no answer 0; every line `the runs by their length: none` |
| unit-2 | The same under the model | `ok. 124 passed`. Premise 2: `400000 holds, 60801 moves, 177617 times the text a, 177892 times the text b; no answer: 0 times the open, 0 times the handle about itself, 44491 times the text, 0 times the flags, at most 2 holds in a row; the runs by their length: 1: 44489, 2: 1` |
| unit-3 | Case 86 under “nothing without a replacement” | Failed as designed: `premise 2: 200000 calls gave no answer and the name was replaced 25521 times: a call gave no answer without a replacement of its own. This failure names an answer: it is never flaky and is never run again` |
| unit-4 | Case 86 under the model, with 24 threads that only spin | Passed. `33862 times the text`, 51 489 moves, `at most 13 holds in a row; the runs by their length: 1: 33069, 2: 265, 3: 33, 4: 15, 5: 9, 6: 5, 7: 1, 9: 1, 13: 1` |
| unit-5 | The same with 48 such threads | Passed. `14325 times the text`, 49 890 moves, `at most 7 holds in a row; the runs by their length: 1: 13834, 2: 159, 3: 29, 4: 12, 5: 1, 6: 2, 7: 3` |
| unit-6 | Case 86 under the slow reader, 50 000 turns | Passed, in 281 seconds. `400000 holds, 1980230 moves, 13 times the text a, 4 times the text b; … 399983 times the text, … at most 107961 holds in a row; the runs by their length: 558: 1, 2357: 1, 8315: 1, 10462: 1, 29341: 1, 44062: 1, 53103: 1, 59168: 1, 84656: 1, 107961: 1` |
| unit-7 | The unit tests with the final text of the prototype, no stand-in | `ok. 124 passed`, in 21.6 seconds |
| acc-1 | `platform_walk` as main has it, under the model | `ok. 24 passed`. No `Changed` in the cases 20, 21, 22, 25 and 28; 0 in the cases 23 and 24 |
| acc-2 | The same under the burst of 32 | 7 failed: the cases 20, 21, 22, 25, 26, 27 and 28, each at its first `Changed` |
| acc-3, acc-4 | The dropped variant (below), plain and under the burst | Passed plain; under the burst the paced cases 26 and 27 failed |
| acc-5 | Case 20 as main has it, under the slow reader, 20 000 turns | Failed at call 1: `Changed, with the path as given, which this case does not allow`, after 99 moves |
| acc-6 | The paced case 27 as main has it, under the slow reader | Passed: `100000 calls returned, 49974 moves, 49998 times Bytes(r1), 50002 times Bytes(r2)` |
| acc-7, acc-9 | `platform_walk` with the frozen change, no stand-in; acc-9 is the text of `frozen-change.diff` | `ok. 25 passed`, in 88 seconds. The waits of the swapper in 100 000 calls: case 20: 6, 21: 3, 22: 7, 23: 16, 24: 7, 25: 14, 28: 4. The moves: 48 494, 48 392, 63 731, 89 166, 97 022, 89 361 and 36 185. The lines of the cases 26 and 27 have no part about waits |
| acc-8 | Case 20 with the frozen change, under the slow reader | Passed: `100000 calls returned, 757164 moves, 70735 times the mode 0600, the size 2 and the bytes r1, 29265 times the mode 0644, the size 9 and the bytes r2-longer; the swapper waited 94317 times for a call to return` |
| acc-10 | Case 29 with the line `limit.moved();` taken out | Failed at once: `case 29: the swapper has made 27 moves before its wait number 1, and its limit allows 8`. The line was put back, and the copy was compared with the diff again |

The linter, with `-D warnings`: clean for `-p pero-platform --all-targets` and for `-p pero-acceptance --test platform_walk`, on the final text. `cargo fmt --all` was applied in the copy before the diff was made.

In the prototype the first of the two new unit tests had the name `premise_2_counts_sixteen_holds_in_a_row_without_an_answer_and_does_not_fail`; the specification names it `a_run_of_holds_without_an_answer_is_counted_and_fails_nothing`. The body is the one that ran.

### `frozen-change.diff`

Made with `git diff --no-index` between two scratch folders that hold the two frozen files as main has them and as the prototype has them, with the prefixes set so that the paths are those of the repository. `git apply --check` accepts it from the root of the worktree at 07828a7. `git apply --numstat`: 193 added and 18 removed in `support/swap.rs`, 86 added and 11 removed in `swapped.rs`. The text of the diff is the text that passed in acc-9.

### The variant that was dropped

The first design of the frozen change allowed `Changed` on macOS in the cases 20, 21, 22, 25 and 28 (a value that said whether `Changed` is an answer of the case on this system). It was built and run (acc-3, acc-4) and then dropped for the limit of the swapper: it widens five cases by a prediction, since no such `Changed` was ever seen on macOS 26, and it takes from every Mac the five cases that would catch a walk that refuses one link under one walked path. The limit keeps the cases as strict as they were and makes the race unable to fail them. `spec.md`, D6.

### The texts that were checked

- Each old text of section 10.1 stands exactly once in `tasks/028-platform-link-walk/spec.md` at 07828a7: twelve texts, on the lines 3, 302, 304, 307, 340, 386, 418, 419, 421, 423, 443 and 620.
- Each old text of section 10.2 stands exactly once in `tasks/028-platform-link-walk/test-cases.md`: on the lines 3, 13, 60, 94, 134, 135 and 137, and one row begins with `| 28 |`, on line 106.
- Each old comment line of 7.2 stands exactly once in `crates/pero-platform/src/walk.rs`: the lines 60 and 61, 75, 80 and 81, 259 to 261.
- No frozen test reads the comments of `walk.rs`. Two frozen tests read `src/sys/mod.rs` as a text: case 14 of `platform_group_members` (the text `libc::kill` once in the crate) and case 26 of `platform_open` (three constants named there). The change of this task adds neither text and removes none.

### How the commands were run

- Every `cargo` command named the scratch copy with `--manifest-path`, so that it built into `target/design1-036/copy/target/` and never into the build folder of the worktree or of the main checkout. Some carried the variable of a stand-in in front of the command.
- In the scratch folder, files were copied and moved with `cp` and `mv` and folders made with `mkdir`; nothing was removed.
- Several read-only commands were issued in one message where they did not depend on each other. No command was refused.
- `ls -d ~/.pero` at the start and at the end: the folder does not exist. `df -h /System/Volumes/Data` before the builds: 74 GiB free.

### What was not run

- `scripts/check.sh`, and so `ops_wire_prune` and every other target than `platform_walk`.
- Anything on Linux, in a container or otherwise; anything on macOS 26; a push or a workflow.
- `cargo doc` with the new comments; the amendments of section 10 were not applied.
- The changed target under the model without the slow reader.

### Leftovers

All under `target/`, which git ignores. The build output of the copy was cleared with `cargo clean` at the end (1.6 GiB); what is left can only be removed with `rm`, so it stays:

- `target/design1-036/logs/`: the three logs, copied there by the main session.
- `target/design1-036/head.tar` and `target/design1-036/copy/`: the scratch tree with the prototype and the stand-ins, without its build output.
- `target/design1-036/out/`: the outputs of the runs above, and two diffs of the variants.
- `target/design1-036/d/` and `target/design1-036/old/`: the two pairs of frozen files of the diff, and the old texts of the amendments as patterns.

## Acceptance tests

Step 2a, on the head 8a2c3d4 of the task branch, on main 07828a7. The change of the frozen tests of 028 was made by `git apply tasks/036-platform-walk-bound-macos-26/frozen-change.diff` from the root of the worktree, and nothing else under `tests/acceptance/` was changed. The design review of this task is the specification review of the change, and its ruling 3 approves every hunk as written. The commit of the two files is 4ce89be: that is the freeze.

### The files

| File | Added | Removed | Hunks | Blob on main | Blob now |
| --- | --- | --- | --- | --- | --- |
| `tests/acceptance/tests/platform_walk/support/swap.rs` | 193 | 18 | 20 | f054cd1 | ce0c54e |
| `tests/acceptance/tests/platform_walk/swapped.rs` | 86 | 11 | 4 | 2f06c47 | f4e8ce7 |

279 lines added and 29 removed, as section 9 of `spec.md` says. No other file under `tests/acceptance/` differs from main: not `main.rs` of the target, whose header still names “the cases 20 to 28” (finding 5 of the design review, not for this step), not `support.rs`, no manifest and no file of the harness.

**The two files are those of main 07828a7 with the diff applied, byte for byte, with no departure in any line.** How that was checked:

- `git apply --check` of the diff passed at 8a2c3d4, and `git apply --numstat` gave 193 and 18, 86 and 11. The diff has 24 lines that begin with `@@`.
- After `git apply`, `git status` named the two files and no other, and `git diff --numstat` gave the same four numbers.
- `git hash-object` of the two files gives ce0c54e92e15658d8dc7f471411865b5df621a88 and f4e8ce79e35be43fc244b0810ad4c5f09c4390d8. The `index` lines of the diff are `f054cd1..ce0c54e` and `2f06c47..f4e8ce7`, and `git ls-tree 07828a7` gives f054cd1 and 2f06c47 for the two files of main. So each file is the very blob that the designer made the diff from.
- `git apply -R --check` of the diff passes on the changed tree.
- `git diff --stat origin/main -- tests/acceptance` after the commit: the two files, 279 insertions and 29 deletions.

Nothing in the diff was repaired, reworded or left out, and nothing in it looked wrong.

### The tests

The target `platform_walk` has 25 tests now. One is new, and nine run with the changed support; the fifteen fixed cases 1 to 15 of 028 are not touched. The case numbers of the second column are those of `test-cases.md` of this task.

| Test | Case | What changed |
| --- | --- | --- |
| `swapped::case_29_a_swapper_with_a_limit_makes_eight_moves_and_waits_for_a_call` | 1, 2, 3 | New. The values of C1, the rule of C2 by built counts, and the swapper with a limit and without a reader of C3 and C7 |
| `swapped::case_20_a_link_above_the_file_gives_one_file_with_its_own_values` | 4 | The swapper of `Pace::not_paced_on(Platform::current())`; on macOS the line ends with the waits (C4, C6) |
| `swapped::case_21_a_link_as_the_last_part_gives_one_of_its_two_files` | 4 | The same |
| `swapped::case_22_a_path_that_crosses_the_link_twice_has_one_text_for_it` | 4 | The same |
| `swapped::case_25_a_second_link_in_the_folder_of_the_name_is_not_taken_for_the_first` | 4 | The same |
| `swapped::case_28_walk_path_leads_into_the_old_target_or_into_the_new_one` | 4 | The same |
| `swapped::case_23_one_link_under_two_spellings_is_one_link` | 5 | The same swapper; `Changed` stays allowed, and the waits stand behind it in the line |
| `swapped::case_24_one_link_under_two_paths_of_its_folder_is_one_link` | 5 | The same |
| `swapped::case_26_a_name_that_is_a_file_and_a_link_in_turn_gives_one_of_the_two_files` | 6 | `Pace::Paced` in the place of `paced: true`; it does what it did, and its line has no part about waits |
| `swapped::case_27_an_old_target_that_is_gone_at_once_is_walked_again` | 6 | The same |
| The whole target | 7 | 25 tests |

The target needs nothing of the developer: it builds and passes on the branch as it is.

### What ran, and where

Every command ran for the task worktree and wrote its output to a file under `target/acc-036/out/`.

**On the Mac of the loop:** macOS 27.3.1, build 26C91, 12 processors, an ordinary user. The machine was loaded by other sessions: the load average was 23 during the first run and 15 later.

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test platform_walk`, run 1 | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 130.94s` |
| The same, run 2 | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 119.28s` |
| The same with `-- --test-threads=1`, run 3 | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 106.75s` |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | Clean: no warning and no error |
| `cargo fmt --all -- --check` | Clean: no output |

The lines of run 1, in the order of the cases. Case 29 writes no line of its own; the runner printed `test swapped::case_29_a_swapper_with_a_limit_makes_eight_moves_and_waits_for_a_call ... ok` in all three runs.

```
platform_walk: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round <temporary folder>
platform_walk: case 20: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 48517 moves, 49820 times the mode 0600, the size 2 and the bytes r1, 50180 times the mode 0644, the size 9 and the bytes r2-longer; the swapper waited 3 times for a call to return
platform_walk: case 21: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 48587 moves, 49928 times Bytes(x), 50072 times Bytes(y); the swapper waited 3 times for a call to return
platform_walk: case 22: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 62959 moves, 49943 times Bytes(r1a), 50057 times Bytes(r2b); the swapper waited 19 times for a call to return
platform_walk: case 23: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 102987 moves, 50210 times Bytes(r1a), 49786 times Bytes(r2b), 4 times Changed; the swapper waited 7 times for a call to return
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 80872 moves, 50065 times Bytes(r1a), 49935 times Bytes(r2b), 0 times Changed; the swapper waited 96 times for a call to return
platform_walk: case 25: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 79050 moves, 49738 times Bytes(sa), 50262 times Bytes(sb); the swapper waited 803 times for a call to return
platform_walk: case 26: 5 of 5 rounds passed; the numbers of the reader: 108212 calls returned, 16643 moves, 56076 times Bytes(file), 52136 times Bytes(two)
platform_walk: case 27: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 18268 moves, 50258 times Bytes(r1), 49742 times Bytes(r2)
platform_walk: case 28: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 46840 moves, 50067 times an Ok with is_folder() whose path() is <c>/r1/app, 49933 times an Ok with is_folder() whose path() is <c>/r2/app; the swapper waited 5 times for a call to return
```

The moves of the three runs, in brackets the waits of the swapper, and for the cases 23 and 24 how often `Changed` came:

| Case | Run 1 | Run 2 | Run 3, one thread |
| --- | --- | --- | --- |
| 20 | 48 517 (3) | 63 104 (2) | 60 359 (3) |
| 21 | 48 587 (3) | 63 288 (4) | 60 114 (6) |
| 22 | 62 959 (19) | 81 231 (9) | 81 223 (3) |
| 23 | 102 987 (7), 4 times `Changed` | 94 926 (11), 3 times `Changed` | 107 312 (5), 1 time `Changed` |
| 24 | 80 872 (96), 0 times `Changed` | 101 013 (5), 0 times `Changed` | 86 909 (15), 0 times `Changed` |
| 25 | 79 050 (803) | 101 576 (6) | 81 408 (6) |
| 26 | 16 643 | 24 074 | 22 106 |
| 27 | 18 268 | 19 385 | 17 979 |
| 28 | 46 840 (5) | 46 094 (5) | 42 931 (5) |

The lines have the form of C6 in every run: the cases 20 to 25 and 28 end with the waits, in the cases 23 and 24 behind the part about `Changed`, and the cases 26 and 27 have no part about waits. The other lines of the target were those of main: the cases 13 and 14 `did not run` without their variables, and case 10 `did not check: a walked path that is not UTF-8`.

**Two things that differ from the runs of the design and of the design review, both within what the cases allow:**

- Case 23 answered `Changed` 4, 3 and 1 times in 100 000 calls. The design and the design review saw 0 on this Mac. `Changed` is an allowed answer of the cases 23 and 24 (C5; 028 H3), so nothing failed. Whether the files of main give such a count on this machine under this load was not run here, so these notes do not say whether the limit or the load brought it.
- The waits of the swapper reached 96 in case 24 and 803 in case 25 of run 1, under the load average of 23; the design saw 3 to 16. The counts of moves stayed in the range of the other runs.

**On Linux:** `ubuntu:26.04` in a container started with `docker run --rm`, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, the user 1001, the worktree read-only, the build folder `u036/t` on the volume `pero-linux-target-137`. One container ran the target twice, with `cargo test --locked --offline -p pero-acceptance --test platform_walk` under `timeout 1500`: first with the temporary folders on the volume `pero-linux-ext4` (the line of the system: `type ext4`), then on the tmpfs of the container (`type tmpfs`).

| Temporary folders | Result |
| --- | --- |
| ext4 | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 47.99s` |
| tmpfs | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 37.12s` |

The lines on ext4, in the order of the cases, with the folder and the mount point of the line of the system left out:

```
platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round <temporary folder>; its mount <mount>, type ext4, source /dev/vda1, options rw,relatime
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 897120 moves, 200505 times the mode 0600, the size 2 and the bytes r1, 199495 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 883790 moves, 199950 times Bytes(x), 200050 times Bytes(y)
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1324229 moves, 201375 times Bytes(r1a), 198625 times Bytes(r2b)
platform_walk: case 23 did not run: the volume of the temporary folder tells case apart
platform_walk: case 24 did not run: no second path to the temporary folder
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1405137 moves, 200136 times Bytes(sa), 199864 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 460886 calls returned, 91051 moves, 110542 times Bytes(file), 350344 times Bytes(two)
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 137395 moves, 201299 times Bytes(r1), 198701 times Bytes(r2)
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 629114 moves, 198050 times an Ok with is_folder() whose path() is <c>/r1/app, 201950 times an Ok with is_folder() whose path() is <c>/r2/app
```

The lines on tmpfs:

```
platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round <temporary folder>; its mount <mount>, type tmpfs, source tmpfs, options rw,nosuid,nodev,relatime
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1736431 moves, 198260 times the mode 0600, the size 2 and the bytes r1, 201740 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1711191 moves, 201504 times Bytes(x), 198496 times Bytes(y)
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 2589211 moves, 203186 times Bytes(r1a), 196814 times Bytes(r2b)
platform_walk: case 23 did not run: the volume of the temporary folder tells case apart
platform_walk: case 24 did not run: no second path to the temporary folder
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 3252800 moves, 201245 times Bytes(sa), 198755 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 197136 moves, 109690 times Bytes(file), 290310 times Bytes(two)
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 198168 moves, 199913 times Bytes(r1), 200087 times Bytes(r2)
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1384328 moves, 204524 times an Ok with is_folder() whose path() is <c>/r1/app, 195476 times an Ok with is_folder() whose path() is <c>/r2/app
```

**No line on Linux has a part about waits,** on ext4 or on tmpfs: the swapper of the cases 20 to 22, 25 and 28 never pauses there (C4, C6). Case 29 passed in both runs, with its limited swapper: the runner printed `test swapped::case_29_a_swapper_with_a_limit_makes_eight_moves_and_waits_for_a_call ... ok` twice. The other lines were those of main on Linux: the cases 9, 11, 13 and 14 `did not run`. Both temporary folders were empty when the runs had ended.

### How the commands were run

- One simple command for each call. Every `cargo` command on the Mac named the worktree with `--manifest-path`, so it built into `target/` of the worktree and wrote nothing in the main checkout.
- The container was started with `docker run --rm` and the name `pero-linux-acc-036`, with the volumes `pero-linux-cargo`, `pero-linux-ext4` and `pero-linux-target-137`, a tmpfs, and the worktree read-only. Its root installed the build tools and handed over to the test user; the two scripts are `target/acc-036/acc-036-linux.sh` and `target/acc-036/acc-036-linux-user.sh`, and neither deletes anything.
- `ls -d ~/.pero` at the start and at the end: the folder does not exist. `df -h /System/Volumes/Data`: 110 GiB free before the build and 109 GiB before the container run. After the runs `pgrep -fl "pero wrapper|pero daemon|platform_walk"` showed nothing, and `docker ps -a` showed no container.
- No command was refused. Nothing was pushed, and no workflow was started.

### What was not run

- `scripts/check.sh`, `cargo test --workspace`, and every target of the acceptance crate but `platform_walk`; so `ops_wire_prune` was not run either.
- The unit tests of `pero-platform`, on either system: they are the developer’s.
- The files of main on this Mac under today’s load, for a count of `Changed` in case 23 to compare with.
- The seeded faults of case 29 and the stand-in for macOS 26: they are runs of the code reviewer (the cases 26 and 27 of `test-cases.md`).
- Anything on macOS 26.

### Leftovers

All under `target/`, which git ignores, or on the volumes of the loop. What can only be removed with `rm` stays:

- `target/acc-036/`: the two scripts of the container run, and in `out/` the outputs of the runs (64 KiB in all).
- `target/debug/` of the worktree: the build output of the target and of the linter, 1.4 GiB. It was not cleared: `cargo clean` for the worktree would remove the whole of `target/`, and with it the scratch folders `target/design1-036/` and `target/dr1-036/` of the other sessions of this task. The developer builds into the same folder next.
- On the volume `pero-linux-ext4`: the empty folder `acc-036/tmp`.
- On the volume `pero-linux-target-137`: the folder `u036`, whose build folder was cleared with `cargo clean` in a second container (3 700 files, 1.3 GiB).
- No container is left, and no new volume or image was made.
