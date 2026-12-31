# 139-config-links-macos-26: notes

## Design 1

Written on main 40cd2fb, on the branch `task/139-config-links-macos-26`. The design wrote `spec.md`, `test-cases.md`, this file, the folder `probe/` and the section `## 139-config-links-macos-26` of `docs/open-questions.md`. It wrote no product code and no test in the tree. Every path below is relative to the root of the repository.

### What the design says, in short

- All four failures have one cause. On the runner (macOS 26.7.3) the question for the text of a symbolic link that is being replaced by a rename sometimes gave `InvalidInput` and no text. The merged walk takes that error for “no link” (136 X3), adds the link as a part of the walked path, and the system then follows it. The frozen cases are right; the rule is the product’s (`walk_from` in `crates/pero-config/src/links.rs`).
- The change: after `InvalidInput` the entry itself is asked with `symlink_metadata`; a link is asked for its text again, in place, at most 16 times in all, and then the attempt is out of date. No public item changes.
- One new acceptance target, `config_link_premise`, asks the system the questions the change rests on and writes what it counted. No frozen line changes.
- The first run of the fix against the fault is the workflow `check-macos` for the pushed branch.

### What was read

- The saved log of the failed step of the nightly run, in the main checkout under `target/main-session/`; only its test output is quoted in the specification.
- `crates/pero-config/src/links.rs`, `workdir.rs`, `secrets.rs`; `crates/pero-platform/src/open.rs`; the frozen targets `config_links`, `config_open` and the swap cases of `platform_open`.
- The specifications of 136, 137 and 026, the notes and the design review of 137, and, in the worktree of 028, its specification and `tasks/028-platform-link-walk/design-review-1.md` on its branch.
- Two files of the source of XNU, `bsd/vfs/vfs_syscalls.c` (the function `readlinkat_internal`) and `bsd/vfs/vfs_lookup.c` (the function `lookup_handle_symlink`), fetched with `curl` from the public repository `apple-oss-distributions/xnu`, branch `main`, into the scratch folder. The request named nothing of this project.

### The inference of the reviewer of 028, tested

The main session passed on, as a fact to weigh, that design review 1 of 028 reads the same log as “`read_link` answers `InvalidInput` for a link that is being replaced, and the walk takes that for no link”, and holds that the refusal of case 30 cannot arise otherwise. The design checked it against all four failures by reading the merged code along the layout of each frozen case (specification, sections 2.2 and 3). It holds for case 30 by the code alone. For the cases 27, 20 and 23 it explains the answer when one more behaviour is granted, which the source of XNU supports: a question that lets the system follow such a link fails in the same way. No other reading was found that does without a wrong answer of the system for a path without links. What stays unproven is in section 2.3 of the specification: why, whether it is the version of macOS, how often and for how long, and what the targets do that did not run.

### What was measured

**The probe, on the Mac of the loop** (macOS 27.3.1, build 26C91, APFS, 12 processors). `probe/race.rs`, built with `rustc --edition 2024 -O`. Arguments: the work folder, the readers, the rounds of each reader, the swappers.

| Run | Readers × rounds | Swappers | Moves | Time | `read_link` of `cur` and of `p` | `symlink_metadata` of both | `cur/f`, followed by the system |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 × 300 000 | 1 | 15 334 | 1.8 s | 300 000 each, all one of the two texts | all “a link” | 151 038 times the size 1, 148 962 times the size 2 |
| 2 | 4 × 2 000 000 | 2 | 598 516 | 50.4 s | 8 000 000 each, all one of the two texts | all “a link” | 3 992 530 and 4 007 470 |
| 3 | 24 × 400 000 | 6 | 204 116 | 64.6 s | 9 600 000 each, all one of the two texts | all “a link” | 4 832 869 and 4 767 131 |

No `InvalidInput` and no other error in any run: 35 800 000 times `read_link` under 817 966 moves. The output of the runs 2 and 3 is in `probe/out/`; that of run 1 was read from the terminal and is the first row.

**The prototype.** A scratch copy of the tree at 40cd2fb with one change in `crates/pero-config/src/links.rs`: in `walk_from`, the arm for `InvalidInput` from the question for the text asks `Ask::about` for the entry, adds the part when that is no link, returns its error, and for a link asks for the text again; after 16 such answers the walk returns “out of date”. About 25 lines; no test was added or changed.

