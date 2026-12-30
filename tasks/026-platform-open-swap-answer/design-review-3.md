Verdict: approved

# 026-platform-open-swap-answer: design review 3

Reviewed: the change `git diff 794b1f7 084da5f` (`spec.md`, `test-cases.md`, `notes.md` with “Design 3”, and the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`) and the documents as they stand at 084da5f; against `design-review-2.md`, `CLAUDE.md`, the closed task 135 (`spec.md`, `test-cases.md`, `draft-136.md`), `crates/pero-platform/src/open.rs` and the frozen target `tests/acceptance/tests/platform_open/` at main 18f3b9d, and the kernel sources that review 1 left in `target/dr1-026/kernel-v7.0/`.

In short. Finding 1 of review 2 is closed: the two sentences have an old and a new text, and so has the clause of C1. A search of my own found no other sentence that makes the claim. The frozen change and section 6 are those of iteration 2, byte for byte. The change opened nothing. No P0, no P1 and no P2 is open. Three P3 findings go to the backlog, each with an owner.

## Finding 1 of review 2 (P2): closed

**The pairs.** Every old text of sections 5, 8.1 and 8.2 stands exactly once in its file at 18f3b9d; I counted them with a script of my own (`target/dr3-026/blocks3.py`, `apply82.py`), the three new ones included:

- Section 5, the first place: `crates/pero-platform/src/open.rs`, lines 160 to 162. “a file that is handed out is never affected” becomes “A file that is handed out is always the file that the system opened, with the values and the bytes of that one file”, with a pointer to the third limit.
- 8.1 (m): 135, `spec.md`, line 335. “No `Ok` is affected.” becomes the sentence of K5 and a pointer to the next point.
- 8.1 (n): 135, `spec.md`, line 228, C1. “the one that the path named at the open” becomes “the one that the system opened for the path”, and one sentence says when that is the file that the path names.

**The comment as one text.** I applied the two pairs of section 5 to a copy of `open.rs`. The diff is 15 added and 3 removed lines, all lines of the documentation comment of `open_regular`, as section 5, section 12 and case 46 say; the longest line stays at 94 characters. Read from top to bottom the comment is consistent: the second paragraph says what always holds (the values and the bytes are of the one file that the system opened) and points to the third limit; the third limit says what was seen, marks what is read from the sources, and ends with what meets none of it. Nothing in it now says that a file that is handed out cannot be affected. In a scratch crate with the lints of the workspace and the `clippy.toml` of the worktree the amended file is clean under `cargo clippy --all-targets -- -D warnings` for this host and for `x86_64-unknown-linux-gnu`, under `cargo doc` with warnings denied, and under `rustfmt --check`; its three unit tests pass. It holds none of the texts that the frozen case 26 of 135 forbids.

**The specification of 135 as it will stand.** I applied the fourteen places of 8.1 to a copy and read the whole file. `never touched`, `is affected` and `named at the open` stand once each, and each inside a mark “(Text of 026: …)” that quotes the old words, as case 48 now asks. K5, C1, the point of section 12 on the kind in an error and the new point after it say the same thing: an `Ok` is the file that the system opened. The test cases of 135 with the places of 8.2 applied hold no sentence of the claim either.

**A search of my own.** Beside the designer’s list in `notes.md`, “Design 3”:

- Every tracked file, outside this folder, for `never affected`, `not affected`, `is affected`, `never touched`, `not touched`, `unaffected`, `untouched` and “No `Ok` is”: 166 hits. Three of them make the claim, and those are the three that are amended (`open.rs` 162; 135 `spec.md` 179 and 335); the others are about other things or, in the history of 135, about a path or a target that is left as it is.
- Every tracked file for the claim in other words (“the one before or the one after”, “the entry before or”, “at every moment”, “what it leads to is opened”, “the file that the path names”, “named at”, “is not fixed”): beyond the amended places only `draft-136.md`, line 75, which the designer lists, and two static descriptions that the list does not name. These are `open.rs`, line 23, the comment of `LastLink::Follow` (“The link is followed: what it leads to is opened”), with its copy in 135, `spec.md`, line 69; and K3 of 135, line 177 (“the kind is that of what the link leads to”). Both say what an option and a kind mean when nothing changes the path, as K1 does under its heading. K5 is the statement for a path that changes, and the comment of the function carries the limit. They are not the claim, and I do not ask to change them.
- The comments of the ten files of the frozen target as they stand after the diff, and every other comment of `open.rs` and of `lib.rs`: the sentences on “the very file” and “of the handle” are V4 and stay true; none says which file the system opens.
- The specifications of other tasks that name 135 (112, 132, 134): they speak of their own reads, a look and then an open, and say of a changed path that the result “is not fixed”.

The list in `notes.md` is accurate in every row that I compared with its file.

## The two sentences that are not amended

- **`draft-136.md`, line 75, CS2** (“the one before or the one after”). Acceptable as it is done. By its own header the draft is no specification, binds nobody and is not kept up to date, and where it and the specification of 135 disagree the specification is right. The sentence is named where it binds: in the note for 136 of the specification of 135 (8.1 (g)) and in section 10, both of which say that 136 does not take it over as it stands. What is left is a matter of words for the design of 136 (P3, finding 1 below).
- **A13 of 135 in `docs/open-questions.md`** (“A correct function cannot fail them”). Acceptable, and no finding. It is a sentence about the tests and not about an `Ok`; the section is the record of 135, and a task writes only its own section (W1). A3 of the section of 026, in the same file, names the one exception, and the specification of 135 itself is amended at that sentence since iteration 1 (8.1 (d)).

## The minor findings of review 2

| Finding | State |
| --- | --- |
| 2. The clause of C1 | Closed: 8.1 (n) |
| 3. Case 59 against “the last matching line” | Open, in section 14 as backlog (finding 3 below) |
| 4. The row of 9.3 for another file system | Closed: any type other than ext4, whether or not (c) came |
| 5. “Replaced or removed” | Closed. I compared the lines that D10 cites with the sources: `fs/namei.c`, `vfs_unlink` at line 5450 and the call of `d_delete_notify` at line 5491; `fs/dcache.c`, `d_delete` at lines 2517 to 2536 with `dentry_unlink_inode` at line 2530. All are right, and the texts mark it as read and not seen |
| 6. How the judges call `folder_on_linux` | The words of case 49 name both checks. A test of it stays in section 14 (finding 3 below) |
| 7. The pointer paragraph of 8.2 (a) | Closed |
| 8. Three layouts of the line of the system | Open, said in section 14 (finding 3 below) |

## Findings

### P0

None.

### P1

None.

### P2

None.

### P3, for the backlog

1. **CS2 of `draft-136.md` (line 75) still says “the one before or the one after”.** Reference: 8.1 (g); section 10; D10. Owner: the designer of 136-config-open, whose specification replaces the draft. The statement of 136 that takes the place of CS2 says that the file is the one that the system opened, and names the condition on the operator. The main session gives that designer the specification of 026 if 136 starts before the merge, as section 10 says.
2. **Two texts of 135 do not yet carry “or removed” or the condition.** K5 (8.1 (b)) and the pointer sentences of the first place of section 5, of 8.1 (m) and of 8.1 (n) say “replaced” where the condition says “replaced or removed”; the texts they point to name both. And the note of 135 for 232 and 302 (135, `spec.md`, line 321 at main) speaks of who may write the folders and not of the condition, which stands in the new point of section 12 and in section 10 of this specification. Reference: D10; section 10. Owner: the designer of 136, to whom that note hands its final words, and after it 232-ops-install and 302-readme, which state the condition to the operator.
3. **The three findings that section 14 keeps: case 59 does not hold “the longest mount point”, the index of the judges is held by reading alone, and the line of the system can name another mount in three layouts.** Reference: section 14; S13; case 49; review 2, findings 3, 6 and 8. Each changes lines of the frozen target. Owner: the main session, as one backlog task of `pero-platform` for the test support of `platform_open`, made through specification review by the acceptance test author. If the Linux run sends 026 back to design by section 9.3, that pass takes them with it.

## The frozen change and section 6

Unchanged. `frozen-change.diff` is byte-equal to the file of e8bdf85 that review 2 ran (`cmp`, and `git diff --quiet e8bdf85 HEAD`). `git apply --check` passes against the tree, and `git apply --numstat` gives 15 and 7, 205 and 20, 220 and 11. Section 6 of the specification is equal to the text of e8bdf85, by a comparison of my own. The commit changed four files and no file under `tests/` or `crates/`. So the runs of review 2 stand, and I ran no test of the target again. The 30 tests and the 20 test cases are the same; iteration 3 changed only the words of the cases 46, 48 and 49.

## Nothing new

- The words on a link that is removed are right by the sources and are marked as read and not seen, in D10, in the third limit, in 8.1 (i) and in A9.
- The pointer paragraph of 8.1 (a) names C1 and the point of section 12. The point that (m) changes still begins with the words by which (i) finds its place, so the two can be applied in either order.
- F2, case 46 and case 48 now ask for the absence of the claim and not only for the new texts, so a developer or a code reviewer cannot pass with the old sentence left in.
- `docs/open-questions.md` changed only inside the section of 026.

## What I ran

All in `target/dr3-026/` of the worktree, every command under a time limit, nothing as the user 0, nothing on Linux.

- `blocks3.py` and `apply82.py`: the counts of the old texts, the amended copies of `open.rs`, of the specification of 135 and of its test cases, and the comparison of section 6.
- The scratch crate `doc-check/` with the amended `open.rs`: clippy for both targets, `cargo doc` with warnings denied, `rustfmt --check`, and its unit tests (3 passed), with the toolchain of the worktree, 1.101.0.
- The searches named above, with their outputs in `target/dr3-026/out/`.

Not run: the target `platform_open`, because nothing it is built from changed; `scripts/check.sh`; anything on Linux. The first Linux run is still the check of the pull request, and section 9.3 says what follows from it.

## For the person

1. By the sources this is a defect of the Linux kernel, worth a report upstream after a reproduction on a Linux host. Nobody here checked whether it is known.
2. May a secrets file or a source lie behind a symbolic link that is replaced or removed while the daemon runs, such as the `current` link of a deploy? The design answers with a condition on the operator and hands the decision to 136, 232 and 302.
3. A Linux host would still settle the cause in minutes (specification, 3.6). The loop has none.
4. No step in CI is needed.

## Leftovers

- `target/dr3-026/` (88 MB: three scripts, the scratch crate with its build output, the outputs, an empty `tmp/`), `target/dr2-026/` (about 460 MB) and `target/dr1-026/` (about 440 MB), all ignored by git and left in place. `cargo clean` does not remove them; they go with the worktree or are for the person.
- The designer’s `target/design1-026/`, `target/design2-026/`, `target/design3-026/` and `target/evidence-026/` were only read.
- No process is left. Nothing was killed, and no `rm` was run.
