# 026-platform-open-swap-answer: notes

## Work in progress (paused)

Design, iteration 1. The person paused the loop on 2026-12-30; the design stopped before the
two files were finished. `spec.md` and `test-cases.md` are drafts, marked at the top as not
ready for review. Nothing under `crates/`, `tests/`, `docs/` or another task's folder was
changed. A session that resumes has no memory of this one: everything it needs is below, in
the two drafts and in `draft-frozen-change.diff`.

### What is settled

1. **The verdict.** A wrong expectation on Linux, not a fault of the function (spec, D1). It
   rests on reading and elimination, not on a reproduction.
2. **The function does not change** (D2). Only the documentation comment of `open_regular`
   gains the limit. Opening again after a `Folder` answer, comparing with the path, and
   resolving links in user space were considered and rejected, with the reasons in D2.
3. **The frozen tests change** (D3 to D7): the cases 24 and 25 allow a third answer,
   `NotRegular(Folder)` with the path `t/p`, on Linux only; a new strict case 44 moves two
   regular files by hard links; every swap case is 20 rounds on Linux and 2 on macOS, read
   from `pero_platform::Platform::current()`; every case writes one line of numbers to
   standard error in every run. The exact change is `draft-frozen-change.diff` in this folder:
   a unified diff of `main.rs`, `support/swap.rs` and `swapped.rs` of
   `tests/acceptance/tests/platform_open/` against main 18f3b9d. It was built, linted,
   formatted and run on macOS (below).
4. **135 is amended, holding from the merge of 026** (D8). The places are listed in section 8
   of the draft; the texts are not written.
5. **The notes for 112, the state store, `pero-config`, 136, 115 and 018** (spec, section 10).
   The design of 136 may start before 026 is merged; its acceptance tests may not.

### The cause of `NotRegular { kind: Folder }` in the cases 24 and 25, and how sure

Sure, by reading the code and the logs:

- `Folder` arises in `open_regular` only when the system reports a directory: for the handle
  after a successful open (place A, `look`), or for the path in the one question after a
  failed open (place B, O7). The log cannot tell the two apart.
- The test support never makes a directory at `t/p` or `t/next` and never a link to one. The
  bodies of the links are fixed absolute paths of a regular file or a named pipe.
- Both failing cases follow a symbolic link that is being replaced by a rename. Case 43, which
  never follows the last link, passed in the same run.
- The function has no `cfg`; the same code never gave the answer on macOS.

Fairly sure, by elimination and not by a run: the system, Linux, resolved the link `t/p` to a
directory while the link was being replaced; most likely the open itself succeeded on a
directory (place A).

Not sure, from memory of kernel sources that were not available to check: the lockless path
walk reads the body of the link after validating the directory entry, and ext4 erases the body
of a short link, which lives in the inode, when the replaced link's inode is evicted. A
delayed reader then sees an empty or a cut body and lands on the folder of the link or on a
folder above the target. This fits everything seen (a folder and nothing else; only with
`Follow`; rare; likelier on a slow host; never on macOS), but fitting is not showing.

Unknown: the file system of `/tmp` on the runner, the kernel, the preemption model; place A or
B; which folder was opened; whether the answer is a chance of every run or a property of the
host (both failures were in one run of seven, on the slowest of three runners compared);
whether `Folder` is the only wrong answer; whether the answer can come without a link.

The runner facts read from `target/evidence-026/` (recheck when the text is made final): the
failing run 52703623407 ran in Azure westus; the passing runs in AWS us-east-1 (52702606265)
and Azure westus3 (52698762829); all three print the image `ubuntu-26.04` version
`20261214.36.1`, Ubuntu 26.04.1 LTS, provisioner "Hosted Compute Agent" 20261207.648. The task
message named 20261207.648 as the image version; the logs give it as the provisioner's. None
prints the kernel, the file system or the processor count. Durations of clippy, build, test
build: 9.89, 8.50, 44.71 s in the failing run; 6.93, 6.59, 31.55 s and 9.67, 8.90, 38.58 s in
the passing ones. `platform_group_members`: 1.68 s against 1.17 and 1.21 s. `platform_open`:
0.17 s (cut short by the failures) against 0.11 and 0.12 s.

### What is still open

1. Section 6 of the specification in the form the task asks for: every changed frozen line
   with its file, its line at 18f3b9d, the old text, the new text and why it cannot be
   avoided. The source is `draft-frozen-change.diff`.
2. Section 8: the exact old and new texts of the amendments of
   `tasks/135-config-secrets-open/spec.md` and `test-cases.md`, with the marks "holds from the
   merge of 026", and the statements (M) that the closed files hold exactly those texts.
3. The final text of the documentation comment of `open_regular` (a draft is in section 5).
4. Whether a new unit test is needed. Draft answer: no; the unit test of case 28 and the
   acceptance cases 12 (b) and 16 of 135 already pin what the function answers when the system
   calls a handle or a path a folder.
5. The statements P (what the publish run must show and who records it) and their cases; the
   coverage table of `test-cases.md`; the final count by kind.
