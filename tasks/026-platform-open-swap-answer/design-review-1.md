Verdict: changes requested

# 026-platform-open-swap-answer: design review 1

Reviewed: `spec.md`, `test-cases.md`, `frozen-change.diff` and `notes.md` at d6ac202, the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`, against `docs/concept.md` (“Secrets”, the known limitation above it), `CLAUDE.md`, the closed task 135 (specification, test cases, design review 2, `draft-136.md`), `crates/pero-platform/src/open.rs` and the frozen target `tests/acceptance/tests/platform_open/` at main 18f3b9d, and the three logs in `target/evidence-026/`.

In short. The verdict of the design holds, and it now stands on more than memory: I read the kernel sources, and they show the mechanism of section 3.4 for the kernel line of the runner. The decision is right: the function stays, the cases 24 and 25 allow exactly the answer that was seen, case 44 is strict. No P0 and no P1. Three P2 findings keep the design from approval. The first is the one that matters: the texts that this task writes into the contract of `open_regular` say more than was seen, and where they go beyond it the same sources contradict them. The other two are small and are about how the one Linux run of this task is used.

## Findings

### P0

None.

### P1

None.

### P2

**1. The amended texts say “a folder, a refusal, never a grant” for every link on the path. That was seen only for a link at the last component, and for a link in a folder above it the kernel sources say otherwise.**

Where: specification, section 5 (the third limit of the documentation comment: “a symbolic link on the path … can be answered as a folder … Nothing is handed out, and the next call is right”); 8.1 (b), K5 (the second instance, followed by “An `Ok` is never touched by any of this”); 8.1 (g), the note for 136 (“a symbolic link, or that lies behind one, can on Linux be answered `NotRegular` with `Folder` … A caller reports it as the refusal it is”); 8.1 (h), the note for 115 (“nothing replaces one of those while the daemon runs”, said as a fact); 8.1 (i), the new point of section 12; section 10 (“or lies behind one … a refusal of that one read, never a grant”, and the advice for 232 and 302); 3.5 and section 13, point 5 (the wrong file as “the target path, cut short”). Against: the concept, “Secrets”; 135: V4, C1, K5, L3 and section 12; `CLAUDE.md`, “Source of truth” (do not invent silently).

What is wrong. Seen is one thing: the name itself is a link that is replaced, and the answer is `Folder`. For that layout the sources predict a folder and nothing else (point 1 below), so the allowed answer of D3 is exact. For a link in a folder above the last component, which the texts include with the words “on the path” and “lies behind one”, the same sources say that the rest of the path is looked up from the folder that holds the link, or from `/`. The call is then `Io` with `NotFound`, or another refusal, or an `Ok` of the file of that name at that place, and the function cannot tell (V4). So “a folder”, “the refusal it is” and “never a grant” are wrong there, and the wrong file is not a prefix of the link’s target, as 3.5 has it, but the rest of the path under another folder. 136 would build on these sentences: a source or a secrets file behind a `current` link that a deploy replaces is a usual layout.

What resolves it. Every one of these texts keeps apart what was seen and what was not. Seen: the last component is the replaced link, the answer is `NotRegular` with `Folder`, nothing is handed out. Not seen, and read from the sources: a replaced link in a folder above the last component can give `NotFound`, another refusal, or an `Ok` of another file; the function reports the file that the system opened. K5 no longer says that an `Ok` is never touched: an `Ok` is always the file that the system opened, and which file that is through a link that is being replaced is the system’s. The note for 136 says both, and leaves to 136 what its callers do with `NotFound` in a reload. The advice for 232 and 302 becomes a condition on the operator: no symbolic link on the path of a secrets file or of a source is replaced while the daemon runs; the file itself is replaced by a rename. The note for 115 names that condition, and does not state it as a fact. Section 3.4 is marked as read from the sources, with the files and lines, and what stays unverified is named (point 1). The sources are in the worktree, so the designer needs no network: `target/dr1-026/kernel-v7.0/`.

**2. The one fact that supports or refutes the assumption A1 is left to a step of CI that the task puts out of scope.**

Where: specification, section 1 (“Out of scope: a step of the check job”), 3.6 (first row), 9.2 (third point), W1 (last sentence), section 13, point 2. Against: the task as given (it gets one Linux run; nothing in the loop runs Linux); `CLAUDE.md`, “Push once per task”.

What is wrong. Whether the temporary folder of the runner is on ext4 decides whether the mechanism can be the cause at all, and the processors and the kernel decide how to read the counts. As designed, the one run prints them only if someone else changes CI first. If section 9.3 sends the task back to design, that pass starts as blind as this one.

What resolves it. The swap support prints the facts itself, on Linux, once per run of the target, in one line directly to standard error: the kernel release (`/proc/sys/kernel/osrelease`), the processors (`std::thread::available_parallelism()`), and the mount that holds the temporary folder of a round, with its mount point, its file system type and its options (`/proc/self/mountinfo`). Only `std`, no `cfg`, no new dependency, no change of CI; a read that fails prints its error as text and fails nothing. T1 of 135 and the header of `main.rs` (lines 15 to 20) say that a test reads nothing outside its folder, so each gets one sentence more, and case 56 expects the line. The last sentence of W1 and point 2 of section 13 can then go.

**3. Statement P2 and case 56 ask the publishing session to write into `notes.md` after the push.**

Where: specification, P2 (“copies the four lines into `notes.md` and into its report”), 9.3 (first row: “The counts are in `notes.md`”); test case 56. Against: `CLAUDE.md`, “Push once per task” (“Never push for any other reason”), “Merge”.

What is wrong. The lines exist only after the check of the pull request has run. A commit made then reaches main only by a second push, which the rule forbids for anything but a fix, or it is lost with the worktree. The case cannot be met as written.

What resolves it. The four lines, the count of (c) and the line of finding 2 go into the report of the publishing session, and the main session records them on the board or in its report, where 9.4 already wants a line. `notes.md` is not named.

### P3, for the backlog

4. **The Linux branch of `folder_on_linux` is held by reading alone** (case 49; S5). It never runs on macOS, and on Linux only when the rare answer comes. A small test in `swapped.rs` that gives the function a built `Seen` (the answer (c), another kind, another path) and expects `Some(2)` on Linux and `None` on macOS would run the branch in the one Linux run whether or not the answer comes. My stand-in run shows the branch right as the diff has it (below), so this is a guard for the author’s copy, not a doubt about the text.
5. **The answer (c) has no bound** (S1, S2, D3). A function that answers `Folder` only on Linux, only through a followed link and only now and then would pass. Nothing in `open.rs` can do that, so the hole is in theory only; a cap, such as one in a hundred calls of a round, or a sentence in 9.4 that a count far above the one of the failing run (one in about 14 000 calls) is a finding, closes it.
6. **The line of D6 is written in several pieces** (section 6.2; `impl Drop for Passed`). `writeln!` on the unbuffered standard error is one write for each piece, so a line of the test runner on standard output can land inside it in a log that joins both. I saw no split in 68 lines. Building a `String` and writing it once removes the chance; case 52 searches for these lines.
7. **Section 9.3 has no row for a round that fails in its own setup**: the start of a round, or a swapper that ends with an error (S7, S9). It names no answer, so the standing rule does not cover it. One row: not rerun, a finding against the test support, with the error.
8. **The 99.8 % of section 9.2 rests on an equal chance for every round.** Both failures fell in one run of seven, which speaks for a rate that depends on the host. The section says so itself; the honest reason for 20 is the budget, about 2 to 4 s on the runner. If the rate of the failing run holds, 40 rounds meet (c) about 57 times; on a quiet host they may meet it never.
9. **“The system was seen to open a folder”** (section 5, 8.1 (b) and (i), swap-2, swapped-2). Seen is the answer; that the open succeeded on a folder is place A, an inference that the sources support. And “the next call is right” holds only for a call that meets no replacement.
10. **D2, first rejected change**: “a caller that names a real folder would pay for a second open” is weak, since that is an error path. The other reasons carry the rejection.
11. **135, section 7, “Load”** (line 267) still says “The three cases may run at the same time”; there are four after this task. Not in section 8.
12. **The notes of section 10 for 136 are on no branch but this one until the merge.** A designer of 136 who starts before it must be given this specification by the main session.

## The eight points

**1. Is the verdict carried by section 3? Yes, and by more than section 3 claims.**

The function, path by path (`crates/pero-platform/src/open.rs`, lines 173 to 231):

- The open (`O_NONBLOCK | O_NOCTTY`, plus `O_NOFOLLOW` for `Refuse`) succeeds, and `look` asks the handle. `Folder` comes here only when the system says the handle is a directory (place A, line 219). The function holds the handle in a `File` from the open to the question and asks nothing of the path. It cannot make this answer; it can only pass it on.
- The open fails, and one question about the path chooses the error (place B, line 188: `metadata` for `Follow`, `symlink_metadata` for `Refuse`). `Folder` comes here only when the open of a link to a file or a pipe failed first and the system then calls the path a directory. That needs two wrong answers of the system in a row.
- No other line makes an `EntryKind`. The file has no `cfg`, and the same lines never gave the answer on macOS, in about 11 million calls by the count of section 2.

What I checked beyond the design. Section 3.4 is from the designer’s memory. I read the sources of Linux at the tag v7.0 and at today’s master (7.4), fetched from the public mirror of the kernel on GitHub; no test needs the network. Both show the same:

- `fs/namei.c`, `pick_link` (v7.0, lines 2004 to 2084). In the lockless walk the body of the link is read with `res = READ_ONCE(inode->i_link)` (line 2055) and then byte by byte, with no hold on the inode. An empty body ends in `all_done: // pure jump` (line 2081): the walk stays in the folder that holds the link. A body that is `/` and then nothing leaves it at the root.
- `fs/ext4/inode.c`, `ext4_evict_inode` (v7.0, lines 255 to 263): `if (ext4_inode_is_fast_symlink(inode)) memset(EXT4_I(inode)->i_data, 0, …)`, with the comment “Erase i_data so that it becomes a valid empty block map”. `fs/ext4/namei.c`, `ext4_symlink`: a body of up to 59 bytes is kept in those `i_data`, and `i_link` points into them.
- `fs/dcache.c`, `dentry_unlink_inode`: the inode of the replaced link is given up at once, with no wait for the readers. Only the memory of the inode is freed late; its content is erased early.
- `fs/namei.c`, `open_last_lookups` (v7.0, lines 4621 to 4624) and `legitimize_links` (lines 882 to 897): the link at the last component is put away before the last step and is never checked again. While it is still held, every lookup that misses falls back to the careful walk, which fails the check of the link and starts again.
- `fs/namei.c`, `link_path_walk` (v7.0, from line 2575): for a link in a folder above the last component, an empty body returns no link to follow, the link is put away, and the walk goes on with the rest of the path from where it stands. This is the ground of finding 1.
- `mm/shmem.c`: tmpfs keeps a short body in memory of its own, freed only after the readers. It would not show the answer.

