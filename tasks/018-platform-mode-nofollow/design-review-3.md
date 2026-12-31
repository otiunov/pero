Verdict: approved

# 018-platform-mode-nofollow: design review 3

Reviewed: `spec.md`, `test-cases.md` and `notes.md` at ad9d0ad, the diff `fa42f07..ad9d0ad`, and the section `## 018-platform-mode-nofollow` of `docs/open-questions.md` (PM1 to PM14). Against: `design-review-2.md`, `CLAUDE.md`, `docs/concept.md` (“API and MCP”, “Layout on disk and configuration”, “Platforms”), 140 (section 14, and F19 and F22 of its design review 2), `tests/acceptance/src/wait.rs`, `scripts/check.sh` and the two workflows. The prototype of design 3 under `target/design3-018/` was read and copied, and not changed. This is the third and last design review that the process allows.

In short. Finding A is closed: no text of the task says any more that the place of the socket closes what stays open on macOS, the condition is stated for the path that the calls use, and what is a measurement is called one. The findings B to H are taken. The new frozen material holds in everything I could run: the function as specified passed 140 runs on Linux, with 12, 4, 2 and 1 processors, and 97 runs on macOS, alone, four at once, on the efficiency cores and beside busy loops; no answer that a case refuses ever came, and the file `v` was never changed, in 168 143 006 calls of the three swap cases on Linux and 93 466 235 on macOS. The swap cases also passed on HFS+. No P0, P1 or P2 finding is open. Six P3 findings are for the backlog, the acceptance test author and the main session.

## The findings of design review 2

| # | Level | State |
| --- | --- | --- |
| A | P2 | **Closed.** Part 1: the condition counts every entry that the system passes when it resolves the socket path as it is configured, the folders that hold a symbolic link included, and the bind is made at the path that was checked (section 6, “The condition”). Part 2: the table of section 6 says for each system what a place that is closed in fact gives and what it does not. On macOS “nothing but the socket gets the mode” is a measurement everywhere; the specification claims more only for a socket on an APFS volume, and there it names the one measured and undocumented fact that the claim rests on; on another volume it claims the measurement and no more. What 300 does there is PM14, a question for the person, and the task builds nothing for either answer. PM13 names the statements that rest on the unchecked facts. The old sentences are gone from every place I had named (sections 6, 13 and 14, W5 with case 39, PM12) and from the others: point 1 below |
| B | P3 | Taken: section 6, “What such a reading cannot see”; the paragraph for 300; PM13; section 16 |
| C | P3 | Taken: E6 and L-4 give both orders with their numbers and say what follows for a bind on HFS+. My runs on HFS+ agree with the rare order: 2 549 such answers in 9 253 508 calls of the cases 23 and 24 |
| D | P3 | Taken: the end of section 2.4 says the two things that are not known and cites the runs |
| E | P3 | **Closed**, and checked. With the fault seeded (a change by the path when the change by number found nothing), case 50 failed in 10 of 10 runs, always in the first round, between call 85 and call 1 243, by the mode of `v` after an `Ok`; no other case and no unit case failed. With `AT_SYMLINK_NOFOLLOW` left out, every acceptance case passed in 3 of 3 runs and the unit case 51 failed in 3 of 3. On Linux, a function that judges the handle and changes the path failed the cases 23, 24 and 50 in 6 of 6 runs, on ext4 and on tmpfs, in the first round, between call 5 and call 693 |
| F | P3 | **Closed**, and checked. “Not found” for nine of ten calls that saw a socket: the swap cases passed, with 20 327 to 22 380 such answers in the line of case 23 and 94 585 to 104 305 in that of case 24, and seven or eight of the cases 3 to 9 and 26 failed. A second look that answers “not found” when the name has gone: every acceptance case and every unit case passed in 3 of 3 runs, with 79 to 90 and 58 to 65 such answers in the two lines, so the bound of case 46 is the only thing that fails it. With the function as specified the two lines showed 0 in 194 of 194 lines |
| G | P3 | Taken: E5, L-2, section 13 and both paragraphs for the board name the remedy |
| H | P3 | Taken: T11 and the last rule of the convention name the counts that a round waits for |

