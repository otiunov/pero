Verdict: changes requested

# Design review 1 of 139-config-links-macos-26

Reviewed: `spec.md` and `test-cases.md` at dc57c23, `notes.md`, `probe/`, the section of `docs/open-questions.md`, the merged code of `crates/pero-config/src/links.rs`, `sources.rs` and `workdir.rs`, the frozen target `config_links`, the specifications of 136 and 137, the saved log of the failed run, and design review 1 of 028.

The cause is right, the change is right, and it is the smallest one. Two things block, and both are small: one of the seven unit tests changes a result and not only a count, which the specification forbids the developer to change (finding 1), and the statements for the run on the runner have no answer for a run that got no runner, which one of the three nightly runs on record did (finding 2). Nothing else blocks. Everything below that says "ran" was run in a scratch copy of the tree at dc57c23 with the change of K1 to K4 written into it; nothing of the task was changed.

## Findings

No P0. No P1.

### P2

**1. One of the seven unit tests changes what a call returns, and the specification forbids that change.** Section 9 ("Seven unit tests … change, in the numbers of their questions and in nothing that a call returns"; the row for `the_question_about_an_entry_asks_once_for_what_is_no_link_and_walks_a_link`; "A unit test whose result changes … is not changed"), cases 31 and 45, W1, section 8.3; 137 P5 and E3 and case 42 of `tasks/137-config-scan-links/test-cases.md`; `CLAUDE.md`, "Commands" (`scripts/check.sh` must pass) and "Roles and the loop" (a developer does not change a test to make it pass).

- The last part of that test replaces the file `g` by a link directly after the question for its text and expects `attempt.path(g)` to be `Err(Halt::OutOfDate)`: the walk found a file and the look finds a link. With K1 the question about the entry comes after the hook, finds the link, the text is asked again and followed, and the call returns the place of `d/f`. That is K1, point 3, and it is right; the expectation of the test is what no longer holds.
- Ran: with the change, and with the seven tests changed in their numbers and lists of questions only, `cargo test -p pero-config --lib` gives 122 passed and 1 failed, at that assertion. The other six pass with changes of counts alone, as section 9 says. The prototype run of F7 could not show this: a test stops at its first failed assertion, and in this test a list of questions fails first.
- What follows as the specification stands: the developer may not change the assertion, so cases 31 and W1 cannot be met; case 42 of 137 keeps an expected result that the code no longer gives for its starting state ("a hook that replaces the file `g` by a link directly after the `read_link` for it"), and section 8.3 has no change for it, so the changes are 21 and not 20; and 137 P5 and E3, a link at the look of an attempt, lose the unit case that names them.
- Resolves it: (a) section 9 names this test as the one whose staging changes, with its expectation kept: the first question about `g` is answered "a regular file" by the double and the second by the system, so the look meets the link. Ran: with that staging all 123 tests pass. (b) Section 8.3 gets the change of case 42 of 137. (c) Section 5 lets the double stage an answer of `about` by question, not only an error. (d) The same staging as one more part of the 136 test `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again`: its first part now ends in one attempt, as section 9 says, so after this task no unit test drives a read through "the walk found a file, the look found a link, the second attempt follows it" (136 X8, case a) from end to end.

**2. The run on the runner has no defined outcome for a run that did not run, and its rule for the time of day does not match the record.** V2 ("not … within the half hour before or after 03:17 UTC"; "starts it once and never starts it again; a run that failed is read, not repeated"), V4 ("when GitHub gives no macOS runner until the next nightly run is due"), V5, case 53; `CLAUDE.md`, "Tests" ("A night run that got no runner is ignored").

