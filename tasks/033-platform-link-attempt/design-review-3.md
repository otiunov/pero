Verdict: approved

# 033-platform-link-attempt: design review 3

Reviewed: the difference of design iteration 3 (b104063) to design review 2 (b2839a4) in `spec.md`, `test-cases.md`, `notes.md`, `probe/` (`run/inner7.sh`, `run/outer7.sh`, `out/linux-r7.out`, `out/mac-3.out`) and in the section `## 033-platform-link-attempt` of `docs/open-questions.md`; and, as they stand now, section 5 and section 7 of `spec.md` whole, the rows and paragraphs of M17 to M22, the acceptance cases 1 to 14 and 20 to 26, and the unit cases 43, 49, 60, 61, 65 and 66 with the rows around them. Read against `CLAUDE.md`, `crates/pero-platform/src/sys/mod.rs` (`hold_link`) with its two system files, `crates/pero-platform/src/walk.rs`, `probe/probe-2.diff`, the two workflow files of `.github/workflows/`, and the lines of the run of design review 2. The concept says nothing about symbolic links, so the references are to `CLAUDE.md` and to the specifications that this design stands on.

No P0, P1 or P2 finding is open. Both findings of design review 2 are closed. Iteration 3 took the way that review recommended: a hold is late by the link count of its handle alone. What that costs is stated as a refusal (G4), and this review agrees with the choice. Four P3 findings are for the backlog. One thing that the design left unverified, what a handle gives for a link at rest, was run by this review on the four file systems of the loop.

## The findings of design review 2

1. **P2, the stated rule was not the measured rule: closed.** The condition on what the question about the entry had counted is gone from every statement, and the record no longer keeps a count of a question.
   - *Where the rule is stated:* section 5, “Words” (“Nothing else makes a hold late or keeps it from being late: what the question about the entry had counted is not read”); the paragraph behind the three cases of R2; C2 (“a hold whose handle gave the link count 0 does not hold, whatever else it gave”); K4 (the count of the hold “is the only link count that an attempt reads”); section 2, where the word has the meaning of section 5 “and it has no other”; D6; D19, which is new; A10; section 15, “The probe is not the product”.
   - *Searched for what should be gone.* `spec.md`, `test-cases.md` and the section of `docs/open-questions.md` were searched for the three sentences of the old condition: a hold that is late only when its question had counted above 0, a count of 0 in the question read as a file system that gives no link counts, and a record that keeps the count of a question. They are left in three places of `spec.md` and in one of `docs/open-questions.md`, and each of them tells the history: the row and the paragraph of M21, D19, and A10. No statement of section 5, no case and no entry for the person has them. Where a unit case names what a question had counted, it is to say that nothing depends on it.
   - *The designer’s list in `notes.md`* (“Every place that rests on the rule”) was compared with this reading, place by place. It is complete. What it gives as unchanged is unchanged and is now true of the stated rule: D16, H4, the third paragraph of H5, H7, M16 to M20, the first two limits of section 13, A4 and the entries 1 and 3 for the person.
   - *The probe.* In `probe/probe-2.diff` both places that judge a hold with the count 0 match the count of the handle and never read the count of a question: the arm of the walk (`gone_counts`) and the arm of the end check. So “hold for hold” in section 15 is right for R2 and for C2.
   - *M21 cites the run of design review 2 rightly.* Every number of its paragraph, of D19, of the first limit of section 13, of A10 and of the first entry for the person was compared with the lines of that run: 1 587 and 251 with no rule; 0, 0 and 0 with the rule; 704, 1 531 and 183 with the old condition; all but 2 of 2 418; 54 to 64 and 75 of 100; 0 of 236 207; 3 and 82 pairs with sixteen late holds in a row; none in 1 000 000 and in 500 000.
   - *The unit cases pin it from every side.* A type with the old condition fails case 60 (with a question that counts 0 the first hold must be made again), case 49 (a late hold at the end check is false for a record whose question had counted 0) and case 66, part 2 (sixteen holds and `OutOfDate`, not an answer after one hold). A type that makes a late hold of a held link again fails case 65 and case 66, part 1. A type that never makes a late hold again fails case 60 and case 51. A type that makes one again in the walk of one path fails case 61. The cases 61 and 65 are made with both counts of the question and say that nothing differs.