## Findings

### P0

None.

### P1

None.

### P2

None.

### P3, for the backlog

**I. One phrase of the paragraph for 300** (section 6, “What 300 and 232 must hold”; the first row of the table above it; 140, F19 of its design review 2). “On macOS on a volume that is not APFS the place adds nothing for a socket that other users can reach”: it adds nothing to the promise of the mode. The first row of the table holds on every volume: a closed place still keeps another user from putting a socket of its own at the path. Read alone on the board, the phrase can be taken for “the check is of no use there”. “Adds nothing to the promise of the mode” resolves it. The paragraph can be copied as it stands meanwhile, because its second sentence asks for the check without a condition.

**J. The row of `NoVol` in the table of section 7** (“Every volume that can hold a socket answers by number (Q22)”; E5; section 16; `CLAUDE.md`, “Source of truth”). E5 and section 16 say it rightly: of the volumes that were tried. A network volume was not.

**K. What a failure of case 50 by the file `v` would be** (S3, S4; T10 (2); T11; the row “The moment of S4” of the table of section 7; `CLAUDE.md`, “Tests”). In the cases 23 and 24 the socket keeps its first name, `t/s`, and on APFS that was the path that the system builds for it in every measurement (section 6, point 2), so these two cases put nothing under that path. Case 50 does: its socket has no name but the one in motion. If macOS has the moment of S4, case 50 on a Mac is where it would show, as `call N: the file v has the mode 600 after the answer Ok`. The row says that nothing shows the moment; case 50 would. It never did: 46 820 862 calls of case 50 on APFS in this review, in 77 996 of which the socket lost its only name between the look and the change, and 14 731 044 on HFS+. T11 already treats such a failure rightly, as a finding that is not rerun. One sentence, in T11 or in that row, would say what it is on the day it happens: not a flaky test and not a fault of the developer’s code, but S3 refuted, which goes to the person with the note of PM5.

**L. The error of a swapper that ends** (the convention “The swap”: “When a step fails, the swapper ends and keeps the error”; T10 (4); T11). Nothing says that the text of the round names the error that the swapper kept. The prototype does not name it: when my image of HFS+ ran full, the three cases of one run failed with “the swapper ended” and no more, and only the next run named the full volume. T11 makes a failure of this kind a finding against the test support, so its output should carry the error. For the acceptance test author.

**M. The times of the convention, and the floor that is slow** (the convention “The swap”, the point with the times, and “The swap of case 50”, its last paragraph; T4; T11; `CLAUDE.md`, “Tests”: flaky or a finding). The times are those of a fast machine. Four copies at once under the background policy of macOS, which keeps a process on the four efficiency cores and slows its writes, took up to 30.1 seconds for a round of case 24, 18.7 for case 23 and 18.5 for case 50, half of the watchdog; all 12 runs passed. What takes the time is the floor of 1 000 moves, not the calls. And “not found” came at least 12 times in a round of case 50 there, where the convention gives 35. Nothing has to change: T11 names a watchdog with no count at zero as the one failure that may be rerun once. It is for the main session to know when the nightly check, on a runner that is smaller than this Mac, shows one, and for the test author to add no work to a move.

**N. The row of section 16 for a volume that is not APFS** (“On a volume where it never came, the case would fail by the watchdog”). It was run now, on HFS+: the three swap cases passed in 15 of 15 runs that had space, and case 50 saw the answer of E6 in every one of 670 rounds, at least 12 times. The row can cite it.

## The three questions