- Read with `gh run list` and `gh run view`: the three scheduled runs of `check-macos` on record were created at 11:18 UTC (29 December, passed), 10:55 UTC (30 December) and 11:15 UTC (31 December, the run of F1). None started near 03:17. The run of 30 December got no runner: its one job has no step, was cancelled after 15 minutes, and the run reads `failure`.
- So a start around 11:00 UTC is the one that meets the nightly run, and `cancel-in-progress` of the workflow ends one of the two. A run that gets no runner ends within a quarter of an hour as a failed run without a log: V5 has no row for it, V2 forbids a second start, and V4 waits for a runner with nothing in the queue. Case 53 is the only run of the fix against the fault (T1), so its outcomes must be complete.
- Resolves it: V2 and V5 say when a run counts: the step that runs `scripts/check.sh` started. A run that did not get there (no runner, cancelled, a failure in a step before it) is no result; it is started again, a stated number of times or until the next nightly run is due, and only then does V4 fall back to the merge on the Linux check. "Never run again" stays for a run that ran. Before a start, `gh run list --workflow check-macos.yml` shows no run queued or in progress, and the hour around 11:00 UTC is left out in place of 03:17.

### P3

3. **Case 32 does not show "after one attempt".** Its numbers (the bytes of `two`, the text of `p` asked 2 times) are the same for the merged walk and for a walk that ends the attempt at the first question without a text. Ran: the case as written passes under all 22 seeded wrong rules. One observation more holds it: a part of `c` is asked for its text once in the call. K1, K8; T2.
4. **D6 and K4, point 7, have no unit case.** A rule "no text at the end check is no change" passes every planned case and every unit test of main; on a system with B1 it lets through an attempt that read a tree which was emptied after its link left it (137 H2). Reading 41 holds it only as long as nobody touches `Attempt::holds`. A case of 20 lines holds it (ran): the second question for the text of `<c>/cur` in the layout of case 23, which is the end check of the first attempt, gives `InvalidInput`; the scan returns the first tree after two attempts, with 4 questions for the text and 2 listings. D6, K4; 137 E2.
5. **K5 and K8 say "returns what it returned before", and one path does not.** Ran: for `<c>/d/n<NUL>n/../x` main opens `<c>/d/x`, because the question for `n<NUL>n/.` is answered with `InvalidInput` by `std` and 136 X4 takes that for a folder; with K1 the read is refused with `InvalidInput`, as the system refuses the path. The new answer is the better one. K5, K8 and the new text of 136 X3 in section 8.1 (c) should name it as a second difference beside 136 G2, point 9.
6. **Reading 43 cannot hold as written.** "No old text of section 8 is left": for 8.1 (b), 8.2 (i) and 8.2 (k) the old text is the start of the new one and stays. Checked by a program over the three files; the other 17 old texts are gone after the change, and every new text stands once. W6.
7. **One sentence of 136 stays stale.** `tasks/136-config-open/spec.md`, section 10, "Time": "the walk asks one question for every part of the path and of every link text". It needs the note that 8.2 (i) gives 137. Section 8.1.
8. **Section 14 does not name every place that lets the system follow a link.** Named: `open_regular` with `Follow`, the questions of task 224, the wrapper until 125. Not named, and none of them on the way of a scan, a lookup or the two reads: `crates/pero-config/src/file.rs` and `spaces.rs` (`std::fs::metadata` of the settings files and of the entries of the settings folder; in this crate, left as they are by 136), `crates/pero-platform/src/mode.rs` (`set_socket_mode` of task 018, in which the system follows the links of the folders above the socket), `crates/pero-ops/src/prune/root.rs` (`metadata`, `canonicalize`), `crates/pero-state/src/file/io.rs` (`metadata`), `crates/pero/src/backend.rs` (`is_dir`). By B2 each can answer `InvalidInput` on a system like the runner while a link on its path is replaced. No row is needed before a run shows one; the list should be whole, for 028 and for the reader of a later log.
9. **Section 3, the rows for the cases 27 and 20, say "nothing was kept".** On the runner the temporary folder lies behind the link `/var`, so one text was kept and the end check asked one question, which held. The verdicts stand.
10. **Request 1 is more than a convenience for this task.** `config_link_premise` sorts in front of `config_links`. Without `--no-fail-fast` a premise case that fails hides the results of `config_links` and `config_open`, which V3 asks to report and which the fourth row of V5 needs. The flag should be merged before this task is published. Section 11.
11. **V2 does not say that the start of the run needs the person.** `.claude/settings.json` allows `gh pr`, `gh run` and `gh repo view`; `gh workflow run` is not in it, so the command waits for an approval like a push. V2 should say so, and say that a session does not rephrase or repeat it.
12. **V4 and V5 do not say what follows when the deciding run is a nightly run on main after the merge.** A merged task cannot go back to design. It is a new top-priority fix task with the lines of the premise target. And "back to design" in V5 is a request: `CLAUDE.md`, "Findings and limits", sends a red run to development first; a premise that failed is a finding that development cannot close, and the main session decides between the one return to design and a block.
13. **Section 5 allows a wider double only "for a test that needs an error from `about`".** Case 29 (b) needs a double over built values that answers by question (ran: about 40 lines around the double of case 47 of 137), and finding 1 needs an answer of `about` by question. One sentence for all three.
14. **Case 25 "returns" only for a right rule.** A walk without a bound hangs the test program; there is no watchdog in a unit test. The double of the case should count its questions and fail above a number such as 1 000. T6.