6. The section `## 026-platform-open-swap-answer` of `docs/open-questions.md`: the assumptions
   A1 to A7 and the list for the person (drafted in section 13 of the specification; the file
   itself is untouched).
7. A last reading of both files against the five points of the task message and the rules of
   `CLAUDE.md` ("Tests and time", "Platform module", T4 of 135).

### Next steps, in order

1. Read this section, the two drafts and `draft-frozen-change.diff`. Check that
   `target/design1-026/` still exists; if it does not, nothing has to be rerun for the design,
   the numbers below stand.
2. Recheck the runner facts above against the three logs in `target/evidence-026/`.
3. Write section 6 from the diff, with the line numbers at 18f3b9d (read the three files of
   `tests/acceptance/tests/platform_open/` in the worktree for the numbers).
4. Read `tasks/135-config-secrets-open/spec.md` (K5, section 7 point 3, T4, sections 11, 12,
   14, W5) and `test-cases.md` (the convention "The swap", rows 24, 25, 43, "What only one
   system can check", coverage, count) and write section 8 with exact texts, following how
   021 and 019 marked closed specifications.
5. Finish sections 5, 7 and 9 (statements M and P), then `test-cases.md` with the coverage.
6. Append the section to `docs/open-questions.md`.
7. Remove the marks "work in progress" from both files, replace this section of the notes by
   "Design, iteration 1", decide whether `draft-frozen-change.diff` stays as an appendix of
   the specification or is removed with `git rm`, and commit.

### What was run

All on this Mac (Darwin 27.3, arm64, 12 processors, an ordinary user, load average between 2.5
and 25), every program under `perl -e 'alarm shift; exec @ARGV' 300`, with `TMPDIR` set to
`target/design1-026/tmp`. Nothing ran on Linux, nothing as the user 0, nothing used the
network, no container tool was started.

The scratch workspace `target/design1-026/ws/` holds a stand-in crate with the library name
`pero_platform` whose `open_regular` calls the real crate, or, when the environment variable
`P026_FAULT` is set, a wrong shape of it (only for `Follow`):

- `look_nowait_look`: open, look at the handle, then take the values from a second look at
  the path.
- `look_wait_look`: the same, with an open that may wait.
- `look_wait_handle`: an open that may wait, values from the handle.
- `nowait_path`: open without waiting, values from the path only.

and a stand-in acceptance crate whose test target is the frozen `platform_open`, changed by
`target/design1-026/apply.py` from a byte copy of the files at 18f3b9d.

Results:

- The unchanged target in the scratch build: the three swap cases passed, 1.07 s.
- First layout (the cases 24 and 25 by hard links, a new case 44 by links, 10 rounds each):
  passed, but 11.32 s, 11.28 s, 6.86 s and 4.71 s for the four cases alone and 16.27 s
  together; `look_nowait_look` was caught by the hard-link case 24 at the calls 19 to 630 and
  by the hard-link case 25 at the calls 14 to 8 294 and once only at call 48 871, by the link
  case at the calls 11 to 72. Rejected for that reason.
- Final layout (the diff in this folder): the build gave no warning;
  `cargo clippy -p pero-acceptance --all-targets -- -D warnings` with the `clippy.toml` of the
  worktree and `rustfmt --edition 2024 --check` both ended with 0.
- Final layout, the real function, each case alone with 2 rounds: case 24 in 0.90 s (40 000
  calls, 6 883 moves, 0 times (c)); case 25 in 0.95 s; case 43 in 1.36 s; case 44 in 1.37 s
  (40 000 calls, 2 450 moves). The four together, 30 times: 30 of 30 passed (240 rounds),
  mostly 2.94 to 3.10 s, the slowest 4.18 s.
- Final layout against the wrong shapes, 10 runs each unless said, every failure in the first
  round:
  - `look_nowait_look` against case 44: failed by an answer at the calls 36 to 909.
  - `nowait_path`: against 44 at the calls 14 to 48, against 24 at 5 to 26, against 25 at 9
    to 29.
  - `look_wait_look`: against 44 at the calls 32 to 340, against 24 at 6 to 91; against 25,
    2 runs, both ended by the watchdog after 60.01 and 60.03 s (the reader is held in the
    open of the pipe).
  - `look_wait_handle`: against 24 and against 44, 2 runs each, passed, as it must (its values
    are of the handle); against 25, 2 runs, both ended by the watchdog after 60.01 s.

Not run: `scripts/check.sh`; the wrong shapes under a staged heavy load; anything on Linux.

### Scratch and leftovers

- `target/design1-026/`, 290 MB, ignored by git: the scratch workspace with its own build
  output, `apply.py`, `run-faults.sh`, `orig-platform_open/` (the byte copy of the frozen
  target at 18f3b9d), `out/` (outputs, `frozen-change.diff`, `faults-summary-1.txt`,
  `faults-summary-2.txt`) and the empty `tmp/`. Left in place for the resume; nothing in it
  has to be removed with `rm`, the main session removes it with the worktree.
- `target/evidence-026/`, 1.2 MB: the three logs, only read.
- Processes: after the last run ended, `pgrep -fl "platform_open|run-faults|design1-026"`
  printed nothing. Nothing was killed.