**1. Is A closed, and are the two paragraphs fit to be copied.** Closed. I read every sentence that the table of `notes.md` lists, and searched the three files for “closes”, “by construction”, “real path”, “condition 4” and “the place of the socket”. `closes` stands in five lines of the specification (the first lines, S4, W5, the sentence under the table of section 6, L-1), and each says that something does not close what stays open. “By construction” is said of Linux (S2), of two ways that D6 weighed and did not take (a bind in a folder of its own, and the mode mask of D16), and of this function on macOS only as what does not hold. The condition is complete for the first way in which iteration 2 failed: a folder that holds a link of the configured path is a folder that the system passes, replacing the link needs the right to write that folder, and a check that passes can be undone only by the two users that are trusted, because every folder it accepted belongs to one of them. For the second way the specification no longer leans on the place: on a volume that is not APFS it claims the measurement and names the hard link of the socket as the unchecked fact. What it says of APFS is what I measured in review 2 and no more. The two paragraphs agree with the conditions 3 and 4 of 140 and with F19 and F22, each names the remedy for `NoVol` and the question PM14, and both can go to the board as they stand; finding I is one phrase that could be sharper.

**2. The new frozen material: can a bound of zero fail on a sound function.** Not in anything I could run, and on Linux not by how the system works.

*Which bounds are frozen.* The frozen swap cases hold three: no answer outside the allowed set, never another mode of `v` than `0o644`, and on Linux an allowed set without “not found”. On macOS “not found” is allowed in all three cases. The bound `0 times not found` for the cases 23 and 24 on APFS is in no frozen test: the command case 46 asks it, of the integration tester, who runs the target 20 times and reads the lines. So no frozen case depends on the kind of its volume, and the one bound that does cannot turn `scripts/check.sh` or main red; a miss would be a finding of the integration step.

*Linux.* A copy of the prototype with the function as specified passed 140 of 140 runs in four containers, with 12, 4, 2 and 1 processors: in each, 5 runs on each of ext4, tmpfs and the overlayfs of the container, 12 runs four at once on ext4, and 8 runs four at once beside eight busy loops. Each case made 2 800 rounds: 56 052 518, 56 002 422 and 56 088 066 calls, and no answer but `Ok` and the refusal. All 420 lines say `20 of 20` and `0 times not found`. The longest round took 0.76 seconds, with one processor, against a watchdog of 60. The bound cannot be missed there by a sound function: `rename` puts the new entry in the place of the old one in one step, so the name is never missing for a look (`rename(2)`), and the handle holds the entry, so the change through `/proc/self/fd` reaches it also when it has no name left, which happens in case 50 all the time. That is so on the local volumes that ran here, ext4, tmpfs and overlayfs; the runner of GitHub and case 48 use ext4.

*macOS, on APFS.* 97 of 97 runs passed: 30 one after the other, 40 four at once, 12 four at once under the background policy, 12 four at once beside eight busy loops, and 3 with 20 rounds a case. The cases 23 and 24 made 248 rounds each, 25 841 508 and 20 803 865 calls, with “not found” never: the bound of case 46 held in all 194 lines. Case 50 made 248 rounds and 9 052 209 calls: 4 424 659 times `Ok`, 4 615 742 times the refusal, 11 808 times “not found”, at least 12 times in every round and for the first time at call 8 644 at the latest. Case 50 alone, 300 rounds in each of four copies at once, made 37 768 653 calls more, with 66 188 times “not found” and at least 30 in a round. `v` was never changed.

*A runner with four processors.* Linux: above, down to one. macOS gives an ordinary user no way to take processors from a process, so two stand-ins ran: the background policy (four efficiency cores, and slowed writes), and eight busy loops beside four copies on twelve processors. Both passed 12 of 12; finding M has the times.