## Rulings on the nine points

**1. The cause.** Walked through `walk_from`, `twice`, `Attempt`, `settle`, `scan_with` and `resolve_with` for each of the four layouts.

- *Case 30: deduced.* The text of the refusal is built in `twice` alone, when both attempts are out of date. The folder has no sticky bit, so only the look or the open meeting a link at the walked path gives that, and a link is the last part of a walked path only after `InvalidInput` from the question for its text. `k/prod.env` is a link at every moment. Twice in one call.
- *Case 23: deduced too, and from B1 alone;* the design puts it with the inferred ones. Two files that lead through `cur` come out in two trees only when the two walks used two texts of `cur` in one attempt. A kept text is used again, so one of the two walks kept none, which is the arm for `InvalidInput`. `InvalidInput` for one of the two static links `a.yaml` or `b.yaml` gives "out of date" at the look and no mix. It is **outside** the limits of 137: one link, one walked path, static trees. With one kept text a link that goes there and back still gives one tree, so 137 H4, points 5 and 7, do not apply, and 137 H1 promised one tree.
- *Cases 27 and 20: B1 is necessary, B2 is inferred.* `Os { code: 22 }` leaves a lookup or a scan only as the answer of a `symlink_metadata`. For a path without `cur` in it that would be a wrong answer about folders that nobody moves. With `cur` in the walked path (B1) it is a lookup of the system through a link in the moment of a rename, which F5 gives the same root. Case 20 fits to the entry: the listing in the second tree, `b/pero/x.yaml` with `InvalidInput`, `b/pero/z.yaml` not found in the first tree, `c/pero/x.yaml:2`.
- All four rest on one premise that the log cannot show: the system answers rightly about entries that nobody changes.
- *What would refute it:* zero questions without a text in case 1 of the premise target on the runner while the frozen cases still fail; a failure of its case 2; no `InvalidInput` in its case 3 while case 27 or 20 fails; or the four cases failing with the change.

**2. The fix.** Under B1 to B3 it gives the old file, the new file or a named refusal, on both systems.

- `symlink_metadata` answers with an error: the walk ends with it (K1, point 1). Safe, and the frozen cases and the premise target name it.
- `symlink_metadata` calls a link that is being replaced something else: the part is added and the fault of main is back, by number. Nothing in the walk can catch that; case 2 of the premise target can, and V5 has the row. It needs two wrong answers one after the other, which is the gain of D5.
- The text never comes within 16 questions: out of date, the second attempt, then the refusals that exist. Safe.
- The kind changes between the two questions: a file that became a link is followed (K1, point 3); a link that became a file is added and the look decides, as before.
- "Not a link: add the part" does not reopen the mix. It is the rule of main for an entry of which the system says itself that it is no link. What is left is 137 H4, point 6, as before.
- 16 is not measured and does no harm. By N3, case 30 needed two questions without a text in one call and met that once in 32 530 calls, which is about one question in 180 if the questions are independent; sixteen in a row are then out of reach. If they are not independent no number helps, and case 1 of the premise target prints the longest run.
- The cost is one `symlink_metadata` for every part of a walked path that is no link: `p` more for a scan (113 questions where 137 had 108 for 100 workflow files), about twice the questions for a lookup and a read, microseconds. Entries of a listing cost what they cost. The lightness budget is not touched. The other order of D5 would be cheaper by one question for each part and rest on one answer; the reasons of D5 hold for a file that 138 removes.

