Verdict: approved

# 136-config-open: design review 2

Reviewed: the change from design 1 to design 2 (`git diff b75d43d 527ef4b`) in `spec.md`, `test-cases.md`, `notes.md` (“Design 2”), `amendments.diff`, `probe/` and the section `## 136-config-open` of `docs/open-questions.md`, at the head 527ef4b of `task/136-config-open`. The branch changes nothing under `crates/` or `tests/`, and it still merges cleanly with main, which is 6f11752 now; main has changed none of the ten documents of sections 7 and 8 since the branch point.

In short. All eighteen findings of review 1 are resolved. The P0 is closed in the way review 1 asked for, and I could not break the final shape with a program of my own: 68 000 000 calls on Linux and 1 800 000 on macOS gave no file but the two right ones, in every spelling of the second crossing that I could think of but one, and that one is the limit that review 1 itself named. No P0, P1 or P2 is open. Five P3 findings go to the backlog. Two of them carry a ruling that the main session needs for the board: what `028-platform-link-walk` must do and may not leave open, and that 300 waits for 125 and 138. The decision of the person of 2026-12-30 is not reopened by anything below.

Numbers without a source are mine; “What I ran” at the end has the systems. “The final shape” is my own program in C with X12, X13 and X14 as the specification has them; it shares no code with the probe of the design.

## The findings of review 1

| # | Level | State |
| --- | --- | --- |
| 1 | P0 | Closed. X12, G3, D18; cases 20, 21 and 48. Section “1.” below has the proof and the runs |
| 2 | P2 | Closed. (a) X14, D20, G2 (4), item 7 of the words for 232 and 302, case 17. (b) X13, D19, G2 (3), item 6 of those words, cases 16 and 47. G2 is one list of eight and section 14 points to it |
| 3 | P2 | Closed. Case 18, the exception in unit case 41, G2 (8). My fixed paths agree: the closed folder with a `/` is the only row beside the circle that differs, on ext4, tmpfs and APFS |
| 4 | P2 | Closed. Cases 22 and 23, unit case 49, the fourth point of T5 |
| 5 | P3 | Done. The swap cases take turns (T4, D16, the convention); T6 gives its rates for a case that runs alone; case 63 asks for ext4 and at least 2 processors |
| 6 | P3 | Done. G6 and item 3 of the words for 232 and 302. I tried the command for macOS, which nobody had run: `mv -h` puts the new link in the place of the old one (the link has the file number of the spare name afterwards), and a plain `mv` moves it into the folder behind the link |
| 7 | P3 | Done. Item 3 of the note for 222 and 210: the rule of the two scans stays after 137 |
| 8 | P3 | Done. The last point of T5; D4 is out of the checks of the cases 30 and 35 and is held by the cases 52 and 64 |
| 9 | P3 | Done. The third point of T5 and the two rows of T6 for a look whose error is dropped or returned |
| 10 | P3 | Done. The second row of the table in section 4; the new rows of unit case 43 |
| 11 | P3 | Done. G5 names the second refusal. I saw both without a pause: 107 and 37 times in 2 000 000 calls |
| 12 | P3 | Done. Case 70 takes no line with `did not run` or `did not check` |
| 13 | P3 | Done. The second limit of section 14 says which order of the two renames it takes |
| 14 | P3 | Done. 8.3 (h) for A9 of 026 and the new 8.6 |
| 15 | P3 | Done. Item 3 of the note for 200 |
| 16 | P3 | Done. The model script of case 63 makes a folder of the task on the volume and removes it itself |
| 17 | P3 | Done. The probe folder is a record: one program, the scripts of its Linux runs and the output; no lock file, no build, no path of this machine. `cargo metadata` lists 15 packages and none below `tasks/` |
| 18 | P3 | Done. D2 and section 12: the walk moves with 028, and 125 and 138 follow |

## Findings

All are P3 and none blocks.

**1. P3. The limit “one link under two walked paths” is real on the usual volume of macOS, the design did not run it, and it can be closed for less than D18 says.**
Specification D18 (the third rejected alternative: “Two questions more for every part of every path”), X12, G3, the third limit of section 14, section 16 (“were not run”). Concept, “Secrets”; the decision of the person.