*A Mac whose temporary folder is not on APFS.* A frozen case does not know the kind of its volume and does not need to: it checks the same things everywhere, it skips nothing, and it writes no `did not run` (T5, T6, T12). The only expectation that depends on the volume is the bound of case 46, and that case knows the volume from `df -Y "$TMPDIR" /tmp`, which names `apfs` for both folders on this Mac; elsewhere the bound is not asked and the report says so. What the cases do on HFS+ I ran, on the image of review 2, with the folders of the cases at a relative path below the mount, because its path is longer than T3 allows: the three cases passed in 15 of 15 runs that had space, 8 of them four at once. “Not found” came in every round of every case there, at least 38 times in a round of case 23, 22 in one of case 24 and 28 in one of case 50, which is why the cases 23 and 24 allow it and why the bound is not asked there. Case 50 alone made 640 rounds more, 14 043 690 calls, with 21 879 times “not found”. `v` was never changed. Six more runs failed because my image of 32 MB was full: the volume gave back the space of what the swaps had replaced only when the image was detached and attached again, after which it passed as before. Case 50 alone did not fill it. That is my image and no finding.

*What can stop a swap case on a sound function.* The watchdog on a machine that is too slow for the floors (finding M), which names no answer and may be rerun once by T11. And, on macOS only, the moment of S4 if the system has it (finding K), which would be a true alarm and not a flaky test.

*So.* Nothing has to change for the frozen material to be safe. The task is not blocked.

**3. Whether iteration 3 reopened what review 2 found sound.** No. The function, its interface, its six errors and the rows of the cases 1 to 49 are as review 2 found them, but for the words of the cases 39, 46, 48 and 49; I compared them in the diff. T5 keeps its three exceptions, and the second now says that case 50 waits on macOS for the third answer, which a test learns from `Platform::current()`; T10 (3) leaves out case 50, which keeps no socket to read; T12 holds for case 50, whose wait for “not found” is a floor like the two others and no count that passes a case. Case 51 is a unit test in `src/sys/macos.rs`. No dependency, no manifest and no file of another crate is touched, and the size grows by about 70 lines of tests: one pull request still.

## The rest of the role’s list

- **Concept and rules.** Nothing of a later wave. `unsafe` and the choice by system stay in `src/sys/` (W2, W3); the acceptance crate has neither (T5). No clock, no sleep, no network; the watchdog is that of the harness.
- **Coverage.** Every statement has a case or a named reason in the table of section 7. Two seeded faults are still held by one thing each, and the specification says so: `AT_SYMLINK_NOFOLLOW` by the unit case 51 and reading, and a spurious “not found” by the bound of case 46.
- **Assumptions.** PM1 to PM14 are recorded and none contradicts the concept. PM14 is rightly a question for the person and not a decision of this task: the function is the same on every volume.
- **What is merged.** Nothing of 014, 135, 136, 140 or 150 is changed by iteration 3.

## What I ran

All of it under `target/dr3-018/`; nothing tracked was changed.

- **A copy of the prototype of design 3**, `proto/`, with two changes of mine: the variable that seeds a fault is read once and not on every call, and the folder of a case can be a relative one, for the image of HFS+. Built for tests as `scripts/check.sh` builds them, without optimization. Its swap is that of the convention, with a watchdog of 60 seconds.
- **macOS 27.3.1 (Darwin 27.3.0), arm64, twelve processors, an ordinary user**, the temporary folder on APFS. `mac-run1.sh`: the five sets of point 2, case 50 alone, and the faults (`fallback` 10 runs; `gone`, `notfound9c` and `follow` 3 runs each of the cases and of the unit tests). Logs: `out/mac-honest-*.log`, `out/mac-fault-*.log`.
- **HFS+**: `target/dr2-018/img/hfs.dmg`, attached without the user id 0 at `target/dr3-018/mnt/hfs`, journaled, with its owners ignored, and detached again. `mac-hfs.sh`, `out/mac-hfs-*.log`.
- **Linux**: four containers, one at a time, `pero-linux-dr3-018-run1`, `-run5`, `-run6` and `-run7`, `docker run --rm`, Ubuntu 26.04, kernel 7.0.12, arm64, as the user 1001, the last three with `--cpuset-cpus` 0-3, 0-1 and 0. No `--cap-add`, no host network; only `target/dr3-018` mounted. `linux-run.sh`, `linux-cpus.sh`, `out/linux-*.log`. The unit tests passed in each; the fault `bypath` ran in the first. Three more containers, `-run2` to `-run4`, were started with an empty processor set by a quoting mistake of mine, ran no test and ended.
- `sum.sh` and `tot.sh` add up the lines of the logs. Every number above is read from the logs, most of them through these two.

