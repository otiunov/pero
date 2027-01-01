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
