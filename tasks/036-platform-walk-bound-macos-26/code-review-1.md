Verdict: approved

# 036-platform-walk-bound-macos-26: code review 1

Reviewed: the local diff between main 07828a7 and the head d420bbc of the task branch (`git diff origin/main...HEAD`: 12 files, 2 651 lines added, 144 removed), read against `spec.md`, `test-cases.md`, `design-review-1.md`, `frozen-change.diff` and `notes.md` of this task and against `CLAUDE.md`. The concept says nothing about symbolic links or about a release of macOS, so the references are to the specification, the test cases, the design review and `CLAUDE.md`.

No P0, P1 or P2 finding is open. Four P3 findings follow; none is for development to close. `scripts/check.sh` is green in the worktree.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. An exchange of the counts of two calls passes both new unit tests.** `crates/pero-platform/src/sys/mod.rs`, lines 1089 to 1095 (`HoldTally::hold`) and 1181 to 1201 (the test of P8). Reference: `test-cases.md`, case 12, “It fails when … a nothing counted under another call”; `spec.md`, P6 and P8. The test gives one nothing each for the open, the handle about itself and the flags, so a tally that counts the open under the handle about itself and the other way round still gives 1, 1, 57 and 1. The seed `n4` of this review did exactly that and survived both new tests; an exchange with the text is caught, 57 against 1. The test is the sequence that P8 binds, and the four arms are those of main, moved without a change, so development has nothing to close. The counts by call feed only the line, never the rule of `paid`. Of the same kind, and as main and P6 have it: `itself` is also raised by a hold that gave its link and whose handle, asked once more, gave no answer (lines 1076 to 1079), which is neither in `none.times` nor in the runs, so on a system that does this the four counts of the line add up to more than the count that `paid` is given. For the backlog: when the unit cases are changed next, the sequence of P8 gives the three calls different counts.
2. **P3. The rule of `paid` passed a system that gives a hold no answer without a replacement, one time in 64.** `crates/pero-platform/src/sys/mod.rs`, lines 759 to 767 and 1147. Reference: `spec.md`, S6, D5 and P3; finding 1 of the design review, which this measures. Under the stand-in for macOS 26 and, beside it, a hold that gives nothing for every 64th call whatever the entry, case 86 passed: 46 704 holds without a text against 52 029 moves. With every 32nd call it failed by 938 (52 933 against 51 995), and with every 8th clearly (88 001 against 49 880). So on this Mac the rule sees such a fault from about one hold in 32 on. Known and accepted by the design review, which gave the exact rule a board row of its own; the numbers are for that row.
3. **P3. The line of a case has no bound on its length.** `crates/pero-platform/src/sys/mod.rs`, lines 741 to 754 (`NoAnswers::runs`). Reference: `spec.md`, 7.3, P5 and V3 (“word for word”). Under the stand-in with the slow reader the line of premise 2 was 1 680 characters long here, with about 170 lengths (the developer saw 3 994 characters with 455). It is the form that 7.3 gives, and with 16 as the longest run that macOS 26 has shown, the line stays short there. Nothing to change; whoever copies the lines by V3 should know it.
4. **P3. Row 6 of V5 names one meaning for a failure of the two new unit tests, and on the runner it cannot be that one.** `spec.md`, section 12, V5, the row “One of the two new unit tests failed”; `crates/pero-platform/src/sys/mod.rs`, lines 1169, 1179, 1213, 1217 and 1224. The test of P8 makes five real holds: two of a link at rest, one of a regular file, one of a name that does not exist and one of a link with another text. Everything else in the two tests is built and gives the same on every machine. So a failure of one of them on the runner, while the Linux check and the Mac of the loop are green on the same commit, is an answer of that system to one of the five holds and not “the code is not as 7.3 and P8, P9 say”; development could close nothing. It is unlikely: by the design review, unit case 53 of 028 passed in all three logs of macOS 26, and no hold of premise 2 lost anything but its text there. For the board: such a failure is read as the row “failed with another answer” of V5, to design, with the left and the right side of the assertion.

## 1. The changed code against 7.2, 7.3 and section 10

The readings 20 to 25 of `test-cases.md`. All hold.