I ran it. Layout of finding 1 of review 1, with the second crossing spelled `CUR` where the link is `cur`, on APFS, which ignores case:

| Reader | Swapper | Calls | A third file as `Ok` |
| --- | --- | --- | --- |
| The final shape (X12 by the bytes of the walked path) | paced | 200 000 and 400 000 | 2 057 and 5 944 |
| the same | not paced | 200 000 | 15 489 |
| The system itself (`open`, links followed) | paced | 200 000 | 3 123 |
| The final shape, and a link that the system gives under a walked path that is not kept is asked for its device and file number, with every kept link; the same numbers take the kept text | paced and not paced | 400 000 each | 0 |

So about one call in a hundred is wrong in that layout, as often as without X12. It is not a P0 that stays open, for four reasons. Review 1 named exactly this remainder as the limit that section 14 may state, and G3 now promises nothing for it. It takes the layout of finding 1 and one condition more that is a fault of the operator’s own files: one folder or one link written in two spellings. The system gives the same answer, more often, to every other program that reads that path. And nobody gains by it: who can build the layout writes the release folders. For one rename of a real deploy it also takes a different text of the inner link in the two releases, a file at the mixed path, and a read that stands between its two questions in that microsecond.

What is inexact in the texts: the price in D18. The question is needed only for a link whose text the system gave while other texts are kept, so a path with one link pays nothing, and a path with k kept links pays 1 + k questions for the next link; with one rename it is closed, whichever of the questions the rename falls between. Section 14 says “it takes a link text that spells a part of its own path otherwise”; a configured path that is spelled otherwise than a link text does it too. And macOS has a third way to two walked paths that is not named: the data volume, where `/System/Volumes/Data/Users/…` and `/Users/…` are one entry with one device and file number and no symbolic link on either path (I checked the numbers; I ran no swap on it).

What resolves it: the scope of 028 takes “one link is known by its device and file number” (ruling in “6.” below); its design has a handle for it. Until then the limit stands as written, with the numbers above in the place of “not run”.

**2. P3. `nosymfollow` (D21) is acceptable as a limit of 136 and not of an assembled daemon, and two texts say less than that.**
Specification D21, G2 (5), A16, section 12 (the row of 028: “its design decides each”), section 13 (item 8 of the words for 232 and 302: “until 028 is merged”), point 10 for the person. `CLAUDE.md`, “Platform module”; the ruling of the main session that D19 quotes (“the walk must not give a file that the system’s own rules refuse”).

“3.” below says why 136 need not wait. Two things follow for the texts. For 028 the option is not one of the things its design may decide against: by the ruling that D19 quotes it has to be honoured. And the two reads honour it only when `pero-config` calls the walk of `pero-platform`, which is 138 and not 028; so item 8 and A16 should read “until 138 is merged”.

What resolves it: the board rows of 028 and 138 say so, and 300 waits for 138 (ruling in “6.”). Nobody ran the option: Docker refuses it for a tmpfs of a container, and an ordinary user may not open a namespace of its own in the container.

**3. P3. No test that runs holds the wiring of X13.**
Specification X13, T9, section 4 (the shape asked for the unit tests); test cases 16, 47 and 52. `CLAUDE.md`, “Tests”.

Case 47 holds the decision and the question “at the last part” as two functions of built values, and case 16 holds that an own link is followed. A walk that never asks the folder and the link, or that asks the wrong folder, passes all of them; only the reading of case 52 stands against it. T9 is right that an ordinary user can make no link of another user. But the walk already takes its question for the text of a link as a function that a test replaces (case 48). If the question for the mode and the owner is taken the same way, a unit case can stage a link of the user 1002 in a folder of the mode `0o1777` of the user 0 and hold three things by a run: the refusal with the text of section 4, no question for a link above the file, and the refusal for a kept text.

What resolves it: the developer may shape the private module so and add the unit case without a change of the design (section 4 allows another shape); code review 1 should look for it.

**4. P3. X3 and X8 can be read in two ways when a question of X13 fails with `NotFound`.**
Specification X3 (“X13 is applied when the link is at the last part; the count goes up by 1”), X8 (“after its walk had read at least one link”), section 4 (“the number of link texts it read or used again”); unit case 43.