**3. The premise target.** Its cases 1 and 2 ask exactly the questions of K9 (a), (b) and (c), case 1 in the order of K1, and judge every answer when it comes. They can fail on the runner for the right reasons and for no other: an answer that is not a link, another error, a sixteenth question without a text. Case 3 judges no answer and says so; it still fails when it did not see both sizes, so it cannot pass by counting nothing (137 T4). Lines written directly to `std::io::stderr()` are in the log of a passing run, as the lines of `config_links` are. A target that calls only `std` is acceptable in the acceptance crate under A6: it is frozen with the change that rests on it, it runs in front of the targets that use the walk, and it adds seconds. `tempfile` and `pero-platform` are dependencies of the crate already.

**4. The twenty changes.** Checked by a program: each old text or anchor stands exactly once in its file, no new text stands there yet, and after the change each new text stands once. The numbers agree with the run (`p` + 7 and `p` + 14 questions about an entry for the scans of case 41 of 137, 2`p` + 2 for its lookup). Nothing is promised that the change does not hold. Open: the 21st change (finding 1), and the findings 5, 6 and 7.

**5. The unit tests and the plan.** The stand-in exists: `Staged` in the test module answers a question for the text from a function of the test. Ran: the cases 20 to 30 and 32 written out as tests against the change, all pass, with the numbers of `test-cases.md` (`k` + 1 and `k`; 3 and 2; 3; 16 and 16; 32 and 32; 2 and 1). Case 26 (b) and case 29 (b) need the wider doubles of finding 13. Then 22 wrong rules were seeded into the walk, one at a time:

| Seeded wrong rule | Planned cases that fail |
| --- | --- |
| The merged rule: no question about the entry | 20 to 30 |
| A link without a text ends the attempt at once | 20, 21, 23, 24, 25, 27, 28, 29 |
| A bound of 1 000, for no bound | 25 |
| A bound of 15 | 20, 25 |
| A bound of 17 | 25 |
| A question without a text counts as a link | 20, 27, 28 |
| The questions are counted over the walk and not over the step | 20, 25, 27 |
| A text that came at a later question is not kept | 22, 23, 24, 28 |
| An error of the question about the entry adds the part | 26, 30 |
| Such an error ends the attempt as out of date | 26, 30 |
| The entry is asked about once only | 20, 21, 25 |
| 136 X13 left out for a text that came at a later question | 29 |
| 136 X14 left out at a later question | 29 |
| At the bound, the error `InvalidInput` in place of "out of date" | 25 |
| At the bound, the sixteenth question about the entry left out | 25 |
| The entry is asked about after a question for `/.` | 29 |
| A text that came at a later question is not counted | 20, 27, 28 |
| With a kept text the entry is still asked about | 28 |
| A link without a text at the last part is added and left to the look | 21, 25, 27, 29 |
| `InvalidInput` from the question about the entry adds the part | 30 |
| An entry that is neither file, folder nor link is asked again as a link | none planned; two unit tests of main |
| The end check takes `InvalidInput` for "no change" | **none** (finding 4) |

The plan is tight for K1 to K5. What it misses is the end check (finding 4), the one attempt of case 32 (finding 3), and the test of finding 1.

**6. The run.** One run of `check-macos` on the pushed branch is a sound condition of this task's merge. It is this task's integration run on the one system that shows the fault; it changes no required check, and "push once per task" holds, because a red run sends the task back and a later push is the one more push that `CLAUDE.md` allows. "Merge on the Linux check when no runner comes" is acceptable for a red main: main is red on macOS with or without the merge, the change is held by unit tests on both systems, and the next nightly run on main is the same measurement a day later. The conditions are those of finding 2 and of the findings 10 to 12. Recommendations are below.