2. **P3, no case held that the last link of a `TooManyLinks` keeps its record: closed.** Unit case 43 has the two assertions of case 62: a second `entry` of the link makes no hold, and the end check asks the kept paths and is false when the path of the last link gives another number.

## Findings

No P0, P1 or P2 finding.

### P3, for the backlog

1. **P3. V5 has no words for G4 on a runner.** `spec.md`, section 7: the paragraph “A volume whose links count 0 while they are at rest” says that such a failure “is a finding against the limit of section 13, not against the type”; the row of V5 for the Linux check says of any failure in `platform_attempt` that it means “A fault of the type or of the target on Linux” and sends it back to development; and no row says how the failure is told from a fault of the type. `CLAUDE.md`, “Push once per task” (a red check is a finding that goes back to development). Development cannot close a G4 failure: the type would be as specified. Read with “For the roles that follow” below, which names the pattern; or one row in V5 at the next touch of the specification.
2. **P3. No line of a run says what a link at rest counts.** `spec.md`, T7 (the line of the system) and section 15 (“What a link at rest counts on macOS 26 was not asked either”). On a runner G4 is read from which cases fail and where, not from a number. One value more in the line of the system, the link count that `std::fs::symlink_metadata` gives for a new link in the folder of a round, would say it in every run. It is a change of T7 and of a frozen file, so it belongs to the specification review that row 039 needs for the same target, not to step 2a. `CLAUDE.md`, “Tests” (frozen acceptance tests).
3. **P3. On such a file system the refusal of 138 names the wrong cause.** `spec.md`, section 13 (“on such a file system that text names the wrong cause, and the design of 138 may say so”); 137 E4. An operator reads that a link changed where none did, at every scan. It is a refusal and no wrong read. For the design of 138: the sentence for its row is under “For the board”.
4. **P3. Which file systems count 0 for a link at rest is not known beyond the four of the loop.** `spec.md`, section 15, “Other file systems”, and A12. xfs, btrfs, NFS and FUSE mounts were not asked, and neither were the two runners. The first run on each runner says it through the cases 4, 8 and 12. `CLAUDE.md`, “Source of truth” (an assumption is recorded as what it is): it is recorded.

## What this review ran

The design asked what a link at rest counts by name (`stat`; M22) and wrote that no handle was asked in iteration 3. The rule reads the count of a handle. So this review asked a handle, with a scratch program of its own in `target/dr3-033/h0/` of the worktree, which git ignores. The program has no dependency. It opens a link with the flags of `link_open_flags` of `pero-platform` (`O_PATH` and `O_NOFOLLOW` on Linux; `O_SYMLINK`, `O_NONBLOCK` and `O_NOCTTY` on macOS) and asks the handle about itself, as `hold_link` does. Every link has a text that names nothing, so an open that followed a link would have failed, and a handle that is no symbolic link is an error. Nothing moves while a count is asked: each rename has returned before the next question.

One run on the Mac of the loop, macOS 27 on APFS. One container run: `ubuntu:26.04`, the kernel 7.0.12-linuxkit on arm64, an ordinary user, ext4 on the device of the Docker volumes, tmpfs, and the overlayfs of the container.

| Where | A link that was just made: by name, and by a handle | The link that replaced it by a rename: by name, and by a handle | The handle of the first link, asked again after its name went to the second | 100 links at rest, and the same 100 names after each was replaced once: handles with the count 0 |
| --- | --- | --- | --- | --- |
| ext4 | 1 and 1 | 1 and 1 | 0 | 0 of 200 |
| tmpfs | 1 and 1 | 1 and 1 | 0 | 0 of 200 |
| overlayfs | 1 and 1 | 1 and 1 | 0 | 0 of 200 |
| APFS, macOS 27 | 1 and 1 | 1 and 1 | 0 | 0 of 200 |

In every row the question by name and the handle gave one file number, the second link had another number than the first, and no question by name counted 0 either. So on the four file systems of the loop a handle of a link at rest gives the count 1, and a handle of a link that was replaced gives 0: the rule can tell the two apart there, and none of the four is a file system of G4. That agrees with what M22 concludes from the runs of the probe at rest (M19, and the row of APFS in M18).

The lines are in `target/dr3-033/out/`; they are not committed. Nothing of the design’s probe was run again, and no scan was run.

## Rulings on the five points

### 1. Finding 1 of design review 2

**Closed. The stated rule is the measured rule in every place, and the unit cases 49, 60, 61, 65 and 66 pin it.** The reasons are under “The findings of design review 2”. No number of section 2 had to change, and none did: the numbers were always of this rule.