By X3 the count goes up after X13. A walk that fails in X13 for the first link of a path has read one link and has the number 0. X8 speaks of links that were read, case 43 of a number of links. The two differ only for a link at the last part in a sticky folder that is removed between the two questions, which no rename does.

What resolves it: one sentence in X8, or the count goes up before X13 asks.

**5. P3. A walk that knows a link by its name alone passes every case.**
Specification X12 (“the bytes of the walked path with the part added”); test cases 20, 21, 48 and 52.

In every layout the link that is met again is the same link. No case has two links of one name in two folders on one path, so a key that is only the last part is held by the reading of case 52 alone. One more part of unit case 48 would hold it: `link(<c>/a/x, "../b/x")`, `link(<c>/b/x, "f")`, and the walk of `<c>/a/x` gives `<c>/b/f` with the number 2.

## The six questions of the main session

### 1. Finding 1 as closed

*The proof.* The walked path holds no link and no empty part, no `.` and no `..`: X1 drops the first two, and X4 takes the last part away for a `..` after asking that the walked path is a folder. So every way to come to one entry gives the same bytes, as long as no name of the path has two spellings: a doubled `/`, a `.` part, a `..` that leads back, a detour through another folder and back, a second link whose text is `.` or the absolute path of the folder. An attempt therefore asks the system once for one link, the text is the old or the new one, whole, and every later question of the attempt names a path without a link, which the fault of Linux does not reach. A text that is used again counts, so a circle still ends at 40. The second attempt starts with nothing kept, which is right: it is made to see the path as it is now.

*The runs.* Second crossing spelled `../cur`, `..//cur/.`, `../pad/../cur`, `../alias/cur` with `alias -> .`, `../alias2/cur` with an absolute `alias2`, the asked path as `t//./cur/./s`, and `../pad/up/t/cur` with `pad/up -> ../..`; relative and absolute texts; with and without a pause. The final shape gave only the two files in 30 000 000 calls on Linux (22 000 000 on ext4, 6 000 000 on tmpfs, 2 000 000 on overlayfs) and in 1 800 000 on macOS. The walk of design 1 beside it: 25 841 third files in 2 000 000 calls on ext4, 658 472 on tmpfs, 2 679 in 200 000 on macOS. Where the link is crossed once, as in review 1: only the two files in 28 000 000 calls more, 8 000 000 of them with the link in a sticky folder, and in 4 000 000 of those the link is the last part, so that X13 asks both its questions about the link that is being replaced; in the same run the system itself gave the decoy 61 times in 4 000 000 calls and a folder 64 times in 4 000 000.

*What remains, and how often.*

- Two different links that are both replaced within one read, the outer one first (the second limit of section 14). Not run by anybody. It is inherent in every reader that does not see the path at one moment, the system included, and it is outside the one link that the decision of the person names: two commands of a deploy lie milliseconds apart, and a read takes 4 to 7 µs on Linux and about 27 µs on macOS (M35 of the design for the second number). Acceptable as a limit.
- One link under two walked paths (the third limit). Finding 1 above: about 1 in 100 calls in the staged layout on APFS, not on a Linux volume that keeps case. Acceptable as a limit of 136; 028 closes it.
- A folder that gives way to a link which is replaced again (the first limit) takes a change that no rename makes.
- Two moves of the file itself within one call give one of the two refusals of G5: 144 in 2 000 000 calls without a pause, none with it.
- Two replacements with a removal within one read give `NotFound` (M17 of the design; not run again).

I found no way to a wrong file beside these. Neither limit is a P0 that stays open.

### 2. X13

*On Linux, with `fs.protected_symlinks` at 1.* 52 paths with links of a second user, on tmpfs and on ext4, each given to the system, to the final shape and to the walk of design 1: the link in a folder of the mode `1777` of the user 0 as the last part, with `/`, `//`, `/.` and `/./` behind it, as a folder above a file, at the end and in the middle of the text of a link of the reader, with a `/` at the end of the path, of the text and of both, in a chain, reached a second time through a kept text; and the same link in a folder of the mode `0777`, of the mode `1775`, in a sticky folder of the second user and in a sticky folder of the reader.