| Case | What was read, and how | Result |
| --- | --- | --- |
| 20 (W1, W3, D3, D11) | The diff for `crates/pero-platform/`: two files, `src/sys/mod.rs` and `src/walk.rs`; no manifest and no lock file. By a script of this review that sets the test modules aside: the part of `src/sys/mod.rs` in front of its first `#[cfg(test)]` (line 542) is that of main byte for byte, and behind it stand only the two `#[cfg(test)]` modules `premise` and `tests`; the part of `src/walk.rs` in front of its test module (line 922) is that of main with the four texts of 7.2 put in and nothing else, 23 changed lines, every one a `///` line; the test module closes on the last line of the file | Holds. `MAX_ASKS` is 16 and `MAX_LINKS` 40, each defined once; `hold_link`, `walk::hold`, `question`, `open`, `call` and `second_attempt` are untouched; no public item changed; no switch of the environment and no stand-in reached the crate |
| 21 (K1 to K5, D9) | The four comments of `src/walk.rs` (lines 60 to 64, 78 to 80, 86 to 88, 266 to 270), compared mechanically with 7.2 | Each new text stands once, word for word, with the line breaks of the specification; each old text is gone; none names a release of a system. The comment of `Halt::OutOfDate` and those of `question`, `hold` and `open` are unchanged. `cargo doc -p pero-platform --no-deps` with `-D warnings` is clean |
| 22 (P1) | A search of `crates/pero-platform/src/` for `IN_A_ROW`, `gave no answer sixteen times in a row` and `sixteen holds in a row gave nothing` | No match. “sixteen” stands where a comment describes the bound of the walk, in the comments of 7.2 and in the comment of the test of P8 |
| 23 (P4, P7) | The end of the cases 85, 86 and 88 (`src/sys/mod.rs`, lines 1016 to 1033 and 1139 to 1149; `src/walk.rs`, lines 2633 to 2654) | The order of P4 in all three: the moves are read, the second thread is stopped, `moves` is the count that the stop returns or the count read before when the stop failed; the line; the failure of the rounds; the failure of the second thread; `paid`, for case 88 with the questions and the opens together. Nothing in the changed code sleeps, reads the time or compares a count in a row with a number. Run as well: in six seeded runs of the cases 85, 86 and 88 that failed by `paid` the line stood in front of the failure and both named the same count of moves (section 2) |
| 24 (AM1, AM2, D7) | The two documents of 028, by the same script: every old text of 10.1 (a) to (l) and 10.2 (a) to (h) replaced in the files of main, and what then still differs from the branch | Each new text stands, each old text is gone. What remains are the insertions alone, each behind its anchor: 10.1 (a) and (k), 10.2 (a), (c) and (h). 11 lines of `spec.md` and 7 of `test-cases.md` carry a mark. Nothing else in `tasks/028-platform-link-walk/` changed, the three stale texts of finding 9 of the design review included, and no file of 136, 137 or 139 |
| 25 (C5, C8) | `git diff --exit-code 4ce89be HEAD -- tests/acceptance`; `git diff --numstat` against main; `frozen-change.diff` applied to the two files of main in a scratch folder and compared with `cmp` | Exit 0. Two files differ from main, 193 and 18 lines in `support/swap.rs`, 86 and 11 in `swapped.rs`, and no other. Main with the diff is the branch, byte for byte |

Section 7.3, by a second script and by reading: every declaration, documentation comment and signature is as written; `none` returns nothing; `IN_A_ROW` is gone; the text of `paid` and the three lines of P5 are those of 7.3; the two tests have the bound names; `Swapper`, `Rounds`, `rounds`, `turn`, `say`, `ROUNDS`, `MOVES_FLOOR` and `NAMES_AN_ANSWER` are unchanged. `HoldTally::hold` is the closure that case 86 had on main without the count in a row, text for text (P6).

The three things that the developer names as visible are no departures: the closure of case 85 is only laid out anew by `cargo fmt`; the lines print the count of moves after the stop, which is what P4 asks; and the test of P8 asserts the two counts of the texts, which are part of the line that P8 gives.