### 2. G4

**A stated refusal is the right answer for the first version, and it is worded as a refusal everywhere. The risk on the two systems that the task is published on is small: none that this review can see on the Linux runner, and not excluded on macOS 26.**

- *Why a refusal is right.* On a file system whose links count 0 at rest the count cannot tell a link at rest from one whose replacement has begun. The only other thing to tell them by is what a question by the name counts, and design review 2 counted that a replacement answers it with 0 as well. So the choice is between a rule that lets the date of a removal through on ext4, which is what the rule is there to stop, and a refusal on a file system that nobody here has seen. D19 weighs the second answer, a switch for each device, and is right to leave it: it would be a second rule that no probe ran.
- *What it reaches.* Only an attempt that already has 40 records and then reads a link of such a file system whose number no held record has. The first 40 links are used whatever they count (R2, cases 1 and 2), and their end check compares the number alone (C2). No record that is not held can be made there, so R3, cases 2 and 3, and the second part of C2 are never reached for such a link. Read against R2, R3, R4, X1, C2, H5, G1 to G3 and K4: nothing contradicts G4, and `walk_path` and `open_walked` are not touched.
- *Never a wrong read.* The attempt answers `OutOfDate`, and an attempt that is out of date gives nothing (C6). G4 (“a named refusal and never a wrong read”), the limit of section 13 (“Nothing wrong is read”), A12, section 8, point 1 for 138 (“The one refusal that needs no change at all”), section 12, point 8, and the fourth sentence of the doc comment say it in the same way. H5 and G1 to G3 name G4 as their one exception. Nobody can read a wrong answer into these words. What can mislead is the text of 137 E4 on such a file system (finding 3).
- *The Linux runner.* `.github/workflows/check.yml` runs the check on the machine of the runner itself, with no container and no `TMPDIR`, so the temporary folder is `/tmp` of its root file system. As far as this review knows, without a check in this session, that is ext4. The main session can read it at no cost before the push: every Linux check of main already writes the line `platform_walk: the system: linux, …; its mount …, type …`. On ext4 a link at rest counts 1 through a handle (this review). That does not depend on the kernel as this review reads Linux, and this is read and not run: a link count of 0 is what marks a file as removed, so a local file system that counted 0 for a link at rest would not keep the link. What could count 0 at rest is a file system that makes its counts up, such as some FUSE mounts.
- *The macOS 26 runner.* Its temporary folder is on APFS. On APFS of macOS 27 a handle of a link at rest counts 1 (this review). Nothing that this review knows makes macOS 26 count otherwise, and nothing of the run of 036 says what it counts: the code of `pero-platform` on main compares a link count only with 1, and no line of that run gives one. So it is not excluded, and the run at publish is the first that asks.
- *What to look at first* when the cases 4, 8, 12 or 13 name `OutOfDate` on a runner, in this order:
  1. *Where each case fails.* G4 is the walk of the first link that the attempt reads after its fortieth record: case 4 in step 4, where `entry(p, "two")` answers `OutOfDate` in the place of `TooManyLinks`; the cases 8 and 13 in their first part at `walk(c/fill/f40)`; case 12 at its forty-first `entry`. A `holds()` that is false after every walk was answered is not G4: it says that the second hold of a link at rest gave another number, text or change date, which is a finding against H5 and M14.
  2. *Which cases pass.* With G4 the cases 1 to 3, 5 to 7, 9 to 11 and 14 pass, and so does unit case 58, because none of them keeps more than 40 links; the swap cases 20 to 24 pass; and the cases 25 and 26 are ended by the watchdog with calls and moves that rise and no answer but out of date, because every call fails at `f40`.
  3. *The line of the system:* the release, and on Linux the type of the file system.
  4. *Whether it is the same in every part and every round.* G4 is: nothing moves in a fixed case.

  That pattern is G4 on that volume. It names an answer, so it is never run again (T4). It is no fault that development can close, because the type is as specified: by the row of V5 for a fixed case, and by the paragraph on such a volume in section 7, there is no merge, and the main session decides between the return to design and a block. Any other pattern is a fault of the type or of the target and goes back to development. The same four cases failing on the Mac of the loop or in the container of row 74 are a fault of the type in every case, because a handle at rest counts 1 there.