| | Of 104 |
| --- | --- |
| The system and the final shape give the same | 94 |
| Both refuse, with another kind (`/.` behind the link: the system takes the link for a folder above, follows it and says “a folder”; the walk refuses the link) | 10 |
| The final shape reads where the system refuses | 0 |
| The final shape refuses where the system reads | 0 |

In 50 of them the system said `PermissionDenied` and the final shape the refusal of X13; the walk of design 1 gave the file in 20 of those. So “at the last part, where no part but folder marks follows” is what the system does, and G2 (3) names the one corner. It agrees with the source of Linux as I know it (`may_follow_link` in `fs/namei.c`), where the rule is asked for a trailing link only, and again for the last part of the text of a trailing link; I did not read the source of the kernel 7.0.12 itself. The gap between the two questions of X13 needs a hard link to a link of another user: the system refused that to the second user, on both file systems.

*With the setting at 0, and on macOS.* Neither could be run: the setting cannot be changed in the container, and the Mac has no second user. By X13 the walk refuses there where `cat` reads. That is a change against the reads of 132 and 134 as merged, and it is P3 at most, with nothing to resolve: it is named (G2 (3), item 6 of the words), it refuses and never gives a file, and it reaches only a path whose last part is a link of another user in a folder like `/tmp`, which item 2 of the same words forbids anyway. Neither the concept nor the decision of the person promises such a path; the `current` link of a deploy stands above the file, where X13 asks nothing. One rule on both systems is the right choice.

### 3. X14 and D21

*X14.* On the Mac a link of the mode `000` at the last part and above the file: the system gave the file, the final shape the error of X14, the walk of design 1 a bare `PermissionDenied`. Acceptable as a named limit of the first version: it is a refusal, the error names the link, one command is the way out, and only macOS has it. P3 at most, nothing to resolve.

*D21.* A named limit is acceptable for the merge of 136, and 136 does not wait. It must not be in an assembled daemon. Why this is not the case of X13, which the walk had to keep at once:

- The rule of X13 costs two questions of `std` in this crate. The option of a mount cannot be asked with `std`; the question is a foreign call, which `CLAUDE.md` puts into `pero-platform`, and reading `/proc/self/mountinfo` instead would put a difference between the systems into the wrong crate.
- `fs.protected_symlinks` is set by every usual distribution and guards folders that every system has. `nosymfollow` is chosen for one mount by an operator, exists since Linux 5.10 and is rare.
- What waiting costs: 136 would stand behind 018 and one more task of `pero-platform`, and 137, 222 and 210 behind it, while the reads on main keep the fault that returns another file on ext4. No daemon is assembled before 300.

And why it is not the case of X14, which may stay: X14 fails closed and says so; D21 fails open and shows nothing. So the limit is one of main between two merges, not one of a release: 028 honours the option, 138 brings that into the two reads, and 300 waits for 138 (finding 2, and “6.”).

### 4. Beyond the findings; the documents

The table above has the findings 3 to 18. What the change holds beyond them:

- *No decision is reversed.* D2 keeps the walk in `pero-config` for this task, as review 1 ruled.
- *Behaviour that no finding asked for in this form.* X13 on both systems and whatever the setting is, where finding 2 offered “as the system does” (point 11; right). X14 as a built error that names the link by its walked path, the one exception of D12, where finding 2 asked only for words (an improvement; a path is no secret). A link is at the last part also with more than one folder mark behind it (measured, M32 and my rows with `//`). The second thing in the tests that depends on the system, `chmod -h` in case 17, with the expectation taken from the test’s own `read_link` (right).
- *No case of kind A changed what it expects.* The cases 1 to 15 are as they were. 30 and 35 lost D4 in the column of checks, and the pause of 32 moved into the convention with the same words. The new cases of kind A are 16, 17, 18 and 20 to 23.
- *`amendments.diff`.* 58 changes in ten files, 35 of section 7 and 23 of section 8. Each old text stands exactly once in its file, also after the changes before it; `git apply --check --unidiff-zero` passes; the files made from the old and new texts of the two sections and the files made by the patch are the same. The patch names only `spec.md` and `test-cases.md` of 132, 133, 134, 135 and 026: nothing frozen, nothing under `tests/` or `crates/`. The four new changes (7.5 (i), 8.3 (k), 8.6 (a) and (b)) and the twelve reworded ones (7.1 (e), (k), (m); 7.5 (a), (d), (f), (g), (h); 8.3 (a), (h), (i), (j)) say what the design does and no more.
- *`docs/open-questions.md`.* The change of design 2 lies inside the section of 136: A13 to A16, three entries for the person, and marked sentences “Design 2”. No word of another section moved.