**7. 028, 033 and 138.** This task changes one arm of one function in a file that 138 removes. What stays for 028 is section 12, and it is right. `freadlink` on a held link can plausibly give the same `InvalidInput`: by F5 it calls the routine that `readlink` calls, and if N1 is the cause, a handle on a link that a rename removed refuses its text for as long as it is held. Nothing measured that. Iteration 2 of 028 must take: (a) the rule, in its W3: a failed read of the text never proves "no link"; the kind comes from the handle. (b) Its measurement M2, the text by the handle, holds for macOS 27 only. `InvalidInput` from `freadlink` on a handle that is a link by `fstat` leads to a new open by the name, with a bound, and then to "out of date", with no new error variant. (c) A premise target of its own for its three primitives, in front of its other targets. (d) The same run on the runner before its merge. (e) The four lines of this task's premise target from the runner, as facts.

**8. Other readers.** `std::fs::read_link` is called in two places of the product: the walk of this task, and `crates/pero-platform/src/sys/group_proc.rs` for `/proc` on Linux, which is no link that is replaced. No other code of the product takes the kind `InvalidInput` of a question about a path for a fact about the entry. So the reading "`InvalidInput` means no link" lives in `walk_from` alone, and this task changes all of it. The places that let the system follow a link are a second matter. `open_regular` with `Follow` has no caller in the product (a unit test of `links.rs` calls it) and gets the row 031 only if a run shows it, which is right. Task 224 and the wrapper until 125 (task 124) are named and left with a reason. `set_socket_mode` of task 018 refuses a link at the last part and lets the system follow the links above it; it is not named. It and the rest are finding 8: none is in this task, and none needs a row before a run shows a failure.

**9. Assumptions and the person.** None of A1 to A6 contradicts the concept, which says "Linux and macOS only" and names no version, or a design rule. For the person to decide: A1 with points 4 and 2, whether macOS 26 is supported and whether the workflow names it; point 6, `Follow`, only if a run shows it; and the approval of the start of the run (finding 11). A2 to A6 are sound and need no decision; A6 is a choice the person may want to know of. The points 1, 3 and 5 inform.

## Recommendations to the main session

- **`--no-fail-fast`: in `scripts/check.sh` itself, for both systems, and before this task is published.** One script keeps the local run, the Linux check and the macOS run the same. A green run is unchanged. A red run takes about as long as a green one, names every failed target in a list at its end, and still ends with a code that is not zero, because `cargo test` returns 101 when any target failed and the script runs under `set -e`. Under "push once per task" each red round costs an approval, so one run that names everything is worth more on Linux than on macOS. After it is merged, one start of `check-macos` on main shows what else is red on macOS 26 while this task is in work.
- **The condition of merge:** the Linux check green, and one run of `check-macos` on the pushed branch that ran, with `config_link_premise`, `config_links` and `config_open` passed. A run that did not run is started again; when none ran by the time the next nightly run is due, merge on the Linux check, keep the task open on the board, and let the first nightly run that ran decide. A red result after the merge is a new top-priority task.
- **Who starts the run:** either session; the command needs the person's approval. Before the start, no run of the workflow is queued or in progress, and the time is not around 11:00 UTC.

## What was run, and what was not

Ran, on the Mac of the loop (macOS 27.3.1), in a scratch copy under `target/`: the unit tests of `pero-config` against the change, with the planned unit cases 20 to 30 and 32 and three cases of this review written in (116 passed and 7 failed, the seven of section 9; with their counts changed 122 and 1; with the staging of finding 1 all 123); 22 seeded wrong rules, each against all of them; the two programs that check section 8. Read from GitHub: the three runs of `check-macos`.

Not run: anything on macOS 26; the frozen acceptance targets against the change, and anything on Linux, which F7 has for the prototype; the premise target, which does not exist yet; `scripts/check.sh`. No workflow was started.