- On the Mac, `cargo test -p pero-config --lib --locked`: 101 passed, 7 failed. The seven are the unit tests of section 9 of the specification; each fails on a count or a list of questions, and none on a result.
- On the Mac, `cargo test -p pero-acceptance --test config_links --test config_open --test config_sources --test config_secrets --test preflight_layers --locked --no-fail-fast`: 20, 31, 64, 60 and 105 passed, none failed.
- On Linux, in a container of the image `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), as an ordinary user, with the build and the temporary folders on ext4: the same seven unit tests failed and 101 passed; `config_links` 20 passed in 70.8 s, with “20 of 20 rounds passed” for each of its eleven swap cases; `config_open` 31 passed in 88.0 s, with “20 of 20 rounds passed” for each of its thirteen. Three of its lines:

  ```text
  config_links: case 20: 20 of 20 rounds passed; the numbers of the reader: 60000 calls returned, 404308 moves, 19754 times ONE(S), the sources a and b of the first tree with its three files, 17927 times TWO(S), the sources b and c of the second tree with its three files, 22319 times the refusal
  config_links: case 23: 20 of 20 rounds passed; the numbers of the reader: 60000 calls returned, 520324 moves, 25077 times a.yaml and b.yaml, both of the size 1, 25544 times a.yaml and b.yaml, both of the size 2, 9379 times the refusal
  config_links: case 30: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 992622 moves, 244801 times the value made-up-one of own.env, 155199 times ForeignOwner with the owner of /bin/sh
  ```

**Not run:** anything on macOS 26; the targets other than the five named, against the prototype; the unit cases and the premise cases of `test-cases.md`, which do not exist as tests yet; the times of section 9 of the specification, which are estimates.

### A model for case 52

The container run of this design had two scripts in the scratch copy, which was mounted read-only as `/src`. The integration tester can take them as a model, with the task worktree in the place of the scratch copy and with the target `config_link_premise` added to both loops. The outer one, run as `timeout 3300 bash /src/run139.sh` in a container with the volumes `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` and `pero-linux-target-137` at `/tgt`:

```bash
uname -sr
nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
E=/e/design1-139
mkdir -p "$E" /tgt/139 || { echo "SETUP FAILED: folders"; exit 3; }
chown pero "$E" /tgt/139
findmnt -n -T "$E" -o TARGET,FSTYPE,SOURCE
runuser -u pero -- bash /src/go139.sh
echo "runner exit $?"
ls -la "$E"
```

The inner one, run as the ordinary user:

```bash
set -u
E=/e/design1-139
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt/139 PATH=/cargo/bin:$PATH
cd /src
TMPDIR=$E timeout 1500 cargo test -p pero-config --lib --locked >"$E/unit.log" 2>&1
echo "unit exit $?"
grep -E "^test .*FAILED|^test result|^error" "$E/unit.log"
for target in config_links config_open; do
  timeout 2400 cargo test -p pero-acceptance --test $target --locked --no-run >"$E/build-$target.log" 2>&1 || { echo "BUILD FAILED: $target"; tail -30 "$E/build-$target.log"; exit 4; }
done
bin() { sed -n "s/.*Executable tests\/$1\/main.rs (\(.*\))\$/\1/p" "$E/build-$1.log" | tail -1; }
for target in config_links config_open; do
  BIN=$(bin $target)
  [ -x "$BIN" ] || { echo "NO BINARY: $target"; exit 5; }
  TMPDIR=$E timeout 1500 "$BIN" >"$E/$target.out" 2>"$E/$target.err"
  echo "== $target exit $?"
  grep "^test result" "$E/$target.out"
  grep -F "$target" "$E/$target.err" | tail -45
done
```

### The checks at the end

- A program of the design, `target/design1-139/check_old_texts.py`, read section 8 of the specification and the three files it changes: every old text and every anchor stands exactly once in its file, and none of the 20 new texts stands there yet.
- 28 cases, no number twice: A 3, U 13, R 7, C 3, I 2. Every statement K1 to K9, Q1 to Q7, W1 to W6, T1 to T6 and V1 to V5 has a row in the coverage table of `test-cases.md`.
- `git status`: only files below `tasks/139-config-links-macos-26/` and `docs/open-questions.md`. No committed file names a path of this machine or an account.
- `ls -d ~/.pero` at the start and at the end of the session: “No such file or directory”, both times.

### Leftovers

No container of this design runs and none is left: the one that ran had `--rm` and ended by itself. No image was built or pulled, no volume was made, nothing was deleted on the Mac but build output with `cargo clean`, and no process was ended with a signal.

- `target/design1-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree:
  - `probe/`: the program `race.rs` and its binary `race`;
  - `out/`: the output of the probe, of the prototype runs and of the container run;
  - `work/race-59434/`, `work/race-59476/`, `work/race-59544/`: the folders of the three probe runs, each with two small folders and a few links;
  - `xnu/`: the two files of the source of XNU;
  - `ws/`: the scratch copy of the tree with the prototype and the two scripts. Its build output, 1.6 GiB, was removed with `cargo clean`;
  - `check_old_texts.py`.
