Verdict: changes requested

# 026-platform-open-swap-answer: design review 2

Reviewed: the change `git diff 36719f3 e8bdf85` and the documents as they stand at e8bdf85: `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md` (“Design 2”) and the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`; against `CLAUDE.md`, the concept (“Secrets”, the known limitation of “Access to spaces”), the closed task 135 (`spec.md`, `test-cases.md`, `draft-136.md`), `crates/pero-platform/src/open.rs` and the frozen target `tests/acceptance/tests/platform_open/` at main 18f3b9d, and proc(5) for the form of `/proc/self/mountinfo`.

In short. The design answered review 1 well. Findings 2 and 3 are closed, the nine minor ones are closed, and finding 1 is closed in every place that review 1 named. The frozen change applies, builds clean for both systems and behaves as the specification says, on the macOS branch and on the Linux branch that I ran through a stand-in of my own. The code that reads the mounts cannot fail or hang a test. No P0 and no P1.

One P2 keeps the design from approval, and it is narrow. The claim that review 1 asked K5 to drop, that an `Ok` is never touched when the path changes during the call, still stands in two sentences that the design does not amend and that the developer may not touch: in the documentation comment of `open_regular` itself, and in the summary of K5 in section 12 of 135. After this task each of them stands a few lines above a new text that says the opposite. Review 1 did not name these two sentences; they were there then, and I missed them. The answer is two more pairs of old and new text. Nothing in section 6, in `frozen-change.diff`, in the count of tests or in the runs has to change for it.

## The findings of review 1

| Finding | State | Where |
| --- | --- | --- |
| 1 (P2). The texts say more than was seen | Closed in every place that was named; the same claim stands in two sentences that were not named. See finding 1 below | D10; 3.4, 3.5; section 5; 8.1 (b), (g), (h), (i); section 10; section 13 |
| 2 (P2). The facts of the runner are left to CI | Closed | D11; S12, S13; “The line of the system” in 6.2; cases 59, 60, 56; 8.1 (k), 8.2 (m); main-4, main-5 |
| 3 (P2). P2 and case 56 write `notes.md` after the push | Closed | P2; 9.3, first two rows; case 56; section 11 |
| 4 (P3). The Linux branch of `folder_on_linux` is held by reading alone | Closed for the function, by case 58. How the two judges call it is still held by reading (finding 6 below) | D12; S14; case 58 |
| 5 (P3). The answer (c) has no bound | Closed in words, as review 1 offered: a count above one in a thousand calls is a finding | P4; 9.3, third row; 9.4; case 56 |
| 6 (P3). The line of a case is written in pieces | Closed: built whole, one `write_all` | D6; S11; case 51 |
| 7 (P3). No row for a round that fails in its own setup | Closed | 9.3; P3 |
| 8 (P3). The 99.8 % | Closed: 20 is a number of the budget | 9.2 |
| 9 (P3). “Seen to open a folder”, “the next call is right” | Closed: neither wording stands in any text or in the diff | section 5; 8.1; swap-2, swapped-2 |
| 10 (P3). The weak reason in D2 | Closed | D2 |
| 11 (P3). “The three cases” in “Load” of 135 | Closed | 8.1 (l) |
| 12 (P3). The notes for 136 are on no branch but this one | Closed in the text; whether the board holds it is for the main session | section 10; A8 |

What I checked for finding 1. Section 3.4 now names the files and lines of the sources; I compared every line number it gives with the sources of v7.0 that review 1 left in `target/dr1-026/kernel-v7.0/`, and all are right. The new K5, the notes for 136 and for 115, the new point of section 12, the documentation comment and section 10 each keep apart what was seen and what was read, and they agree with my reading of the sources. A search of `spec.md`, `test-cases.md`, the diff and `docs/open-questions.md` for the old wordings (“never a grant”, “the next call is right”, “never touched”, “seen to open”, “cut short”, “lies behind”, “99.8”, `findmnt`, `uname`, “from memory”) finds only places that name them as withdrawn. Then I searched the files that the task amends for the same claim in other words, and found the two sentences of finding 1.

## Findings

### P0

None.

### P1

None.

### P2

**1. Two sentences that the design leaves as they are still say that an `Ok` is never affected when the path changes during the call. After this task each contradicts the new text next to it.**

Where:

- `crates/pero-platform/src/open.rs`, lines 160 to 162, in the documentation comment of `open_regular`: “When the path comes to name another entry during the call, the kind of an error may be that of either entry, and with `Refuse` a link can then be an `Io`; a file that is handed out is never affected.” Section 5 changes line 165 and adds ten lines after line 172, and no other. The same comment then says, ten lines lower, that the call can be “an `Ok` of the file that has that name there”.
- `tasks/135-config-secrets-open/spec.md`, line 335, section 12: “**The kind in an error can be that of another entry** when the path changes during the call, and with `Refuse` a link can then be `Io` and not `NotRegular` (K5; case 43). No `Ok` is affected.” Section 8.1 (i) puts the new point directly under this line, and the new point says “or an `Ok` of the file that has that name there”. The line is the short form of K5, and 8.1 (b) took exactly this sentence out of K5.

Against: D10 of this specification (“No text says “never a grant” … and K5 no longer says that an `Ok` is never touched”); finding 1 of review 1; 135, V4 and W5 (the comment of `open_regular` names the points of section 12); the concept, “Secrets”. F1, F2 and case 46 hold the developer to the lines of section 5, and M1 and case 48 to the places of 8.1, so nobody can mend these two sentences after approval. Case 48 asks only K5, the two notes and the new point whether they say it, and passes while line 335 does.

Why P2 and not minor. It is the claim that review 1 graded, in the two texts that a caller reads first: the comment of the function, and the list of known limits that W5 ties to that comment. The function exists so that a swap cannot turn an open into a wrong grant; a contract that says “never affected” and, a few lines on, “an `Ok` of another file” leaves the reader to choose. The risk in practice is small, because the new text is marked and more exact. But the design’s own decision D10 is not met, and this is the one iteration in which it can be.

What resolves it. Two more pairs of old and new text, and what follows from them:

- Section 5: the sentence of lines 160 to 162 gets an old and a new text. The new one keeps what is true, that a file which is handed out has its values and its bytes from the handle that was opened, and no longer says that it is never affected; it may point to the third limit. The lead of section 5 (“line 165 … and ten lines after line 172”), the count of comment lines in section 12, and case 46 (“line 165 says … no other comment”) follow.
- Section 8.1: one more amendment, for line 335. Its last sentence says what holds: an `Ok` is always the file that the system opened, and for a link that is replaced the next point applies. The pointer paragraph of 8.1 (a) names the point, and case 48 follows in its count (“the twelve places (a) to (l)”) and in its last sentence, which then covers this point as well.
- Each new old text stands exactly once in its file, as the others do; I checked that the two old sentences above do.

Nothing else is asked. Section 6, `frozen-change.diff`, the 30 tests and the 20 cases stay as they are, and no run has to be repeated.

### P3, for the backlog

None of these blocks, and none has to be taken in iteration 3. Taking one that touches section 6 means a new `frozen-change.diff` and new runs; that is the designer’s choice.

2. **C1 of 135 still says “the one that the path named at the open”** (135, `spec.md`, line 228), while 8.1 (i) reads it as “C1 is about the file that the system opened”. What C1 is for holds: the checks and the read are of one file. The clause is the same kind of edit as finding 1, in the same file, and is best taken with it; alone it would not block.
3. **Case 59 does not hold “the longest mount point” against “the last line that holds the folder”** (S13; “The line of the system”, point 4). In its built text every longer mount point stands after the shorter one. A `mount_of` in which the last matching line wins whatever its length passes case 59; so does one that splits a line at any white space. I staged both. One line of the built text placed before a shorter mount point that holds the same folder would hold the rule. The text of the diff is right as it stands.
4. **The row of 9.3 for another file system asks too much before it applies.** It is for “tmpfs” and only when (c) came. A line that names any file system other than ext4 takes the ground from 3.4 for this runner whether or not (c) came in that run, because the failing run was on the same image; and for a type other than tmpfs somebody has to read its sources first. The row should apply to any type other than ext4, with or without (c).
5. **“Replaced” should be “replaced or removed”** in the condition on the operator (D10; 8.1 (g), (h), (i); section 10; the comment of section 5). By the same sources a link that is removed is given up in the same way as one that is renamed over (`dentry_unlink_inode`, then `ext4_evict_inode`). A deploy that removes the link and makes it again is covered by the plain meaning of “replaced”, so this is a matter of exactness.
6. **How the judges of the cases 24 and 25 call `folder_on_linux` is held by reading alone** (case 49): the index 2 and the third text of their answers. A wrong index shows only when the rare answer comes. I staged both wrong forms with the answer forced: the index 3 ends the reader thread with an index out of bounds, so the case fails without naming an answer; the index 1 passes and counts (c) as (b). With the diff as it stands and the answer forced, (c) was counted 128 and 138 times and the cases passed, so the text is right. A test cannot hold this without a seam in the judges; the reading of case 49 is enough, and it should name both checks.
7. **The pointer paragraph of 8.2 (a) does not name the paragraph of 8.2 (e)**, “A path that is given to another entry while it is opened”, which the section changes.
8. **Three layouts in which the line of the system names another mount without saying so** (“The line of the system”, point 4): a mount point that holds the folder and has an escaped character such as `\040`, because the text is compared as written; a mount that a later mount above it hides; and what `std::thread::available_parallelism()` reads on its own (files of the control groups), which S12 and T1 do not count among the texts that are read. None applies to `/tmp` on the runner, and the test runner itself calls the same function of `std`. One sentence in the specification would say so.

## The code that reads the mounts

Read against proc(5): a line of `/proc/self/mountinfo` is the mount id, the parent id, `major:minor`, the root, the mount point, the mount options, zero or more optional fields, one `-`, the file system type, the source and the options of the super block, with single spaces between them; a space, a tab, a line feed and a backslash inside a field are written as `\040`, `\011`, `\012` and `\134`.

- **The fields.** `split(' ')`, then `nth(4)` is the mount point and the next field the options; everything up to the first `-` is passed over, and the next three fields are the type, the source and the options of the super block. An optional field is `tag` or `tag:value` and is never a bare `-`. Because the split is at single spaces and the fields are escaped, the places stay right also with no optional field, with three, and with an empty source.
- **A line it cannot parse.** A line with fewer than six fields, without `-`, or with fewer than three fields after it is passed over by `continue`. A text that is no mount table gives `its mount not found`.
- **The choice.** `Path::starts_with` compares whole parts, so `/t` and `/tmpfs` do not hold `/tmp/x`. Every mount point that holds the folder is a prefix of one path, so the longest text is the deepest one, and `>=` lets the later of two mounts at one place win, which is the one on top. The folder is resolved with `canonicalize` before, so a link in its path does not mislead the choice.
- **Can it fail a test?** No. Every read is a value that goes into the text: a failed read, and a text that is not UTF-8, come out as `not read:` with the error. There is no `unwrap`, no `expect`, no index and no arithmetic that can overflow. The result of the write is dropped. No test reads the line.
- **Can it hang a test?** No. It is two reads of small texts of `/proc`, which do not wait, one `canonicalize` of a folder that the round has just made, a loop over the lines of a string in memory, and one write to standard error, as every test of the target makes. It runs once in a process: the flag is set by the same atomic step that asks it. It runs before the swapper of the round starts, and nothing in the target asserts a time.
- **Is the line seen in a passing run?** Yes. It is written to `std::io::stderr()` directly and not through the macros that the test runner captures, in the same way as the line of a case, which stood in the output of my passing runs without `--nocapture`.
- **What it can get wrong** is the content of the line and never a verdict: the three layouts of finding 8.

By running: eleven probes of my own on `system_line`, with a mount table shaped like the runner’s (the root line after `/sys`, `/proc`, `/dev` and `/run`), `/tmp` as a mount of its own, two mounts at one place, a bind mount, optional fields from none to three, lines that are cut off, an empty source, an escaped space, a hidden mount, and 20 000 lines with carriage returns. All behave as the specification says. End to end, with the two constants of a scratch copy pointing at files that I wrote, the Linux branch printed exactly one line, `… kernel 7.0.0-1024-azure; processors 12; the folder of a round …; its mount /Users, type xfs, source /dev/sdc1, options rw,noatime and rw,attr2,inode64`, and chose that mount over `/` and over a decoy that is a prefix by letters only.

## The frozen change

**Does it apply, and is it what section 6 lists?** `git apply --check` passes against 18f3b9d. `git apply --numstat` gives 15 and 7 for `main.rs`, 205 and 20 for `support/swap.rs`, 220 and 11 for `swapped.rs`: 440 added and 38 removed, as section 12 says. Every removed line belongs to a change of section 6. Every old text of sections 5, 6 and 8 stands exactly once in its file at 18f3b9d, the new amendments 8.1 (k), (l) and 8.2 (m) included, and every literal new text of section 6 stands once in the patched copy. The design changed no file under `tests/` or `crates/`.

**Is it still the least change that the findings need?** Not the least in lines, but nothing in it is without a finding. Iteration 2 added 215 lines: the line of the system (finding 2), its test, case 59, the test of the judge, case 58 (finding 4), the one write (finding 6) and the wording (finding 9). Case 59 is not an extra: without it the text of the line would run for the first time in the one Linux run. The only smaller answer to finding 2 would print the whole mount table and choose nothing, which costs dozens of lines in every log of the check; review 1 asked for the mount that holds the folder, and the design built that. It still fits one pull request that a reviewer reads in one session. I do not ask to cut it.

**Has the test support grown code that could be wrong on Linux unseen?** Three pieces run only where `Platform::current()` is `Linux`. I ran each here through a stand-in of `pero_platform` of my own that answers `Linux` on request and calls the real `open_regular`.

- The 20 rounds: 2 of 2 runs passed, in about 30 s on this Mac, each with four lines `20 of 20 rounds passed`.
- The branch of `folder_on_linux`: case 58 runs it in every run. With the answer forced through the stand-in, the cases 24 and 25 counted (c) and passed; on the macOS branch the same answer failed them.
- `write_the_system`: exactly one line in each run, here with `not read:` for both texts of `/proc`, and with real content through files of my own. What only Linux can show is what a real kernel puts into the two texts. A surprise there changes the content of one line and no verdict.

Wrong forms of the support that I staged, each alone. Caught by case 58: a comparison of the path by parts and not by bytes (on the Linux branch), an index that is one too high in the result (on the Linux branch), an inverted question to `Platform` (on both). Caught by case 59, on both branches: the fourth field taken for the mount point, a fixed place for the type, the first match, `>` in place of `>=`, a mount taken whether or not it holds the folder, the two options exchanged, and another wording for a folder that could not be read. Not caught by any test: the last match and the split at white space (finding 3); a flag that is never set, which prints 20 lines and is held by the reading of case 60 and by “exactly one line” in case 56; no question to `Platform` in `write_the_system`, which prints one line on macOS and is held by case 52 and case 60; and the two wrong indexes of finding 6.

Wrong shapes of the function on the Linux branch still fail: `Folder` now and then for any path fails case 44; (c) with another path fails 24 and 25; `Io` with `NotFound` through the link fails 24 and 25; a `Refuse` that follows the link fails case 43 at its first call; and a fault that comes only in a late round fails in that round and prints the rounds that passed before it.

**Can the cases 58 and 59 fail?** Not for the support as the diff has it, on either system and under any load. Both are functions of built values: no file, no read of the system, no time, no thread, no call of `open_regular`. Only the first check of case 58 depends on the system, and both of its branches are written. Here they passed in every run: 16 on the macOS branch, at least 10 of them with the real `Platform`, and every run of the Linux branch. They fail for a wrong support, as listed above. Clippy with `-D warnings` and the `clippy.toml` of the worktree is clean for this host and for `x86_64-unknown-linux-gnu`, and `rustfmt --check` is clean.

## What iteration 3 needs

The whole list:

1. Finding 1: the two pairs of old and new text and what follows from them, as written there.

Finding 2 is best taken with it, because it is one more sentence of the same file. The findings 3 to 8 can stay in the backlog. If the designer leaves section 6 and `frozen-change.diff` as they are, review 3 has no run to repeat.

## What I ran

All in a scratch workspace of my own under `target/dr2-026/` of the worktree, with copies of the frozen target, never in its place; every command under a time limit, every test binary under an alarm, the temporary folders of the tests under `target/dr2-026/tmp`.

- The mechanical checks of the diff and of the quoted texts named above.
- The build of the patched target, without a warning; clippy for both targets; `rustfmt --check`.
- The real function on the macOS branch: the six tests `swapped::` passed 16 of 16 runs, in about 3 s each, every run with four lines `2 of 2 rounds passed`, (c) counted 0 times, and no line of the system. The runs had no `--nocapture`, so the lines of a case show in a passing run as the test runner starts it. The whole target, 2 runs with the real `Platform`: 28 passed and 2 failed, the cases 14 and 26, for reasons of the scratch layout alone (the length of a socket path, and a path into the crate), as the design also reports.
- The Linux branch through the stand-in: the runs, the forced answers, the probes and the staged wrong forms described above.
- After every group `pgrep -fl platform_open` printed nothing and `target/dr2-026/tmp` was empty. Nothing was stopped by me, nothing was killed, and no `rm` was run.

## What did not run

- Nothing ran on Linux. The first real Linux run is the check of the pull request.
- `scripts/check.sh` and the changed target in its real place: no file under `tests/` or `crates/` may change in design review. They are the cases 52 to 55.
- Nothing ran as the user 0.

## For the person

1. By the sources this is a defect of the Linux kernel: ext4 erases the text of a short symbolic link while a lockless path walk may still read it. It is worth a report upstream, after a reproduction on a Linux host. Nobody here checked whether it is already known.
2. May a secrets file or a source lie behind a symbolic link that is replaced, or removed, while the daemon runs, such as the `current` link of a deploy? The design answers with a condition on the operator and hands the decision to 136, 232 and 302. Supporting such a layout would need a design of its own.
3. A Linux host would still settle the cause in minutes (specification, 3.6). The loop has none.
4. No step in CI is needed: the test prints the kernel, the processors and the mount itself.

## Leftovers

- `target/dr2-026/` (about 460 MB: the scratch workspace with its build output, the copies of the target, my probes and variants, the outputs, an empty `tmp/`) and `target/dr1-026/` from review 1 (about 440 MB, with the kernel sources). Both are ignored by git and are left in place; `cargo clean` does not remove them, so they are for the person or go with the worktree.
- The designer’s `target/design1-026/`, `target/design2-026/` and `target/evidence-026/` were only read.
- No process is left.