### 5. The tests

- *20 and 21* fail on the walk of design 1, which is a build without the kept texts, by number and in practice for certain: one call in 77 was wrong on ext4 with a pause, one in three on tmpfs, one in 75 on macOS, and the cases run without a pause, where review 1 had one in four on ext4; a case makes 400 000 calls on Linux and 40 000 on macOS and ends at the first wrong one. They also fail on a read that lets the system follow the path as given, on every file system. *48* fails for certain.
- *22 and 23* pass on the walk of design 1, and rightly: its look, its open step and its second attempt were right. They hold the three faults that no case reached (finding 4). Without the second attempt 109 535 of 2 000 000 calls ended as out of date on ext4, with the pause of the cases; the final shape gave only the two files in 8 000 000 calls with the pause and made its second attempt 115 662 times.
- *The swap-test rule holds.* A failure names an answer and is never run again (T4). A case that cannot run fails; the one that ends as passed, the pipe case with a witness, writes `did not run` directly to standard error, and the cases 63 and 70 refuse a run with such a line. One line of numbers for each case, with one write. Every allowed answer may come on both systems, so no case needs a list by system. The lock is taken also when a failed case left it poisoned, so one failure does not turn into thirteen.
- *Case 63.* With the turns a case runs alone, which is the condition under which review 1 saw the fault on 4 processors (42 in 8 000 000) and on 12; the floor of 2 processors is the right one. A folder of the task on the volume is needed: during my run the volume held the folders of two other sessions. The recommendation of ten runs in a container before the push stands.

### 6. The new tasks

- *137* is as review 1 confirmed it.
- *028* runs after 018 and after the merge of 136. Its scope as section 12 has it, with three rulings: it honours `nosymfollow` (finding 2); it knows one link by its device and file number, so that the third limit of section 14 goes (finding 1); the text and the owner of a link come from one handle. Whether it follows a link on macOS that may not be read is for its design.
- *124 and 125 stay two tasks.* The four reasons of section 12 hold. The one that decides: 124 repairs a write that can leave the data root and waits for nothing now (123 is merged since the design was written), and as one task with 125 it would wait for 018 and 028.
- *138* stays a task of its own unless 028 is merged before 137 is designed, which the order of the board does not make likely.
- *Ruling: 300 waits for 125 and 138.* Three reasons. A working directory inside a source is the same promise as the two reads, and a step that starts in another folder runs code that nobody deployed. The two reads honour `nosymfollow` only from 138 on. And the first binary should hold one walk. The price is small: 300 waits for 018, 136, 222 and through it 137 already, and for more than ten other tasks; what is added is 028 and then 125 and 138 side by side, in two crates. Should the main session need the assembly earlier, the items 8 and 9 of the words for the operator stand in the README of the first version; I do not recommend it.

## The eleven points for the person

1. *Met for the two reads; for a source as a whole with 137 and 125.* Agreed, and 138 belongs to the list for the reason of point 10.
2. *An apps root behind a `current` link.* Yes, as review 1 leaned: 137 and 125 serve it with the same code.
3. *The owner check.* Closed; it stays.
4. *The look in front of the open.* Closed as designed; the cases 8, 15, 22, 23, 44 and 49 hold it.
5. *The defect of the kernel.* Seen again with my program: the decoy 61 times and a folder 64 times in 4 000 000 calls each on ext4. Worth a report; I did not look it up either.
6. *`ln -sfn`.* The command of two steps is enough. Its form for macOS works, by the result of one try.
7. *The data root keeps the condition.* Agreed.
8. *The file sharing of the container tool.* It touches tests only, and not case 63.
9. *A link on macOS that may not be read is refused.* Enough for the first version: a refusal with the name of the link and a way out of one command.
10. *`nosymfollow`.* 136 does not wait. The limit must be gone before the assembly: 028, 138, and 300 waits.
11. *One rule for a link of another user in a folder like `/tmp`.* One rule on both systems is right. On Linux it is the rule of the system, in 104 comparisons.