- The folder `/tgt/139` on the Docker volume `pero-linux-target-137`: the build output of the prototype on Linux. The developer and the integration tester of this task can build into it for case 52. It is the person’s to remove.
- The folder `/e/design1-139` on the Docker volume `pero-linux-ext4`: seven small files, the logs and the output of the container run. It is the person’s to remove.
- The volume `pero-linux-cargo` was used and holds nothing of this design beyond what Cargo keeps of the crates it built.

## Design review 1

The review is `design-review-1.md`. It ran on the Mac of the loop only: no container, no image, no volume, no workflow run. Nothing was deleted but build output with `cargo clean`, and no process was ended with a signal. `ls -d ~/.pero` at the start and at the end of the session: “No such file or directory”, both times.

### Leftovers

- `target/dr1-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree:
  - `ws/`: a scratch copy of the tree at dc57c23, in which `crates/pero-config/src/links.rs` holds the change of K1 to K4 with 22 seeded wrong rules chosen by an environment variable, the planned unit cases 20 to 30 and 32, three cases of the review, and the seven unit tests of section 9 with their new counts. Its build output, 352 MiB, was removed with `cargo clean`;
  - `out/`: the output of the unit test runs, one file for each seeded rule;
  - `head.tar`: the archive from which `ws/` was unpacked;
  - `check_amendments.py`, `check_amendments2.py`, `summarise.py`: the programs that check section 8 and that list the tests which fail in a run.

## Design 2

Iteration 2 answers `design-review-1.md` (changes requested: two P2, twelve P3, numbered 1 to 14). It changed `spec.md`, `test-cases.md`, this file and the section of `docs/open-questions.md`. The rule K1, the bound of 16, the owner crate and the premise target stand as they were, and so do all statements K, Q, W and T but K5 and K8. Every path below is relative to the root of the repository.

After the review the main session decided two things, and section 11 of the specification stands on them: the flag `--no-fail-fast` goes into `scripts/check.sh` as its own setup task `005-check-no-fail-fast`, merged before this task is published; and the publish session issues `gh workflow run` for the pushed branch, which the person approves at the prompt.

### How each finding was resolved

| Finding | Level | Resolved in |
| --- | --- | --- |
| 1. One of the seven unit tests changes a result | P2 | Taken as the review proposes, all four parts. Section 9 of the specification: the test of case 42 of 137 gets one staged answer, the first question about `g` is answered “a regular file”, and keeps `Err(Halt::OutOfDate)`; the test of 136 gets a third part that drives 136 X8, case (a), from end to end with the same staging. Section 8.3 (c): the 21st change, the starting state of case 42 of 137. Section 5: the doubles may stage an answer of `about` by the number of the question. 137 P5 and E3 keep the unit case that names them. `test-cases.md`: the cases 31 and 45 rewritten, case 34 new |
| 2. No outcome for a run that did not run; the time of day | P2 | Section 11, rewritten. V2: when a run ran, did not run or was cut off, by the step `Build, formatting, linter and tests`; no start while a run of the workflow is queued or in progress, and none between 10:30 and 12:00 UTC; a wait of 45 minutes; three starts in all; “never started again” only for a run that ran. V4: the condition of merge as the review words it, and the merge on the Linux check with the task open on the board when no run ran. V5: one row for every outcome, with what follows by `CLAUDE.md`; a red nightly run after the merge is a new top-priority task, and nothing goes back to design by itself. Case 53 rewritten. A7 in section 15 and in `docs/open-questions.md` |
| 3. Case 32 does not show the one attempt | P3 | Case 32: the entry `c` is asked for its text exactly once in the call. Ran: it fails under the rule of main and under “the attempt ends at the first question without a text” |
| 4. No unit case for the end check | P3 | Case 33, new, and a row in T6. Ran: under the rule “no text at the end check is no change” it fails, and no other case does |
| 5. K5 and K8: “returns what it returned before” | P3 | K5 and K8 name the path in which `..` follows a part with a NUL byte; the new text of 136 X3 in 8.1 (c) names it too; case 30 has a part (b) for it. Ran, with the change and with the rule of main |
| 6. Reading 43 cannot hold | P3 | Case 43 and the head of section 8: five old texts are the start of their new text and stay, the other 17 go |
| 7. A stale sentence in 136, section 10, “Time” | P3 | Section 8.1 (h), the 22nd change; the pointer paragraph of 8.1 (a) says seven places |
| 8. Section 14 does not name every place that follows a link | P3 | Section 14: the list of the review, and the second matter, the reading of `InvalidInput`, which lived in `walk_from` alone |
| 9. “Nothing was kept” in section 3 | P3 | The rows of the cases 27 and 20: no text was kept for `cur`; the one kept text was that of the link `/var` above the temporary folder |
| 10. The flag is more than a convenience | P3 | Decided by the main session as `005-check-no-fail-fast`. Section 11 stands on it; V1 and case 55 check that it is there before the push; V3 says what a run with it reports |
| 11. The start of the run needs the person | P3 | Decided by the main session. V2, point 3; a seventh entry for the person in section 15 and in `docs/open-questions.md` |
| 12. What follows a red run after the merge | P3 | V5, the last two rows, and its first paragraph |
| 13. Section 5 is too narrow for the doubles | P3 | Section 5: one sentence for the three doubles and the count of case 25 |
| 14. Case 25 hangs under a rule without a bound | P3 | Case 25: the double fails the test at the 1 001st question. T6 says so |

No finding is left for the backlog.

Two things changed that no finding asks for by number, both from the rulings of the review. Section 3 says that case 23 follows from B1 alone, as the review deduced it, and names the one premise under all four verdicts. And T6 has the count of the 22 seeded rules of the review, with the two that no planned case held.

### What was read and run

- Read from GitHub, with `gh run list --workflow check-macos.yml` and `gh run view`: the three runs of the workflow, which are those of the review. No workflow was started and no run was started again.
- A scratch copy of the tree at 60c4d7d under `target/design2-139/ws/`, with the file `crates/pero-config/src/links.rs` of the scratch copy of the review, which holds the change, its seeded rules, the planned unit cases and the seven tests with their new counts. The design added three tests there: the third part of the test of 136, case 32 with its new observation, and one that shows what a read, a scan and a lookup answer for a part with a NUL byte that has `..` behind it. On macOS 27.3.1, `cargo test -p pero-config --lib --locked`:

  | The rule of the walk | Result |
  | --- | --- |
  | The change, with the staged answer of case 42 of 137 | 125 passed; the one test that fails is the one that only shows the three answers: `InvalidInput` from the read, the scan and the lookup |
  | The rule of main, the three tests of the design alone | The third part fails at the questions about `p`, 1 for 2; case 32 fails at the questions for the text of `c`, 2 for 1; the three answers are the bytes of `<c>/d/x`, a scan with the one file, and `Ok` with the candidate |
  | The attempt ends at the first question without a text | Case 32 fails; the third part passes, as it should: its first attempt is out of date by the look |
  | No text at the end check is no change | Case 33 fails, and no other case |

- Not run: anything on Linux, since the design changes no product code; anything on macOS 26; the premise target, which does not exist yet; `scripts/check.sh`.

### The checks at the end

- A program of the design, `target/design2-139/check_section8.py`, read section 8 of the specification and the three files it changes: each of the 22 old texts and anchors stands exactly once in its file, an anchor at the start of a line; no new text stands there yet; after the change, made in memory, each new text stands once, and the old text is left in 8.1 (b), 8.1 (h), 8.2 (i), 8.2 (k) and 8.3 (c), where it is the start of the new one.
- 31 cases, no number twice: A 3, U 15, R 7, C 4, I 2.
- No committed file names a path of this machine or an account.
- One slip, without effect: a search command of this session had a pattern with backticks inside double quotes, so the shell took the quoted words for a command, found none, and the search ran on the rest. Nothing was started or changed by it.
- `ls -d ~/.pero` at the start and at the end of the session: “No such file or directory”, both times.

### Leftovers

No container ran in this iteration, no image, no volume, and no process was ended with a signal. Nothing was deleted but build output with `cargo clean`.

- `target/design2-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree:
  - `ws/`: the scratch copy of the tree with the file of the review and the three tests of the design. Its build output, 343 MiB, was removed with `cargo clean`;
  - `out/`: the output of the four unit test runs, and the difference between the file of main and the file of the review;
  - `check_section8.py`.