What follows for the test. The name `t/p` is the link, so the wrong ends are two: the empty body, which opens `t`, and the body `/`, which opens the root. Both opens succeed and both are folders. So it was place A, and for this layout `Folder` is the only wrong answer, which is what was seen: a folder, only with `Follow`, rarely, never on macOS. Case 43 never reads the body of the link (`O_NOFOLLOW`), and it passed.

What stays unverified, and I weigh it so. Nothing was reproduced. Ubuntu builds its kernel from 7.0 with patches of its own, which I did not read. The image of the runner says its kernel is `7.0.0-1024-azure` (AWS: `7.0.0-1021-aws`), and its build script masks `tmp.mount` to “keep /tmp on the root disk” (the readme and `configure-environment.sh` of `actions/runner-images` at the tag `ubuntu26/20261214.36`); that the root disk is ext4 is usual for these images and is printed nowhere I read. That the erasing runs from front to back is my reading of a 60 byte `memset`; with another order a cut inside the body is thinkable. I did not look whether the defect is known upstream.

Should the function guard? It could only open again when a followed path gives a folder. That breaks O8 of 135, promises nothing, and does nothing for a link in a folder above. I agree with D2.

**2. Does a third answer on Linux agree with the rule of 135, the concept and the platform rule? Yes. It hides no weakness of the function; it does touch a real weakness of the system, which the texts must state exactly.**

