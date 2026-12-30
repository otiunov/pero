# 026-platform-open-swap-answer: notes

## Design 1

Design, iteration 1. It was paused by the person on 2026-12-30 with a draft (commit 0a91359) and finished after the resume. The result is `spec.md`, `test-cases.md`, `frozen-change.diff` and the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`. No file under `crates/` or `tests/` and no file of another task’s folder was changed by the design.

### The verdict in short

A wrong expectation on Linux, not a fault of the function. The cause is not established: the verdict rests on reading and elimination, not on a reproduction (specification, section 3). The function does not change. The frozen cases 24 and 25 allow one answer more on Linux, a new strict case 44 moves two files by hard links, every swap case is 20 rounds on Linux and 2 on macOS, and every case prints its numbers in every run.

### What was read

`CLAUDE.md`; the role file; all of `tasks/135-config-secrets-open/` (the specification, the test cases, both design reviews, the code review, the integration report, the notes, `draft-136.md`); `crates/pero-platform/src/open.rs`, `src/sys/mod.rs`, `src/os.rs`, `src/lib.rs`; the frozen target `tests/acceptance/tests/platform_open/` with `support/swap.rs`; `tests/acceptance/src/wait.rs`; `.github/workflows/check.yml` and `scripts/check.sh`; how 021 marked 013 and 019 marked 012; the concept, “Secrets”; the three logs in `target/evidence-026/`.

### The runner, from the three logs

Settled from the groups at the top of each log; the table is in section 2 of the specification. “Runner Image Provisioner” is `Hosted Compute Agent`, Version 20261207.648, in all three. “Runner Image” is Image `ubuntu-26.04`, Version 20261214.36.1, in all three. So the number that the task message gave as the version of the image is the version of the provisioner. The operating system is Ubuntu 26.04.1 LTS and the runner version 2.338.2 in all three. The failing run 52703623407 ran in Azure, westus; the passing run 52702606265 in AWS, us-east-1; the passing run 52698762829 in Azure, westus3. No log prints the kernel, the file system of `/tmp` or the number of processors; a search of the three logs for a kernel version, `nproc`, `tmpfs`, `ext4` and mount lines found nothing. The toolchain line names `x86_64-unknown-linux-gnu`.

### What was run

All on this Mac (Darwin 27.3, arm64, 12 processors, an ordinary user, load average between 2.5 and 25). Every program ran under `perl -e 'alarm shift; exec @ARGV' <seconds>`, with `TMPDIR` set to `target/design1-026/tmp`, and long output went to files in `target/design1-026/out/`. Nothing ran on Linux, nothing as the user 0, nothing used the network, no container tool was started, and no process was signalled.

The scratch workspace `target/design1-026/ws/` holds a stand-in crate with the library name `pero_platform`, whose `open_regular` calls the real crate or, when the environment variable `P026_FAULT` is set, a wrong shape of it (for `Follow` only):

- `look_nowait_look`: an open that does not wait, a look at the handle, then the values from a second look at the path.
- `look_wait_look`: the same with an open that may wait.
- `look_wait_handle`: an open that may wait, values from the handle.
- `nowait_path`: an open that does not wait, values from the path only.

and a stand-in acceptance crate whose test target is the frozen `platform_open`, changed by `target/design1-026/apply.py` from a byte copy of the files at 18f3b9d. `frozen-change.diff` in this folder is `diff -u` between that copy and the changed files, with the paths of the repository in its headers.

Results:

- The unchanged target in the scratch build: the three swap cases passed, 1.07 s.
- A first layout, rejected: the cases 24 and 25 by hard links, a new case by links, 10 rounds each. It passed, but took 11.32 s, 11.28 s, 6.86 s and 4.71 s for the four cases alone and 16.27 s together; and `look_nowait_look` was caught by the hard-link form of case 24 at the calls 19 to 630, by the hard-link form of case 25 at the calls 14 to 8 294 and once only at call 48 871, by the link case at the calls 11 to 72.
- The final layout, `frozen-change.diff`: the build gave no warning; `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` with the `clippy.toml` of the worktree and `rustfmt --edition 2024 --check` both ended with 0, also after the last change of the diff (the comment of `Plan::moves_floor`).
- The final layout with the real function, each case alone, 2 rounds: case 24 in 0.90 s (40 000 calls, 6 883 moves, 0 times (c)); case 25 in 0.95 s; case 43 in 1.36 s; case 44 in 1.37 s (40 000 calls, 2 450 moves). The four together, 30 times: 30 of 30 passed (240 rounds), mostly 2.94 to 3.10 s, the slowest 4.18 s.
- The whole target in the scratch layout, 5 times, 2.96 to 3.00 s: the four swap cases and 22 other tests passed every time. Two tests fail there for reasons of the scratch layout and are unchanged files: case 14, because the path of its socket under `target/design1-026/tmp` is longer than a socket path may be, and case 26, because it reads the source of the crate by a path from the real acceptance crate. The lines of one run:

  ```text
  platform_open: case 24: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 9026 moves, 20027 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19973 times (b) Ok(0640, me, 20) whose file gives twenty bytes y, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
  platform_open: case 25: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 9126 moves, 19988 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20012 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
  platform_open: case 43: 2 of 2 rounds passed; the numbers of the reader: 342260 calls returned, 4006 moves, 5255 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 336353 times (b) NotRegular(Link) with the path t/p: the name was the link, 652 times (c) Io with the path t/p whose source has the number of a link in a circle
  platform_open: case 44: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3043 moves, 20046 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19954 times (b) Ok(0640, me, 20) whose file gives twenty bytes y
  ```

- The final layout against the wrong shapes, 10 runs each unless said, every failure in the first round:
  - `look_nowait_look` against case 44: failed by an answer at the calls 36 to 909.
  - `nowait_path`: against 44 at the calls 14 to 48, against 24 at 5 to 26, against 25 at 9 to 29.
  - `look_wait_look`: against 44 at the calls 32 to 340, against 24 at 6 to 91; against 25, 2 runs, both ended by the watchdog after 60.01 and 60.03 s, the reader held in the open of the pipe.
  - `look_wait_handle`: against 24 and against 44, 2 runs each, passed, as it must, because its values are of the handle; against 25, 2 runs, both ended by the watchdog after 60.01 s.
- `git apply --check tasks/026-platform-open-swap-answer/frozen-change.diff` from the root of the worktree: exit 0. Nothing was applied.
- `target/design1-026/check-texts.py` counts, for every code block of the specification, how often its text stands in the file it speaks of. Every old text of sections 5, 6 and 8 stands exactly once in its file at 18f3b9d, and every new text of section 6 stands exactly once in the changed copy.

Not run: `scripts/check.sh`; the changed target in its real place, since no frozen file was changed; the wrong shapes under a staged heavy load; anything on Linux.

### For the next roles

- **The acceptance test author** changes the three files of section 6 and no other. `git apply tasks/026-platform-open-swap-answer/frozen-change.diff` from the root of the worktree gives exactly the text that was measured; a departure in an added line is recorded here.
- **The developer** changes the documentation comment of `open_regular` (section 5) and the two documents of 135 (section 8), character for character. `check-texts.py` shows how the texts of section 8 can be checked against the files.
- **The developer session that publishes** copies the four lines of the Linux run into this file and into its report, with the number of times (c) came, and the lines on the kernel and the file system if the check prints them (case 56). A red check by a swap case is read against the table of section 9.3 and is not rerun to make it pass (case 57).
- **The main session**: the three files are frozen files of 135; after step 2a their recorded commit is that of 026. The step that prints the runner (section 13, point 2) is its own to add, and is most useful before the publish of this task.

### Scratch and leftovers

- `target/design1-026/`, 290 MB, ignored by git: the scratch workspace with its own build output, `apply.py`, `check-texts.py`, `run-faults.sh`, `orig-platform_open/` (the byte copy of the frozen target at 18f3b9d), `out/` (the outputs of every build and run, the two summaries of the wrong shapes, the diff) and the empty `tmp/`. Left in place, as the task asks; nothing in it has to be removed with `rm`, and it goes with the worktree.
- `target/evidence-026/`, 1.2 MB: the three logs, only read.
- Processes: after the last run, `pgrep -fl "platform_open|run-faults|design1-026"` printed nothing. Nothing was killed.