After the freeze at 4ce89be the developer changed five files: the two source files, the two documents of 028 and `notes.md`. The tree that the developer ran on Linux (e6864fe) differs from the head in three comment lines of one test.

## 2. The tests as the product

Everything below ran in a scratch copy of the head under `target/cr1-036/seed/`, exported with `git archive` and built into a build folder of its own. The faults are scratch code, each switched by a variable of the environment, so one build ran them all; nothing of it is in the worktree’s own files, and nothing is committed. The copy with every switch off: `ok. 124 passed`.

In the tables, the cases 10 to 14 are rows of `test-cases.md` of this task; the cases 85, 86 and 88 are the unit tests of those names (its rows 15 to 17), and case 29 is the new test of the frozen target (its rows 1 to 3).

### Case 26, the seeded faults

| Part | The fault | Result |
| --- | --- | --- |
| (a) | `HoldTally::hold` fails a nothing when sixteen came in a row, with the text of main | Caught. Case 12 failed: `the hold number 16 in a row that gave nothing`, left `Err("premise 2: sixteen holds in a row gave nothing")`, right `Ok(())` |
| (b) | `paid` answers `Ok(())` always | Caught. Case 10 failed: left `Ok(())`, right the `Err` with the text of P3 |
| (c) | `NoAnswers::answered` does not end the run | Caught. Case 11 failed, `(4, 4)` against `(4, 2)`, and case 12, 60 against 40 |
| (d) | The line `limit.moved();` of `swap_until_stopped` taken out | Caught at once. Case 29: `case 29: the swapper has made 13 moves before its wait number 1, and its limit allows 8` |
| (e) | `MOVES_A_CALL` is 15 | The target does not build: `error[E0080]: evaluation panicked: assertion failed: MOVES_A_CALL + 1 < 16`, at `swapped.rs`, line 382 |
| (f) | `Pace::not_paced_on(Platform::Macos)` gives `Pace::Free` | Caught. Case 29: left `Free`, right `Limited` |

### Neighbours of this review

| Seed | The fault | Result |
| --- | --- | --- |
| `n1` | `paid` fails equal counts | Caught by case 10, at 0 and 0 |
| `n2` | `runs` leaves out the run that is open | Caught by case 11 (`1: 2`) and case 12 (`3: 1, 17: 1`) |
| `n3` | A hold that gave its link does not end the run | Caught by case 12, 60 against 40 |
| `n5` | `most` is not kept | Caught by the cases 11 and 12 |
| `n6` | The line prints `times` where `most` belongs | Caught by case 13 (`at most 60`) |
| `n11` | `Hold::NotALink` is `Ok` | Caught by case 14 |
| `n4` | The counts of the open and of the handle about itself exchanged | **Survived** both new tests: finding 1 |
| `g` | `Limit::allows` permits a ninth move | Caught by case 29: `the ninth move while no call has returned` |
| `h` | `Limit::allows` does not start again on another count | Caught by case 29: `after 0 moves since one call returned the swapper may move` |
| `i` | The swapper with a limit does not ask its limit | Caught by case 29: 12 moves before its wait number 1 |
| `j` | A wait is counted at every move | Caught by case 29: `[8, 8, 8, 8, 8]` against `[8, 16, 24, 32, 40]` |
| `u85` | Case 85 counts every answered question as no answer | Case 85 failed by `paid`: 1 000 000 against 13 386 moves; its line stood in front |
| `uq`, `uo` | Case 88 counts every answered question, or every answered open, as no answer | Case 88 failed by `paid`: with `uo` 400 000 against 55 708, with both 800 000 against 55 413, so the two counts are given together; its line stood in front |

One survivor, `n4`. Not staged, because no deterministic seed shows them: `paid` given the count read before the stop in the place of the count after it (held by reading 23), and the three branches of the handle that is asked once more (finding 7 of the design review, as on main).

### Case 27, the stand-in for macOS 26

The stand-in is the line of the case: in `hold_link`, directly after the text was read, a handle whose link count is 0 gives `Hold::Nothing(NoAnswer::Text)`. The slow reader spins 20 000 turns after the open of `hold_link`.

