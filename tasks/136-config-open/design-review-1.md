Verdict: changes requested

# 136-config-open: design review 1

Reviewed: `spec.md`, `test-cases.md`, `amendments.diff`, `notes.md` (“Design 1”), `probe/` and the section `## 136-config-open` of `docs/open-questions.md`, at the head 93e4bda of `task/136-config-open`.

In short. The remedy is right in its main line, and I could repeat it with a program of my own: where the path crosses the replaced link once, the walk of X1 to X8 gave nothing but the two files in 58 600 000 calls on Linux, also under the load of nine readers at once, while the read as merged returned another file. Four things keep the design from approval: one guarantee that the measurement refutes (finding 1), two differences from the system that an operator meets and that G2 does not name (finding 2), one unit case that contradicts a statement (finding 3), and one branch of the second attempt that no case reaches (finding 4). Each is small to resolve. The decision of the person of 2026-12-30 is not reopened by anything below.

Numbers without a source are mine; “What I ran” at the end has the systems.

## Findings

### P0

**1. P0. G3 is false for a path that crosses the replaced link more than once: the read returns, as `Ok`, a file that the path named at no moment.**
Specification G3 (“when one link is replaced by another during the call, the read answers for the old target or for the new one … It never gives a file that lies behind neither target”), X3, M12, the fourth limit of section 14, and the words for 222 and for 232 and 302 in section 13. Concept, “Secrets”; CLAUDE.md, design rules (“A workflow version that fails the preflight check is never accepted”); the decision of the person.

X3 asks the system for a link every time the walk comes to it. A link in the release folder whose text leads back through the replaced link makes the walk read that link twice, and one rename between the two questions gives the old text once and the new text once. Layout of the run: `r1/s -> ../cur/a`, `r2/s -> ../cur/b`, the link `cur` replaced by a rename between `r1` and `r2`, the path `cur/s`, and the swapper paced so that a call meets at most one rename. The walk of the specification answered with `r2/a` or `r1/b`:

| Reader | File system | Calls | A third file as `Ok` |
| --- | --- | --- | --- |
| The walk of X1 to X8 | ext4 | 4 000 000 | 115 053 |
| the same, absolute link texts | ext4 | 4 000 000 | 124 195 |
| the same | tmpfs | 2 000 000 | 915 206 |
| the same, swapper not paced | ext4 | 4 000 000 | 972 275 |
| The walk with every link text remembered for one attempt | ext4, ext4 absolute, tmpfs, ext4 not paced | 14 000 000 | 0 |
| The system itself (`open`, links followed) | tmpfs / ext4 | 2 000 000 each | 26 524 / 2 753 |

So it is no fault of ext4, and the system does the same, less often because its own walk is shorter; but the design promises more than the system, and a third file as `Ok` is a secret of neither deploy or a workflow that neither release holds. It needs a link text that passes through the replaced link, a different text of that link in the two releases, and a file at the mixed path: rare in a deploy, and for one rename only a read that stands between its two questions of the link in that microsecond.

What resolves it: within one attempt the walk remembers the text that it read for a walked path and uses it again when it comes to the same walked path; every use counts toward the 40, so case 7 (d) and (e) hold. X3, X5 and G3 say so, and a swap case with this layout and the paced swapper of case 32 holds it on every file system: without the remedy about 3 calls in 100 were wrong on ext4 and almost every second one on tmpfs (macOS not run). Section 14 then says what is left: on a volume that ignores case, two spellings of one link are two walked paths. Narrowing G3 instead would leave a wrong file as `Ok` in the design, so I do not offer it.

### P2

**2. P2. G2 names three differences from the system; two more are measured, and both are ones an operator meets.**
Specification G2 (“where the system refuses the path, the read refuses it with an error of the same kind … Three differences”), section 14 (the ninth and the last limit), section 13 (232 and 302). Concept, “Secrets”; the decision of the person.

(a) *macOS: a link that the user of the daemon may not read.* `readlink` needs the read permission of the link there, and the system’s own path walk does not. With a link of the mode `000` (`chmod -h`), `cat` printed the file and `readlink` failed with “Permission denied”; a link made under `umask 077` has the mode `lrwx------`. So a `current` link that a deploy user makes under such a umask gives a daemon of another user no permission to read it: it works as merged and is `Read` with `PermissionDenied` after this task, a step backwards for the very layout that the decision names. The mode `000` was run as the owner of the link; the second user is concluded from the mode, as I had none on the Mac.