- *A cheap check before the push.* It exists and costs nothing more. The cases 4, 8 and 12 pass only where a handle of a link at rest counts above 0, through `hold_link` itself, and so does case 13 where it runs. Row 73 runs them on APFS of macOS 27 and row 74 on ext4 and on tmpfs. overlayfs is one more run of the target in the container of row 74 with `TMPDIR` on the `/tmp` of the container; it is not needed for the publish, because neither runner has its temporary folder there, and this review measured 1 there. Nothing can ask the two runners before the push: no workflow is started before it, and no earlier run wrote a link count.

### 3. Finding 2 of design review 2

**Closed**, as said above.

### 4. Anything new that is wrong

**Nothing at P0, P1 or P2.**

- G4 is new behaviour of the type and is consistent with the statements around it (point 2).
- M22 says rightly what was asked and how: by name, with the conclusion for the handle drawn from the runs of the probe at rest. The conclusion is right (this review).
- The list in section 7 of the fixed cases that read a link after the fortieth is right: 4, 8, 12 and 13, and no other. Case 2 crosses two links again and again and keeps three records.
- Unit case 66 can be written from its row: two devices in the double, three parts, and each expected answer follows from R2, X1 and C2.
- The note on acceptance case 12 is information. No acceptance case changes, and none gets a way around G4, which is right: a case that stepped aside on such a volume would hide the limit.
- The two new scripts of the probe hold no deletion and none of the Docker options that the loop forbids.
- The four P3 findings above are what is left.

### 5. The board, and the person

Under “For the board” and “For the person” below.

## For the board

- **The row of 138 gets one sentence more,** word for word: “From design review 3 of 033: one limit more, which the design of 138 reads in 033 G4, section 12, point 8, and section 13: on a file system whose links have the link count 0 while they are at rest, which none of ext4, tmpfs, overlayfs and APFS is, every scan and every lookup that reads a link there after the fortieth link of its attempt is refused, every time, with the text of 137 E4 although nothing changed; it is a refusal and never a wrong read, the first 40 links are read there as everywhere, and the specification of 138 states the limit and says whether its text or its documents name that cause.”
- **The words of design review 2 for the rows of 138, 225, 222 and 039 stand,** word for word. Iteration 3 changed nothing that they rest on: the rule that it restated is the rule whose numbers they have, and no word of a row names the condition that it took away.
- **The row of 039 gets one sentence more,** behind “without that rule one slow replacement no longer costs two attempts”, word for word: “Where its design lets a late hold be used, the limit of 033 G4 falls there too.” Part, dependency and priority stay.
- **The rows of 225 and 222 get nothing more.** G4 reaches them through what 138 decides.
- **Section 11 of the specification** has the cell of row 039 as iteration 2 left it and says that the words of the review count. That is enough.
- **The run at publish, the nightly runs and case 74:** as the design reviews 1 and 2 say. V5 is read with point 2 of this review for the pattern of G4.

## For the person

**The three entries stand as in the short form of design review 2.** The long form of entry 1 in `docs/open-questions.md` now says what the short form says: its sentence on a kernel from 6.13 on is true of the stated rule, and it has the 1 500 000 pairs of that review beside the 2 000 000 of the design. None of the three has to be answered before development.

**G4 needs no fourth entry.** It is an assumption of the ordinary kind (A12), nothing is to be decided about it before development or before 138, and the one thing that may take it away is row 039, which entry 1 already asks about. Entry 3 of the short form gets one sentence, so that the person has it: “On a file system whose links count 0 while nothing changes, which none of ext4, tmpfs, overlayfs and APFS is, a scan that reads more than 40 links and meets one of that file system after its fortieth is refused every time, with a text that says that a link changed; nothing wrong is read.”

## For the roles that follow

What each role must know from the three design reviews, in one place. The specification is `spec.md` as iteration 3 left it (b104063), with `test-cases.md`.

**The acceptance test author**