| Part | Run | Result |
| --- | --- | --- |
| (a) | The stand-in alone, all unit tests of the crate | `ok. 124 passed`. Premise 2: `400000 holds, 78291 moves, … 50229 times the text, … at most 5 holds in a row; the runs by their length: 1: 41746, 2: 3511, 3: 415, 4: 44, 5: 8`: above 0 and below the moves, and the runs add up to 50 229 |
| (b) | With the slow reader, swap case 20 with the two frozen files of main | Failed: `case 20, round 1: call 1 of the reader gave an answer that is not allowed: Changed, with the path as given`, after 81 moves |
| (b) | The same, with the files of the branch | Passed: 100 000 calls, 680 613 moves, 81 117 waits of the swapper, no `Changed` |
| (b) | The paced case 27, with main’s files and with the branch’s | Passed with both: 40 014 and 45 697 moves |
| (b), more than the case asks | The whole target with the files of the branch, stand-in and slow reader | `ok. 25 passed; 0 failed`, in 1 461 seconds. The strict cases 20, 21, 22, 25 and 28 passed with 696 708 to 788 274 moves and 85 849 to 98 144 waits of the swapper each; the cases 23 and 24 answered `Changed` 0 times; the paced cases 26 and 27 passed |
| (c) | A hold that gives nothing for every second call, whatever the entry, in the place of the stand-in | Case 86 failed by the rule: `premise 2: 200000 calls gave no answer and the name was replaced 34490 times: a call gave no answer without a replacement of its own. This failure names an answer: it is never flaky and is never run again`. **The line of the case stands in front of its failure** (finding 7 of the design review): `… 4 of 4 rounds passed; 400000 holds, 34490 moves, … 200000 times the text, … at most 1 holds in a row; the runs by their length: 1: 200000` |
| Of this review | Stand-in, slow reader and the old rule of seed (a) | Case 86 failed as run 53061345296 did: `round 1, call 16: premise 2: sixteen holds in a row gave nothing`, after 16 holds and 29 moves; its line: `0 of 4 rounds passed; 16 holds, 29 moves, … at most 16 holds in a row; the runs by their length: 16: 1` |
| Of this review | Stand-in and slow reader with the rule of this task | Case 86 passed, in 170 seconds: `400000 holds, 644507 moves, … 346055 times the text, … at most 7723 holds in a row` |

So the new rule passes where the old one failed, on the same stand-in, and it still fails a system that gives no answer without a replacement, down to about one hold in 32 (finding 2).

## 3. The two observations under load

Neither needs a finding. Both are notes for the board.

**`Changed` in swap case 23.** The files of main were run under the same load: a copy of the head got a second target, the folder of `platform_walk` with the two frozen files of main in the place of the branch’s, so the product code was the same in both. Two or three programs of the target ran side by side, each with its reader and its swapper, at a load average of about 24.

| Run | The files | Case 23, `Changed` | Case 23, waits | Case 24, `Changed` | Case 24, waits |
| --- | --- | --- | --- | --- | --- |
| In `scripts/check.sh`, one program | branch | 0 | 4 | 0 | 4 |
| 1, two programs side by side | branch | 507 | 1 117 | 0 | 231 |
| 1 | main | 354 | none, no limit | 0 | none, no limit |
| 2, three programs side by side | branch, worktree | 269 | 87 | 0 | 538 |
| 2 | branch, scratch copy | 245 | 101 | 0 | 117 |
| 2 | main | 271 | none, no limit | 0 | none, no limit |

Under the same load the files of main answer `Changed` in case 23 as often as those of the branch (354 and 271 against 507, 269 and 245). A program that runs alone answered it 0 times: with the files of the branch in the check of this review, and with those of main in the runs of the design and of its review. The load brings it, not the limit of eight moves. By the rule it could not be the limit either: the limit only makes the swapper pause, so it never adds a replacement to a call. `Changed` is allowed in the cases 23 and 24 (C5; 028 H3), and case 24 answered it 0 times in every run.