(b) *Linux: `fs.protected_symlinks`.* With the value 1, which the container had, the system refuses to follow a link of another user in a sticky folder that everybody may write; the walk reads the text and follows it by hand. Measured in `/t` (mode `1777`), with a link of a second user to a file of the user of the probe: the system `PermissionDenied`, the walk of the specification the file. The last limit of section 14 says that the walk is no guard; it does not say that the walk takes away one that the system has.

What resolves it: both in G2, in section 14 and in the words for 232 and 302 (for (a): on macOS every link on the path must be readable by the user of the daemon). For (b) the designer decides and records it: refuse as the system does (the owner of the link against the owner and the mode of the folder that holds it, two questions of `std` more for a link), or accept it and say so; item 2 for 232 and 302 covers only the path of a secrets file, and nothing covers a source. Also: G2 and the ninth limit of section 14 each say “three differences” and list different ones (macOS with 33 to 40 links in one, a path longer than the system takes in the other); one list.

**3. P2. Unit case 41 contradicts X4: for a folder that may not be searched, named with a `/` at its end, the two calls do not give the same.**
Test case 41 (“Both give the same … a refusal of the same kind”, with “a folder with the mode `0o000`” and “with a `/` at its end”); specification X4, G2; `crates/pero-platform/src/open.rs`, `open_regular`.

`open_regular(…, Follow)` fails to open the folder and then asks what the path names, which answers without searching the folder: `NotRegular` with `Folder`. The walk asks for `<folder>/.` by X4, and that needs the search permission: `PermissionDenied`. Measured on ext4, on tmpfs and on APFS, for the folder and for a link to it, among 92 paths (88 on the Mac); the only other rows that differ are the link in a circle, which X9 expects. So a developer who writes case 41 as it stands cannot satisfy it and X4 together, and the secrets read changes from `NotAFile` to `Read` for that path.

What resolves it: say in case 41 and in G2 which answer holds for this row (the walk’s is the kind that the open of the system itself gives), or change X4; either way the case and the statement agree.

**4. P2. No case meets a real link at the look or at the open: “out of date” and the first reason for a second attempt are held by built values alone.**
Specification X6 (“A symbolic link ends the attempt as out of date”), X7 (`NotRegular` with `Link`), X8 (a), D4, D5, the second row of the table in section 4; test cases 43 and 46, and the coverage table (X6, X7, X8).

Case 43 drives the decision with attempts that the test builds, and 46 maps built errors. In the swap cases the name is a link at both times (30, 31, 32, 35, 36, 37) or a hard link at both times (33, 34, 38), so the walk never finds a file where the look or the open then finds a link. A look that files a link under “anything else”, or an open step that takes `NotRegular` with `Link` for “not a file”, passes every automated case; only the reading of case 52 stands against it.

What resolves it: a unit case that calls the look and the open step, each alone, on a path that names a link, and expects “out of date”; and a swap case of the kind of 33 whose second entry is a link to the other file, paced as 32 so that the error of X8 cannot come, with the two values as the allowed answers. Or the reason why the second cannot be had.

### P3, for the backlog