## What I ran

**Linux**, one container (`pero-linux-136r-3`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit on arm64, 12 processors), two ordinary users, `fs.protected_symlinks` and `fs.protected_hardlinks` both 1; ext4 in a folder of my own on the volume, tmpfs, and the overlayfs of the container. Exit 0.

| What | File system | Calls | Result |
| --- | --- | --- | --- |
| X13: 52 paths, three readers | tmpfs, ext4 | one each | 94 of 104 the same, 10 refusals of another kind, none read against the system |
| A hard link of the second user to a link of the first in the sticky folder | tmpfs, ext4 | one each | Refused by the system |
| Fixed paths, the system against the final shape | ext4, tmpfs | 92 each | 4 differ on each: the circle (2), the closed folder with `/` (2) |
| Twice, the final shape, seven spellings, with and without a pause | ext4; tmpfs; overlayfs | 22 000 000; 6 000 000; 2 000 000 | Only the two files |
| Twice, the walk of design 1 | ext4; tmpfs | 2 000 000 each | 25 841 and 658 472 third files |
| The link above the file, the system | ext4 | 4 000 000 | 61 times the decoy |
| the same, the final shape, also absolute and in a sticky folder | ext4; tmpfs | 16 000 000; 2 000 000 | Only the two files |
| The link at the last part, the system | ext4 | 4 000 000 | 64 times a folder |
| the same, the final shape, also in a sticky folder | ext4 | 8 000 000 | Only the two files |
| The old target removed at once, the final shape | ext4 | 2 000 000 | Only the two files; 1 168 second attempts |
| A file and a link in turn, the final shape, with a pause | ext4; tmpfs | 6 000 000; 2 000 000 | Only the two files; 115 662 second attempts |
| the same without a pause | ext4 | 2 000 000 | The two files, and the two refusals of G5: 107 and 37 |
| the same without the second attempt, with a pause | ext4 | 2 000 000 | 109 535 times out of date |

The final shape made 68 000 000 calls there and gave no file but the two right ones. A call took 4.1 to 6.7 µs, against 1.5 µs for the open of the system.

**macOS** 27.3.1 on arm64, APFS, an ordinary user; 200 000 calls a line unless said.

- Twice, the final shape, the seven spellings, absolute texts, without a pause: 1 800 000 calls, only the two files. The walk of design 1: 2 679 third files.
- Twice with the second crossing in another case: the table of finding 1.
- A file and a link in turn, with a pause, in a sticky folder, and without a pause; the link above and at the last part in a sticky folder: only the two files.
- Fixed paths: 88, of which 4 differ, the same four as on Linux.
- X14: a link of the mode `000`, at the last part and above.
- `mv -h`, and the device and file number of one link under `/Users/…` and under `/System/Volumes/Data/Users/…`.

**The documents**: every old text of the sections 7 and 8 against its file, the patch, the two trees, and a merge of the branch with main 6f11752 in memory.

## What I did not run

- X13 with `fs.protected_symlinks` at 0, and its refusal on macOS.
- A mount with `nosymfollow`.
- Two different links replaced within one read; a swap under the two paths of the data volume of macOS.
- The probe of the design: I read its output and ran my own program instead.
- Anything as the user 0; xfs, btrfs and network file systems; the runner of the pull request check.
- `ln` and `mv` on Linux, which review 1 traced.
- The cases themselves: no test and no implementation exists yet.

## Leftovers

- Scratch below `target/dr2-136/` in the worktree, which git ignores: my program and its build for the Mac, the script and the output of the Linux run, the layout folders of the Mac runs, the two trees of the document check and the diffs. `target/dr1-136/` of review 1 is still there; in it I gave one link of the mode `000` its read bits back. Nothing was removed.
- Docker: no container of mine is left, I made no volume and pulled no image. On `pero-linux-ext4` the run emptied and removed its own folder `/e/dr136r`; the folders of two other sessions there were not touched.