**The waits of the swapper.** Alone in the check the limit was reached 3 to 5 times in 100 000 calls, as the design saw. Side by side with other programs of the target it was reached 5 to 1 117 times in the cases 20 to 25 and 28 (in the strict cases 20, 21, 22, 25 and 28: 130, 5, 11, 429 and 27 in run 1; 438, 292, 50, 103 and 278 in run 2), and every case passed, 25 of 25 in each run. A wait is the reader standing still for eight moves of the swapper, so the count follows how often the reader loses its processor. The sentence of `test-cases.md`, “The limit was reached 3 to 16 times in 100 000 calls on the Mac of the loop”, holds for a machine that gives both threads a processor.

For the board: on the runner, which has 3 processors, both numbers can be far above those of a quiet Mac. That is what row 3 of V5 already says, “Nothing for the merge”; neither is a signal.

## 4. The code rules for what was added

- The test code uses `unwrap` and `panic!` and none of `todo!`, `unimplemented!` and `unreachable!`; the linter of the check is clean with `-D warnings`.
- Nothing that was added sleeps or reads the time, in the crate or in the two frozen files. The swapper with a limit waits with `std::thread::yield_now` and ends its wait on the stop flag too (`support/swap.rs`, lines 687 to 697).
- The waits for a real thread have the watchdog of `pero_acceptance::wait_for`: case 29 waits with it for every wait of its swapper and for its end before it joins (`support/swap.rs`, lines 906 to 927). The unit cases 85, 86 and 88 stop and join their second thread as main does (P7); the change adds no wait there.
- The new unit tests work in a new temporary folder, use no network and take no lock: they start no second thread.
- No new dependency; no manifest and no lock file changed. No state file, no secret and no log is touched by the change.
- No machine path, account name or address in a changed file.

## 5. The run on macOS 26 at publish

**What it can show.** That the five unit tests of V4 and the 25 tests of `platform_walk` pass on that system at the pushed head, which is: the change breaks nothing there. The first measured runs by their length of premise 2, and how often the swapper with a limit waits on a runner with 3 processors. Whether the holds without a text stay below the moves in a fourth run (0.69 to 0.72 of the moves in the three logs). And, only when its own line of premise 2 says `at most K holds in a row` with `K` of 16 or more and the test is `ok`, the change against the very answer that failed; that comes about one run in three.

**What it cannot show.**

- The repair by a green run. The unchanged test passes two runs in three. That the failure cannot come again is known from case 12, which failed here when the old rule was put back (seed (a)), from reading 22, and from the stand-in, where the old rule failed at call 16 and the new one passed.
- That S6 holds call by call. The rule is a sum over a case (finding 2).
- That the five strict swap cases can never answer `Changed` there. That holds by the rule of nine (C3), by case 29 and by S6, not by a count of green runs.
- Anything about a replacer that never pauses on macOS, which the task does not claim, and anything about Linux.

**Does the merge condition cover what could go wrong there.** Yes. Every outcome that this review could name has a row in V5 or among the five rows of ruling 4 of the design review: V4 met with `K` above or below 16; waits above 0; a case 85, 86 or 88 that fails by `paid`, by another answer, or by a failure that names none; a failed new unit test; another unit test; a swap case that names `Changed` or another answer; a swap case ended by the watchdog; case 29 or a fixed case; another target; another macOS; a step that failed in front of its tests; no run; and the nightly runs before and after the merge. Two remarks for the reading, neither a gap:

1. A failure of one of the two new unit tests on the runner alone is an answer of the system (finding 4).
2. `Changed` in the cases 23 and 24 and waits in the hundreds are load (section 3).

A failure by `paid` on the runner would be news about the system and not a race. If S6 holds, a hold loses its text only to a rename that lands during that hold, the holds of the case follow one another, and the moves are counted after the second thread has ended, so the rule cannot fail.

## What was run

On the Mac of the loop, macOS 27.3.1, build 26C91, 12 processors, an ordinary user, load average between 3 and 25. Every output went to a file under `target/cr1-036/out/`. **Nothing ran on macOS 26 and nothing on Linux.**