5. **P3. T6 gives its rates for a case that has a processor to itself; under the load of the target they fall, and case 63 does not say what it needs.** T6, section 13 (the main session, 2), cases 63 and 70. The read as merged, link above the file with a decoy, on ext4: alone on 12 processors 41 wrong files in 8 000 000 calls; nine at once on 12 processors, which is case 63 on this machine, 130 in 18 000 000 (every copy of 1 000 000 calls saw 3 to 13); alone on 4 processors 42 in 8 000 000; four at once on 4 processors, which is the runner of the pull request check, 10 in 16 000 000, all in one of two repetitions; nine at once on 4 processors 0 in 9 000 000. Link at the last part: 33 in 4 000 000 alone, 59 in 7 200 000 with nine at once on 12 processors (2 of 18 copies of 400 000 calls saw none), 0 in 8 000 000 with four at once on 4. So case 63 does its work here; with four at once on 4 processors a run of case 31 or 36 can expect about 0.6 wrong answers where T6 says 4 to 8, and a run of 30 or 35 none where T6 says 18; and a container with few processors would pass and prove nothing. Case 63 should ask that the line `config_open: the system: …` names at least as many processors as swap cases run at once, or run the swap cases one at a time; T6 should say for what load its numbers hold. The row “No second attempt” is not touched by load: 651 `NotFound` in 2 000 000 calls alone, 1 093 in 3 600 000 with nine at once, 667 in 1 600 000 with four at once on 4.
6. **P3. `ln -sfn` is stated as a fact that section 16 says was not run, and it is true of one `ln` and false of another.** G6, A10, section 13 (232 and 302, item 3), section 15 (point 6). `strace` in `ubuntu:26.04`: its own `ln` (uutils coreutils 0.10.0) calls `unlinkat` and then `symlinkat`, and under a loop of it 8 141 of 1 000 000 reads by the walk and 11 365 of 3 000 000 `readlink` calls were `NotFound`; `ln` of GNU coreutils 9.7 (`gnuln`) makes the link under a spare name and calls `renameat`, and 0 of 4 000 000 were; `mv -T` renames, after a refused `renameat2` with `RENAME_NOREPLACE`. The manual of `ln` on macOS says of `-f` “unlink it so that the link may occur”; not traced. The words for the operator should name what the tool does, or give the two-step command for every system.
7. **P3. The gap of a link that is removed and made again is not closed by 137, and the rule for 222 ends with it.** Section 13 (222 and 210, item 3: “From the merge of 137 the advice stands as 134 gave it”), G6. A scan that falls into the gap of finding 6 sees no source and reports its workflows as gone; one stray scan must not remove a workflow then either. Keep the two-scan rule for a source or a file that disappears, or say what the reload does.
8. **P3. No test tells `Refuse` from `Follow` at the open, and the cases 30 and 35 list D4.** D4, T5, cases 30, 35, 52, 64. In both cases the walk reads the link and the open meets a regular file. D4 is held by the search of case 64 and the reading of case 52; T5 and the Checks column should say so.
9. **P3. T5 and T6 understate what the fixed cases catch.** T5 (“On Linux no fixed layout tells the two apart”), T6 (the row for macOS). A read without the walk, or with a look that follows links and returns its error, fails case 7 (b), (c), (e) and case 12 `b`, `c` for certain on both systems: the system’s own error for too many links is not the built text. On macOS it also fails 7 (a), (d) and 12 `a`. The sentence holds only for a look whose error is dropped.
10. **P3. Section 4 and X8 differ on the second built error, and case 43 lacks the row.** The table says “Both attempts met a symbolic link”; by X8 the second attempt alone decides, also after a first one that ended `NotFound` behind a link. Case 43 has no “first `NotFound` with 1 link, second out of date”.
11. **P3. G5 has a second exception.** G5, X7. When a link stands under the name at the open and a regular file again at the one question that `open_regular` asks after a failed open, the call is `Io` with the system’s error for a link that was not to be followed, and the read is `Read` with that kind: neither entry’s answer and not the error of X8. It takes two moves within one call, like the first exception, and is a refusal.
12. **P3. Case 70 does not ask for the absence of `did not run` and `did not check`**, as the cases 62 and 63 do. Cases 8 and 15 end as passed with such a line when another program opens the witness pipe.
13. **P3. The limit of two links should say what it can give.** G3, section 14 (the fourth limit). When the outer link is replaced first and the inner one second, both between two questions of one walk, the answer has the old outer and the new inner text: a state that never was. A deploy that replaces the inner link first cannot produce it. Not measured.
14. **P3. Two texts of 026 keep “not seen” without a pointer.** `tasks/026-platform-open-swap-answer/test-cases.md`, line 99 (“the texts mark it as not seen”), and A9 in section 13 of its `spec.md`. Every other sentence that states the withdrawn condition is found and changed; these two only describe the texts, so a pointer is enough.
15. **P3. The note for 200 reads as if a failed fetch were final for the step.** Section 13 (“the engine does not call again”), against 132 (a fetch for every attempt of a step). Say “within one attempt of a step”.
16. **P3. The model script of case 63 uses the shared volume itself.** `notes.md`, “A model for case 63”: `TMPDIR=/e` and `chown pero /e`. Three tasks may run at once; a folder of the task below `/e`, as the probes used, keeps them apart and leaves the owner of the volume alone.
17. **P3. The probe folder holds more than a record.** Section 10; CLAUDE.md, “Cleanup” and “Repository layout”. See “The probe folder” below.
18. **P3. The walk moves to `pero-platform` with its first user outside `pero-config`.** D2, section 12 (backlog). See “Where the walk lives” below.