- Writes the target `tests/acceptance/tests/platform_attempt/` from `spec.md` and `test-cases.md` alone: the fixed cases 1 to 14 and the swap cases 20 to 26, by T1 to T9. The unit cases 40 to 66 are the developer’s.
- The support of the target is its own, started from copies; no file of `platform_walk` or `config_links` is loaded by `#[path]` or changed (A9, D13). No `cfg(target_os)`, no `unsafe`, no sleep, no clock, no `pero` process.
- What the target freezes: the items of a `Listing` are `Result<OsString, AttemptError>`; `AttemptError` has ten variants, and no test matches it exhaustively (T8); a place belongs to its attempt, so two places of two attempts are not equal and a foreign place is `OtherAttempt` (case 14).
- The swappers are those of T5 and no other: in bursts of 1 001 moves with a rest until two calls more have returned, in the cases 20 to 23, 25 and 26; paced in case 24 alone, where every link of the call is held. Out of date is allowed in every swap case in any number; in case 24 two calls in a row that are out of date fail the case. No case has a paced swapper with a moving link that is not held.
- The cases 13, 25 and 26 ask their volume whether a number comes back, write their line `did not check` where it does, and there count the mix as allowed. The lines `did not run` and `did not check` have the reasons that the rows name, and no other.
- The line of the system is as T7 gives it, word for word; V3 reports it.
- Iteration 3 changed no acceptance case. The note on case 12 is information: on a volume whose links count 0 at rest the cases 4, 8, 12 and 13 fail and name `OutOfDate`, and no case steps aside for it.

**The developer**

- *The rule, as iteration 3 states it.* A hold is late when it gave a link and its text and its handle gave the link count 0, which is `HeldLink::names`. Nothing else is read for it: `src/attempt.rs` never reads the link count that the question about an entry gave, and a record keeps none.
- *Where a late hold is made again:* in the third case of R2 alone, which is a hold with the number of a record that is not held, or of a new link when the attempt already has 40 records. It counts among the 16, and nothing of its answer is used. In the cases 1 and 2 of R2, the number of a held record and a new link while the attempt has fewer than 40 records, a late hold is used as it is. The fortieth record is held, and the forty-first is not (unit case 65).
- *The end check:* a held record by `symlink_metadata`, the number alone; a record that is not held by one new hold, which holds only with the number, the text and the change date of the record and when it is not late. Nothing is asked twice.
- *028 L2* is judged for every hold that is used, a late one included, and for no hold that is made again.
- *Records of refused links:* the link of a `ForeignLink` and the last link of a `TooManyLinks` keep their records; an `UnreadableLink` and a `NoFollowMount` leave none (X3; unit cases 43, 62 and 63).
- *The order of Q5:* the state, then the place, then the checks that ask nothing, then the questions. The mark of an attempt is the one `static` of the module, an `AtomicU64`; there is no cache.
- *The two `#[must_use]` attributes* have the texts of section 4. The doc comment of `WalkAttempt` has four sentences on the limits, G4 among them.
- *K1 to K5:* `src/attempt.rs` has none of the texts `unsafe`, `target_os` and `libc::`. `src/sys/mod.rs` changes in one place, two fields of `HeldLink` from the answer that `hold_link` already has. No manifest changes. `walk_path` and `open_walked` answer as before (unit case 61), the unit cases of 028 and 036 keep their names and assertions, and the frozen target `platform_walk` passes unchanged.
- *Bounds:* at most 41 descriptors for links (B1); a record keeps its text at the length of the text (B2; unit case 59).
- The unit cases 40 to 66 are written as their rows say. Case 66 holds G4 through the double; no real file system of the loop can stage it.
- Nothing under `tests/acceptance/` is edited.

**The code reviewer**

- The rows 70, 71 and 72 of `test-cases.md` are the points of the review.
- *For the rule:* search `src/attempt.rs` for any read of the link count of a question; check the border between the fortieth and the forty-first record; check that unit case 60 has its part with a question that counts 0 and expects the second hold as the answer, that case 49 makes its late hold for both kinds of record and expects false for both, that case 66 has its three parts, and that case 43 has the two assertions on the record of the last link.
- *For the order:* 028 L2 before R3 and R4 and for used holds only; R4 before 028 L6 and L7.
- The numbers of section 2 are of a probe, not of the product. The swap cases run the type for the first time, so their lines are read, not only their verdict.
- Nothing of the second or third wave, no new dependency, and the five public types are `Send` (unit case 57).

**The integration tester**