- The leftovers of “Design 1” above are as they were.

## Design review 2

The review is `design-review-2.md`: approved, with five P3 findings for the backlog. It also rules on the run of `check-macos` on main 76c2cb5 (run 52986044610), which ended while the review was written: six failures of `config_open` with the cause of this task, and two of `platform_open` that are a task of their own, `034-platform-open-macos-26`.

It ran on the Mac of the loop only: no container, no image, no volume. No workflow was started, started again or cancelled; runs were read with `gh run list` and `gh run view`, and the two logs that the main session saved were read. Nothing was deleted but build output with `cargo clean`, and no process was ended with a signal. `ls -d ~/.pero` at the start and at the end of the session: “No such file or directory”, both times.

### Leftovers

- `target/dr2-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree:
  - `ws/`: a scratch copy of the tree at 11344cf with the file `crates/pero-config/src/links.rs` of the scratch copy of review 1 and four tests of this review: the cases 32, 34 and 30 (b) written from the text of design 2, and the layout of case 20 of `config_open`. Its build output, 343 MiB, was removed with `cargo clean`;
  - `out/`: the difference between design 1 and design 2, and the output of the six unit test runs;
  - `head.tar`: the archive from which `ws/` was unpacked.
- `target/dr1-139/` is as “Design review 1” above lists it; one of its programs, `check_amendments2.py`, was run again and changed nothing.