## The questions of the main session

**1. The guarantee, and what remains possible.**

- *One link, replaced by a rename, crossed once by the path:* the old or the new file, whole. 40 000 000 calls of the walk alone (ext4 link above the file with a decoy 16 000 000, absolute texts 8 000 000, link at the last part 8 000 000; tmpfs 4 000 000; overlayfs 4 000 000) and 9 000 000 with nine at once: the two files and nothing else. `readlink` of a link under replacement gave the two whole texts in 12 000 000 calls on ext4.
- *The old target removed at once:* no `NotFound` in 6 000 000 calls alone and 3 600 000 with nine at once; 2 979 second attempts did the work. A step that starts in that moment gets the new secrets.
- *The same link crossed twice:* a third file as `Ok`, finding 1.
- *Two links, both replaced within one walk:* a mix, stated as a limit; finding 13.
- *Two replacements with a removal within one read:* `NotFound`, stated (M17); my runs without pacing did not meet it in 2 000 000 calls.
- *A folder that gives way to a link which is replaced again within one read:* the fault of Linux can return, stated as the first limit. It cannot be staged with renames, and I did not stage an exchange. One second attempt is enough for what a deploy does; when the second also meets a new link, the read is the built error of X8, a refusal and never a file.
- *A link that is removed and made again:* `NotFound` for a read in the gap, about 8 in 1 000 reads under a loop of such an `ln`; for one deploy it is the one moment between two system calls, which I did not time. A second attempt at once would not be a cure: it can fall into the same gap, and X8 gives none when the missing link is the first on the path. This is within the decision only if “replaced” may be read as “replaced by a rename”; the design records that as A10 and puts it to the person, which is the right place.
- *Relative and absolute texts, `..`, a link to a link, a circle, a `/` at the end, a part that is a file, a text with `//` and `/./`:* 92 fixed paths on ext4 and tmpfs and 88 on APFS, the walk against the system; they differ in the rows of finding 3 and in the circle, which is expected. A text that is not UTF-8 is handled as bytes by X1; a mount point is no link and is passed like a folder; an automount and a volume that ignores case were reasoned and not run.
- *What the daemon does with a refusal:* the note for 222 is right, a `WorkflowFileError` of any kind keeps the last accepted version and never says that a workflow is gone. A `SecretsError` starts no command, by 132. Findings 7 and 15 are the two loose ends.

**2. The measurements, and the pipes.** The fault as merged is confirmed with a C program that shares no code with the probe: 41 wrong files in 8 000 000 calls (54, and 7 `NotFound`, with absolute texts), 49 of 8 000 000 for `stat`, 33 folders in 4 000 000 for a link at the last part; never on tmpfs or overlayfs (4 000 000 each). In case 63 the temporary folder is on the ext4 volume, inside the virtual machine and not shared with the Mac, so what the designer saw cannot reach the pipes of the cases 8 and 15 there. On the Mac the cases work in the temporary folder of the system, which no container has mounted. If it did happen, the witness pipe turns it into a line and not into a wrong verdict, and the cases 62 and 63 ask that there is no such line; case 70 should too (finding 12). I ran no pipe test on the Mac.

**3. Where the walk lives.** It may stay in `pero-config` for this task. The rule of CLAUDE.md, “Platform module”, names three things that only `pero-platform` does: `unsafe`, `cfg(target_os)`, and calls beyond `std` and Tokio. The walk does none of them, has one number for both systems, and is compiled and tested the same on both. Today one crate uses it, and 137 is in the same crate. It does carry differences of behaviour between the systems (finding 2), and with a task of `pero-wrapper` for the working directory there would be a second crate: then it moves beside `open_regular`, by a task of `pero-platform`, with its unit tests. Its acceptance cases call the two reads of `pero-config` and survive the move. Not a finding against this design; the backlog line of section 12 is right.