## What did not run

- x86_64 and the runner of GitHub; a kernel other than 7.0.12; a macOS other than 27.3.1; a Mac with three or four processors.
- The acceptance tests themselves, which are not written yet: what ran is the prototype’s form of the cases.
- HFS+ on a disk and not on an image; the cases on HFS+ in a folder of the system.
- A second user; the user id 0; NFS, SMB and volumes of other vendors.
- `scripts/check.sh`: the design changes no code.

## For the main session: the board

- **018** is approved and goes to the acceptance tests. It waits for no task.
- **Add one task**: `api-socket-mode`, part API, crate `pero-api`, an id that the main session chooses (by section 12, 150 to 159 are taken). Scope: section 12 of the specification of 018, points 1 to 6. It depends on 018 and is designed after 018 is merged. **300 waits for it** before it may bind with `Everyone`.
- **300 and 232** get the two paragraphs of section 6 of the specification, under “What 300 and 232 must hold”, as they stand; finding I is one phrase of the first.
- **Add no task** for `AT_UNIQUE` and none for `fchmodat2`. A function of `pero-platform` that names the kind of a volume becomes a task only if the person answers PM14 with no.
- **028 and 029** stay behind 018, as tasks of the same crate.
- **Case 46** is the integration tester’s: 20 runs, the three lines, and the bound read after `df -Y "$TMPDIR" /tmp`. **Case 48** needs the Linux container.
- A swap case that fails with a named answer or a mode of `v` is never rerun (T11). On a Mac, in case 50, that failure would be finding K.

## For the person

- **PM14, new:** is a socket that is open to every user wanted on a Mac whose socket lies on a volume that is not APFS? There the promise of the function is a measurement and no place of the socket makes it more. If not, 300 refuses it there, and that needs one small function of `pero-platform`. It need not be answered before 018 is developed; 300 needs the answer before it binds with `Everyone` on a Mac.
- **PM3**, the kernel floor, is still open and blocks nothing.
- **PM13:** three facts need a second user and one command each: whether a user may make a hard link to a file, and to a socket, of another user on macOS, and the rule of the sticky bit; and, from the manual of `mount`, what a volume that ignores its owners lets another user do.
- **What macOS gives, plainly:** the function as it is since iteration 2 changes the mode of the socket that it looked at, and in every run of it, by the design and by the reviews, it changed nothing else. That is a measurement, and the specification now says so in every place.
- This was iteration 3 of 3.

## Leftovers

Nothing can be removed without `rm`, so all of it stays, and all of it is ignored by git:

- `target/dr3-018/` in the worktree, 48 MB: the copy of the prototype with its build output, six scripts, `out/` with 329 files, three of them with a space in their names from the containers that were started wrongly, and the empty folders `w/` and `mnt/hfs`.
- `target/dr2-018/img/hfs.dmg`, the image of review 2, detached: it now holds the folders of this review’s cases as well. The rest of `target/dr2-018/` and `target/dr1-018/` are as they were.
- In the Docker volumes: the folder `/tgt/dr3` in `pero-linux-target-018` and the empty folder `/e/dr3-018` in `pero-linux-ext4`, beside those of the two earlier reviews. No container and no image is left.
- `target/design1-018/`, `target/design2-018/` and `target/design3-018/` of the designer were read and not touched.