- The rule of 135 names two verdicts and the way for the second, a change through specification review. This is that way, and the words of the rule stay in `main.rs`.
- The concept: the allowed answer is a refusal. Nothing is read, nothing is handed out, the daemon is not held.
- The platform rule: no `cfg` and no system call leave `pero-platform`. The test asks `Platform::current()`, and both branches compile on both systems; clippy for the Linux target passes on the changed files.
- Is loosening the easy way out? Here it is the right one. The test’s expectation was the unverified row of section 14 of 135, and the run showed it wrong. The sources predict exactly this answer for this layout and no other, and case 44 keeps the strict check where `rename(2)` does hold.
- Point 5 of the designer’s list, the secrets file behind a link. As written it is not real: through a link at the last component only a folder is reached, never another file. What is real, by the sources and not by a run, is the link in a folder above (finding 1): for one read the daemon can get `NotFound`, or the file of the same name in the folder of the link or under `/`. I do not rate it P0 for this task, for three reasons. Whoever can replace that link can point it at any file by intent, so the instant gives nobody a file they could not already name. The owner and mode checks of 136 are made on the handle, so they hold for whatever was opened. And the concept already says that those who share a daemon trust each other. The function cannot see it and cannot guard against it without refusing every link on the path, which is a decision of 136 and of the person. But a comment that says “a folder, nothing is handed out” is then not an answer, as the main session says: the design must state the case exactly and hand it to 136, 232 and 302. That is finding 1.