**4. The seeded faults, on paper.**

| Build | Fixed cases | Swap cases | Unit, reading, command |
| --- | --- | --- | --- |
| (a) No walk: `open_regular` of the path as given, with `Follow` | 7 (b), (c), (e) and 12 `b`, `c` fail for certain on both systems; 7 (a), (d) and 12 `a` on macOS | 30, 35 and 31, 36 by number, on ext4 only | 41, 42; 52; 64 |
| (b) No second attempt | None: in 9 and 11 the old target is gone before the call | 32, 37 by number, on both systems and every file system, also under load | 43, for certain |
| (c) The open before the look, or no look | 8, 15 by number (the designer: 24 of 24 runs; not repeated by me). The frozen cases 24 of 132 and 42 of 134 pass | None: 34 and 38 pass, the open does not wait | 44 only while the look is a function of its own; 52 |
| (d) `Follow` at the open of the walked path | None | None | 64 and 52 alone (finding 8) |

A correct read cannot fail the cases 30 to 38: I went through each, with the pacing of 32 and 37.

**5. The tests.** The swap-test rule of 135 and 026 is kept by T4 and the convention: a failure names an answer and is never run again, a case that cannot run fails or says so on standard error, each case writes one line. The expectations are the same on both systems and right for a correct read on the runner and in the container. What the Linux-only rows catch there is finding 5. I agree with the recommendation of section 13: ten runs of `config_open` in a container on the ext4 volume, by the integration tester, before the push; on this machine, with 12 processors, that run does catch a faulty read.

**6. The documents.** `git apply --unidiff-zero --check tasks/136-config-open/amendments.diff` succeeds on the branch (9 files, 40 hunks). All 54 old texts of the sections 7 and 8 stand exactly once in their files. The nine files made by replacing old by new from the specification are byte for byte the files that the patch makes. The new texts say what the design does; with finding 1 resolved, the changed sentences that quote G3 follow it. The five marked sentences in `docs/open-questions.md` are there and change no word that stood. The comment of `open_regular` is the one text in code, rightly left to a task of `pero-platform`. `draft-136.md` of 135 states no condition. No frozen line changes: the eight places of section 9 are as it quotes them and stay true of a correct read, the frozen modes of the cases 28 and 29 of 132 keep their answers, the frozen reads through a link (the cases 23, 25 and 26 of 132 and case 24 of 134) get from the walk what they expect, and nothing matches `SecretsError` without a wildcard. Leftover: finding 14.

**7. The new tasks.** 137 is rightly a task of its own: this one already carries a module, two reads, a variant, a target of 24 cases and 54 document changes, and the scan and the lookup have frozen statements of 134 of their own. The source is then half covered for a time, and the design says so. I recommend that 222 and 210 depend on 137 on the board, so that no design has to carry a rule for a few weeks; the two-scan rule should stay for the reason of finding 7. 027 needs no pull request of its own: ten lines of a comment, and its last sentence names the reads of `pero-config`, so it is true only once 136 is merged. Give the text to the task of `pero-platform` that is published next after 136 is merged, 018 if it is still open then; the row stays on the board as the reminder. The apps root: the decision names a secrets file and a workflow source, and an apps root is neither. But a working directory that starts with `./` lies inside the source, which the decision does name; so the lookup (137) and a task of `pero-wrapper` for the change into the folder follow from the decision for a source, whatever the person answers for the apps root. That task should be proposed now.

**8. The probe folder.** It is outside every crate, has a `[workspace]` table of its own, and is built, formatted and linted by nothing in `scripts/check.sh`; `target` below it is ignored by git; it holds no path of this machine, no name and no address. The outputs under `probe/out/` and the one program are the record of section 2, and a record belongs with the task. What should leave, by `git rm` in the same change: `Cargo.lock`, the three programs of `extra/`, and the scripts `run/mac-*.sh`, which name a binary and a folder beside themselves that exist only in the scratch folder of the designer. The first line of the program calls it scratch; it should call it what section 10 does. The program is also a full shape of the remedy that nothing checks and that has `unwrap` in it: the developer writes `links.rs` from the specification, and the acceptance test author does not read it.