- *Row 73:* `scripts/check.sh` on the Mac, then the target `platform_attempt` 20 times with `--nocapture`; on the Mac of the loop no line `did not run` for the cases 9, 10, 13, 22, 23 and 26 and no line `did not check` for 13, 25 and 26. The lines of the swap cases go into `integration-N.md`.
- *Row 74* is a condition of publishing: in a container of `ubuntu:26.04`, as an ordinary user, without a privilege and without a `mount`, the unit tests of `pero-platform` and the targets `platform_attempt` and `platform_walk`, once with `TMPDIR` on ext4 and once on tmpfs. The volume is named twice, `-v pero-linux-ext4:/e -v pero-linux-ext4:/e2`, with `TMPDIR` below `/e`; with one `-v` the cases 10, 13, 23 and 26 write `did not run` and the condition is not met. Every volume of the loop lies on one ext4 device that other sessions load; no case can fail by that load.
- *Row 75:* the branch changes only files below `tests/acceptance/tests/platform_attempt/` in `tests/acceptance/`.
- *G4:* the cases 4, 8, 12 and 13 are the check, through a handle, that a link at rest counts above 0 on the volume of the run. This review measured 1 on APFS, ext4, tmpfs and overlayfs, so one of these cases naming `OutOfDate` in a tree at rest on the Mac or in the container is a fault of the type, and the report says at which link the case failed.
- A count of the mix above 0 in the cases 25 and 26 on ext4 fails nothing and is reported as news for the first limit of section 13; a count of 0 is not “the limit is empty on that kernel”.
- A failure that names an answer is never run again (T4). A case that the watchdog ended with numbers that still rose may be a machine too slow, and its numbers say so.

**The publish session**

- Does what `CLAUDE.md`, “Push once per task”, gives it, and one job more, in the words of the main session: one run of `check-macos` for the pushed branch, by V1 to V6.
- *V2:* when a run counts; no start between 10:30 and 12:00 UTC or while another run of the workflow is not completed; at most three starts; neither `gh run rerun` nor `gh run cancel`; a run that ran is never started again.
- *V3, what is reported:* from the macOS run the conclusion of the step, the image and the release, the seven lines of the swap cases word for word, every line `did not run` and `did not check`, the `test result` lines of `platform_attempt` and `platform_walk`, and every failed target or unit test of `pero-platform` with the lines that name an answer. From the Linux check of the pull request: the line of the system, the lines of the cases 25 and 26, and every line `did not run` and `did not check` of the cases 13, 25 and 26.
- *V4 and V5* say when the task is merged and what follows each outcome. No count is a condition.
- *G4 on a runner:* when the cases 4, 8, 12 or 13 name `OutOfDate`, the report says for each at which step it failed, which other cases passed, how the cases 25 and 26 ended, and the line of the system; point 2 of the rulings of this review has the pattern. It names an answer and is not run again.

**The main session**

- The recipe for row 74 names the volume `pero-linux-ext4` twice.
- The seven lines of V3 and the release go to the board, and the line of case 25 from the Linux check with the kernel of the runner and the words of V3.
- The type reaches the daemon only with 138; a merge on the Linux check alone, by V4, keeps the task open on the board until a run on macOS has shown the target.
- The file system of the temporary folder on the Linux runner can be read, before the push, from the line of the system that `platform_walk` writes in any earlier Linux check.

## Not verified

- What a link at rest counts on macOS 26, on the Linux runner, on a kernel other than 7.0.12, and on xfs, btrfs, NFS or FUSE mounts. The file system of the temporary folder on the Linux runner was not checked in this session.
- That a local Linux file system cannot count 0 for a link at rest is read from what this review knows of Linux and was not traced.
- No file system whose links count 0 at rest was at hand: G4 is held by unit case 66 and was shown by no run, of the design or of a review.
- M21 was not run again; its numbers were compared with the lines of design review 2. No scan was run by this review, and the probe of the design was not run again.
- No product code exists, no case is written out as a test, and nothing of the type ran on macOS 26. What the design reviews 1 and 2 list as not verified stands.

## What this review left

- In the worktree, below `target/`, which git ignores: `target/dr3-033/diff/` (three files), `target/dr3-033/h0/` (the scratch program: a manifest, a lock file, a configuration file of cargo and one source file; its build folder was removed with `cargo clean`), `target/dr3-033/linux/` (two scripts), `target/dr3-033/out/` (two files) and `target/dr3-033/rest/r1` with 101 symbolic links. What the design reviews 1 and 2 left in `target/dr1-033/` and `target/dr2-033/` is still there.
- In the Docker volume `pero-linux-ext4`: the folder `dr3-033/r1` with 101 symbolic links; the folders `dr1-033` and `dr2-033` of the earlier reviews are still there. In `pero-linux-target-137` the folder `u033r` is empty after `cargo clean`. No container is left, and no volume was made.