**3. Is the allowed answer narrow enough? Yes.** Staged shapes, each run against the changed target; “Linux” is the Linux branch of the test, chosen in a stand-in of `Platform`, on this Mac.

| Shape of a wrong function | Linux branch | macOS branch |
| --- | --- | --- |
| The real function | 4 cases pass, (c) 0 times | pass, 13 of 13 runs |
| `Folder`, now and then, for a followed link at `t/p`: the answer of Linux itself | Allowed: 24 and 25 pass and count (c) 132 and 134 times; 43 and 44 untouched | 24 and 25 fail at the first one |
| `Folder`, now and then, for any path, a regular file too | 44 fails (call 2 121) | 24, 25 and 44 fail |
| `Folder` with another path than `t/p` | 24 and 25 fail | fails, by reading: the branch answers `None` |
| `Io` with `NotFound`, now and then, for a link | 24 and 25 fail | fails, by reading |
| `Refuse` follows the last link | 43 fails at call 1 | fails, by reading; the proof of 135 |
| `Folder` always for a link | 24 fails by the watchdog after 60 s: (a) and (b) 0 times | fails at call 1 |
| `Folder` for a pipe behind a link | 25 fails by the watchdog after 60 s: (b) 0 times | fails at the first one |
| Values taken from the path | not run again; the judges of (a) and (b) are unchanged | the designer’s runs, 10 of 10 |

The one shape that passes is finding 5.

**4. Case 44 and the rounds. Sound.** A hard link has no body to read: the name is the inode of the file, and the lockless walk checks that entry again before the open. The mechanism cannot arise, so two answers on both systems is right, and a third answer there would refute D1. 20 rounds is a number of the budget, not of a chance (finding 8). On the runner a round took about 0.1 s, so the target grows to a few seconds, in a job with a limit of 30 minutes; each round keeps its own watchdog of 60 s, about 600 times its length. On this Mac, under a load of 7, the four cases took 3.0 to 3.2 s with 2 rounds, and 31 s with the 20 rounds forced, which is why macOS runs 2. The line goes to `std::io::stderr()` directly and showed in every passing run (finding 6 for its one weakness).

**5. Section 9.3. Sound, and it is not “rerun”.** Every outcome has a meaning and a way: merge, back to design, or a P0 against the function. Only the watchdog with all numbers rising is run again, once. Whether the loop stalls depends on whether a second design pass has facts, which is finding 2; with that line in the log, each run of Linux tells the next pass what it ran on. One row is missing (finding 7).

**6. A diagnostic in this task: yes, printed by the test itself.** Finding 2. It costs a few dozen lines of test support and no change of CI, and it makes the one Linux run answer the first row of 3.6.

**7. The frozen change. Exact.**

- `git apply --check` of `frozen-change.diff` against 18f3b9d: exit 0.
- Applied to a byte copy and compared: three files, 225 lines added and 36 removed (`main.rs` +7/−5, `support/swap.rs` +122/−20, `swapped.rs` +96/−11), the numbers of sections 6 and 12.
- Every removed line is one of main-1 to main-3, swap-1 to swap-13 and swapped-1 to swapped-9. Nothing else in the target changes: the floors, the ends of the reader, `Seen`, `Judge`, `Plan`, the guard `Round`, the swapper and the reader are as they were.
- A script counted every quoted text: each “old” text of sections 5, 6 and 8 stands exactly once in its file at 18f3b9d, and each literal “new” text of section 6 exactly once in the changed copy.
- The amendments of 135 name their lines, give the old and the new text, mark the new text as “Text of 026”, and both pointer paragraphs say that it holds from the merge of 026 (M3). Finding 11 is the one sentence they miss.
- The changed target builds with no warning; `cargo clippy --all-targets -- -D warnings` with the `clippy.toml` of the worktree passes for this host and for `x86_64-unknown-linux-gnu`; `rustfmt --check` passes.