## The designer’s eight points for the person

1. *The decision is met for a source only with 137.* Right, and said plainly. 137 on the board, 222 and 210 after it.
2. *An apps root behind a `current` link.* Not in the words of the decision; a question for the person. My leaning is yes: the link of a deploy usually stands above the application, and a step that starts in a folder of the same name beside the link runs code that nobody deployed. The part inside a source is covered already (question 7 above).
3. *The owner check.* Closed by the person: it stays. A daemon that runs as the user 0 needs files of the user 0, and the words for 232 and 302 say so.
4. *The look in front of the open.* Agreed, and it is what lets every frozen line stand. It is held by the cases 8 and 15 by number and by the reading of case 52.
5. *The defect of the kernel.* Confirmed independently on the same kernel, numbers above. Two things to add to a report: `readlink` is not touched, and the rate falls sharply when the processors are busy. Whether it is known upstream I did not look up either.
6. *`ln -sfn` is not a rename.* True of the `ln` of `ubuntu:26.04` and, by its manual, of macOS; false of GNU coreutils 9.7 (finding 6). The person decides whether a link that is gone for a few microseconds must be read through; no read can do that without waiting, and a wait needs the clock.
7. *The data root keeps the condition.* Agreed: the decision names two things, and the data root is not one of them.
8. *The file sharing of the container tool.* I can neither confirm nor refute it: I ran no pipe test on the Mac, as asked. It cannot touch case 63, and the witness pipe covers the rest.

## What I ran

- **Documents.** `git apply --unidiff-zero --check` of `amendments.diff`; a script that reads the 54 changes from the specification, counts each old text in its file and builds the nine files; a comparison with the files that the patch makes on a copy below `target/`.
- **macOS** (Darwin 27.3, arm64, APFS, an ordinary user): `chmod -h 000` on a link, then `readlink` and `cat`; a link made under `umask 077`; my C program in its mode for fixed paths, 88 paths, without pipes.
- **Linux**, two containers of `ubuntu:26.04` (`pero-linux-136r-1`, `pero-linux-136r-2`; kernel 7.0.12-linuxkit, arm64, 12 processors; `/e` ext4 on `/dev/vda1`, `/t` tmpfs, `/tmp` overlayfs; `fs.protected_symlinks` 1), every probe as the user `pero`, id 1001. The program is C, written from X1 to X8 and not from the probe of the design; a reader thread and a swapper thread, as the swap cases have them.
  - Fixed paths, the system against the walk: 92 on ext4 and on tmpfs.
  - The read as merged: the numbers of question 2 and of finding 5.
  - The walk of the specification: 58 600 000 calls where the path crosses the link once, the two files only; the path that crosses the link twice, finding 1; the old target removed, question 1.
  - The walk without its second attempt: finding 5, last sentence.
  - A link of another user in a sticky folder, and `strace` of three commands with a loop of each under a reader: findings 2 and 6.

## What I did not run

The probe of the design. The cases themselves: there is no implementation. Anything as the user 0. xfs, btrfs, a network file system. x86-64 and the real runner of the pull request check; the four processors of finding 5 are four of this machine’s, set with `taskset`. A pipe test on the Mac, and any swap on the Mac: the macOS runs are fixed paths only. `ln` on macOS under a reader. A folder exchanged for a link, two links replaced in one walk, the links of `/proc`, an automount, a path of more than 4 096 bytes. `scripts/check.sh`: no code changed.

## Leftovers

- `target/dr1-136/` in the task worktree, ignored by git, 1.4 MB: the C program, the two container scripts and their output, the copies of the nine documents, and the two small layouts of the macOS runs. Nothing in it has a mode that hinders its removal.
- No container: both ran with `--rm` and ended by themselves. No image pulled or built. No volume made; of the existing ones only `pero-linux-ext4` was used, in a folder of its own that each run removed inside the container, and `/e` was empty after both.