| Command | Where | Result |
| --- | --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, first | worktree | `ok. 1 passed; 0 failed; 46 filtered out` |
| `scripts/check.sh`, once, whole | worktree | Exit 0, `==> all checks passed`. 86 test targets, 4 252 tests passed, 0 failed, 0 ignored. The unit tests of `pero-platform`: `ok. 124 passed`; `platform_walk`: `ok. 25 passed`, 77 seconds |
| `cargo test -p pero-platform --lib -- --nocapture`, three times | worktree | `ok. 124 passed; 0 failed` three times (30, 42 and 32 seconds). The lines of the premises 1, 2 and 4 end with `the runs by their length: none`, every count of no answer is 0; premise 2 with 60 677, 61 216 and 57 954 moves |
| `cargo test -p pero-acceptance --test platform_walk -- --nocapture`, twice, as its own command | worktree | `ok. 25 passed; 0 failed` twice (249 and 290 seconds, side by side with the comparison runs). The lines of the cases 20 to 25 and 28 end with the waits of the swapper, those of 26 and 27 do not |
| `cargo doc -p pero-platform --no-deps` with `RUSTDOCFLAGS` set to `-D warnings` | worktree | Clean |
| The target with the two frozen files of main, twice | scratch copy | `ok. 24 passed; 0 failed` twice |
| The target with the files of the branch, once more | scratch copy | `ok. 25 passed; 0 failed` |
| The seeded faults, the neighbours and the stand-in of section 2, 33 runs: 21 of the unit tests or of one of their cases, 6 of case 29, one build, 5 of swap cases under the stand-in | scratch copy with the seeds | As section 2 says; every exit that was not 0 was a seeded fault failing as meant |
| Two scripts of this review that read the tree and write nothing but their report: the texts of 7.2 and of section 10 (159 checks), and the declarations and texts of 7.3 | worktree, read only | `ALL OK`, both |

## What was not run

- Anything on macOS 26.
- Anything on Linux, and no container: the tree that the developer ran on Linux differs from the head in three comment lines of a test, the seeds of this review are logic that no system changes, and case 35 is the integration tester’s.
- `cargo fmt`, `cargo clippy` and the Linux lint from the Mac as commands of their own; formatting and the linter ran inside `scripts/check.sh`.
- `scripts/check.sh` a second time, and any target but `platform_walk`, `ops_wire_prune` and the unit tests of `pero-platform` outside it.
- A seed for a second thread that fails in a move, for `paid` given the count read before the stop, and for the three branches of the handle that is asked once more.
- The files of main alone on a quiet machine: the design and its review have that number, 0.

## For the board

- No new row. The row that the design review asks for, the exact rule for the unit cases 85, 86 and 88, gets two notes: the numbers of finding 2, and the sequence of P8 with different counts for the three calls (finding 1).
- The run at publish is read by V5 with the five rows of ruling 4, and a failure of one of the two new unit tests on the runner alone as finding 4 says.
- `Changed` in case 23 and the waits of the swapper are gauges of load; the files of main answer `Changed` as often under the same load.

## Leftovers

Nothing in the tree: `git status` is clean apart from this file. No tracked file was changed, and nothing that this review did not create was changed, except that the check, the three runs of the unit tests, the two runs of `platform_walk`, `case_67` and `cargo doc` wrote build output into the worktree’s own `target/debug/` and `target/doc/`; it is not cleared, because `cargo clean` there would remove the scratch folders of the other sessions of this task.

In the scratch folder `target/cr1-036/` of the worktree, which git ignores, and which can only be removed with `rm`:

- `head.tar`: the archive of the head.
- `copy/`: the scratch copy with the second target `tests/acceptance/tests/platform_walk_main/`. Its build folder `t/` was cleared with `cargo clean` (6 516 files, 1.2 GiB) and is gone.
- `seed/`: the scratch copy with the seeded faults, the stand-in and the same second target. Its build folder `ts/` was cleared with `cargo clean` (9 714 files, 1.4 GiB) and is gone.
- `read/`: the files of main that the scripts compared with, and the two scripts.
- `frozen/`: the two frozen files of main with `frozen-change.diff` applied.
- `out/`: the outputs of the runs.

No container was started, no volume folder and no image was made. `~/.pero` did not exist at the start and does not at the end. After the runs no `pero wrapper`, `pero daemon` or `platform_walk` process of this review is left; one `platform_walk` process of another task’s worktree, `.worktrees/027-harness-exe-callers`, was running then and was left alone. No command was refused. Nothing was pushed, no pull request was opened and no workflow was started.