Findings 1 and 2 will change lines of this list: the comment texts, T1, and the added line.

**8. The statement for 136. Right.** The interface does not change, so its design may start; its acceptance tests wait for the merge, because the texts of 135 change with it. Its draft cases 105 to 107 move a link at the last component, so the two ways of section 10 are the right ones: allow `Folder` on Linux, or move the files by hard links. Two things to add: what finding 1 changes in the note, and finding 12.

## The rest of the role’s list

- Nothing of the second or third wave is built. No new dependency. The task stays in `pero-platform`, its target and the documents of 135, as 021 and 019 did for 013 and 012, and fits one pull request.
- The assumptions A1 to A8 and the five points for the person are in `docs/open-questions.md`. None contradicts the concept.
- The test cases cover every statement of section 7; S5 on Linux is covered by reading only (finding 4), and P2 cannot be met as written (finding 3).
- Compatible with what is merged: no type, signature or behaviour of 135 changes. I found no merged product code that replaces a symbolic link itself; the state store replaces regular files by a rename, which is what case 44 now watches on Linux.

## What I ran

All on this Mac (Darwin, arm64), as an ordinary user, in a scratch workspace under `target/dr1-026/` that builds a copy of the frozen target with `frozen-change.diff` applied, against the real `pero-platform` by path. Every test binary ran under an alarm. No file under `tests/` or `crates/` was touched.

- The four swap cases with the real function on the macOS branch: 13 of 13 runs passed, 3 with the stand-in of `Platform` and 10 with the real one, 2.96 to 3.11 s each; every case printed its line with `2 of 2 rounds passed`, and (c) was counted 0 times.
- The whole changed target with the real `Platform`, twice: 26 passed and 2 failed both times. The two are case 14 (its socket path under the scratch folder is too long) and case 26 (it reads the crate source by a path of the real acceptance crate): reasons of the scratch layout, as the designer reported.
- The Linux branch of the test with the real function: 4 passed in 31 s, `20 of 20 rounds passed`.
- The staged shapes of point 3. The stand-in changes only what `Platform::current()` answers and, on request, the answer of the call; nothing in `pero-platform` was changed, and no process id, signal code or target of a signal was touched.
- A round that fails late: case 24 failed in round 2 and printed `1 of 2 rounds passed`; case 44 on the Linux branch failed in round 7 and printed `6 of 20 rounds passed` (S8).
- Afterwards `pgrep -fl platform_open` printed nothing and the temporary folder of the runs was empty. Nothing was killed.

## What did not run

- Anything on Linux. The mechanism is read from sources, not reproduced.
- `scripts/check.sh`, and the changed target in its real place: both would need a changed frozen file. They are the cases 52 to 55.
- The designer’s own wrong shapes (values from the path): not run again.
- Nothing as the user id 0, no container, no virtual machine.

## For the person

1. **This looks like a defect of the kernel, worth a report upstream.** ext4 erases the body of a short symbolic link when its inode is given up, while a lockless path walk may still read it. It stands in v7.0 and in today’s master. I did not search whether it is known.
2. **May a secrets file or a source lie behind a symbolic link that is replaced while the daemon runs**, such as the `current` link of a deploy? On Linux one read can then miss or meet another file. A decision for 136, 232 and 302; the function cannot guard against it.
3. **A Linux host still settles it in minutes**, and the prediction is now sharp: on ext4 the folder that is opened is `t` or `/`; on tmpfs, or with link targets of 60 bytes and more, the answer never comes.
4. **The step in CI is not needed** if the test prints the facts itself (finding 2).

## Leftovers

`target/dr1-026/` in the worktree: the scratch workspace with its build output, the fetched kernel and runner image files, the outputs of the runs and an empty `tmp/`. It is ignored by git and was left in place; `cargo clean` does not reach the fetched files. `target/design1-026/` and `target/evidence-026/` were only read. No process is left.
