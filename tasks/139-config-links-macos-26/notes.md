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

## Acceptance tests

Step 2a, on the branch at b78926e, after main 76c2cb5 was merged into it (no conflict). Written from `spec.md` (section 5, Q1 to Q7, T3 to T5) and `test-cases.md` (the cases 1 to 3 and 54). `crates/pero-config/` was not read. Every path below is relative to the root of the repository.

### The tests, by case

| Case | Test | File |
| --- | --- | --- |
| 1 | `case_1_a_link_that_is_replaced_gives_one_of_its_texts_within_sixteen_questions` | `tests/acceptance/tests/config_link_premise/main.rs`, with the call in `the_text.rs` |
| 2 | `case_2_a_link_that_is_replaced_is_called_a_link_at_every_moment` | `main.rs`, with the call in `the_entry.rs` |
| 3 | `case_3_what_the_system_answers_when_it_follows_a_link_that_is_replaced` | `main.rs`, with the call in `through_the_link.rs` |

The three tests stand in `main.rs` itself, so the test runner writes their names exactly as section 5 of the specification has them. Case 54 is the run of the target on the Mac of the loop, below.

### The files

The freeze is five new files. No other file under `tests/acceptance/` was added or changed.

| File | Lines | What |
| --- | --- | --- |
| `tests/acceptance/tests/config_link_premise/main.rs` | 82 | The rules of the target and the three tests |
| `tests/acceptance/tests/config_link_premise/support.rs` | 664 | The swap: rounds, the lock, the floors, the watchdog, the guard, the lines of Q5 and Q6 |
| `tests/acceptance/tests/config_link_premise/the_text.rs` | 163 | Case 1, and the layout of the cases 1 and 2 |
| `tests/acceptance/tests/config_link_premise/the_entry.rs` | 110 | Case 2 |
| `tests/acceptance/tests/config_link_premise/through_the_link.rs` | 114 | Case 3 |

No manifest changed: `tests/acceptance/Cargo.toml` lists no targets, Cargo finds the target by its folder, and `tempfile` and `pero-platform` are dependencies of the crate already. Neither the compiler nor a lint asked for a change in an existing frozen file. The swap of `config_links` and `config_open` was read as a model and not changed.

### How the tests read the specification

Each point is a place where the words of Q1 to Q7 leave a choice. None changes when a case passes on a system that answers as B1 to B3 say.

1. *“No text” in case 2* is what it is in case 1: an error of the kind `InvalidInput` from `read_link`. “Anything else” is another text or an error of another kind. Q5 uses the one placeholder `<unanswered>` in both lines.
2. *The sixteenth question of case 1.* After every question without a text the entry is asked, also after the sixteenth, as K2 counts it (at most 16 and 16). What the entry answers there is judged first; then the call fails by its sixteenth question.
3. *The numbers of a line.* The call that fails is counted among the calls. The sums are over the rounds that ran, the failed one among them (Q5), so the line of a case 1 that failed by its sixteenth question has `at most 16`. `<run>` is the largest of the rounds, and `<first>` the first answer of the first round that had one.
4. *One line more, only when a round fails:* `config_link_premise: case N: round R failed; the numbers of this round alone: …`, with the floors and, when one of the two answers never came, that the swap was not seen. It is the form of 137 that T4 names. A run that passes has the line of the system and the three lines of the cases, and no other.
5. *The temporary folder* is used as `tempfile` gives it and is not made canonical. On macOS its path leads through the link `/var`, which nobody changes.
6. *The line of the system.* A text that is empty or holds a control character counts as not read and is written `unknown`. On macOS only the property list is read, on Linux only `/proc/sys/kernel/osrelease`.
7. *No case has a branch that says “did not run”.* A round ends only on its two floors and when both answers were seen; anything else is ended by the watchdog and fails, and a case that cannot make its entries fails. So there is no way to pass without having asked the system under a swap that was seen, on either system.
8. *The questions are arguments of the call.* Each case has one function that judges and counts, and it gets the questions of `std` as closures. That is what let a stand-in take their place in the scratch copy, below, without another change of the case.

### What each case wrote on the Mac of the loop (case 54)

macOS 27.3.1, APFS. `cargo test -p pero-acceptance --locked --test config_link_premise -- --nocapture`, five times; every run 3 passed, 0 failed. The first run:

```text
config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
config_link_premise: case 1: 4 of 4 rounds passed; 821381 calls, 8221 moves, 413322 times the text one, 408059 times the text two, 0 questions without a text, at most 0 of them in one call
config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 15908 moves, 800000 times a symbolic link; the text after it: 400658 times one, 399342 times two, 0 times none, 0 times anything else
config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 10425 moves, 399955 times the file of 1 byte, 400045 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
```

Over the five runs and the run inside `scripts/check.sh`: case 1 made 800 000 to 821 381 calls under 8 199 to 8 791 moves, case 2 made 800 000 to 888 952 calls under 13 684 to 15 965 moves, case 3 made 800 000 calls under 10 425 to 10 761 moves. Every count of a question without a text, of `InvalidInput`, of `NotFound` and of “anything else” was 0 in all six. The lines of the cases come in the order in which the test runner started them, which differs from run to run.

### Linux

In a container of the image `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), as an ordinary user, the worktree mounted read-only, the build in `/tgt/139` on the volume `pero-linux-target-137`. Each target once with the temporary folders on ext4 (`/e/acc-139` on the volume `pero-linux-ext4`) and once on tmpfs.

**A stale build, found and repaired.** The first container run compiled only `pero-dashboard` and `pero-acceptance`. `/tgt/139` held `pero-config` as the prototype of the design had built it (13:48 UTC), and the file `crates/pero-config/src/links.rs` of the worktree is older than that build (13:16 UTC), so Cargo took the prototype for fresh. In that run `config_links` and `config_open` therefore ran against the prototype of the fix and not against the branch. A second container run cleared the build output of that one package with `cargo clean -p pero-config` (409 files, 171.9 MiB), built it from the worktree, and ran the three targets again. The premise target calls `std` alone, so both of its runs count. **For case 52:** a session that builds into `/tgt/139` should look at which crates Cargo compiles; a source file that is older than the build folder is not rebuilt.

The premise target, four runs, each 3 passed and 0 failed:

```text
config_link_premise: system linux, version 7.0.12-linuxkit, build -, 12 processors
```

| Run | File system | Case 1 | Case 2 | Case 3 |
| --- | --- | --- | --- | --- |
| 1 | ext4 | 800 000 calls, 48 714 moves, 0 questions without a text | 800 000 calls, 113 557 moves, 800 000 times a symbolic link, 0 times none, 0 times anything else | 800 000 calls, 51 001 moves, 398 058 and 401 939 times the two files, 0 times `InvalidInput`, **3 times `NotFound`**, 0 times anything else |
| 1 | tmpfs | 800 000 calls, 137 677 moves, 0 | 800 000 calls, 272 554 moves, 800 000, 0, 0 | 800 000 calls, 139 932 moves, 407 226 and 392 774, 0, 0, 0 |
| 2 | ext4 | 800 000 calls, 56 822 moves, 0 | 800 000 calls, 147 851 moves, 800 000, 0, 0 | 800 000 calls, 58 907 moves, 408 921 and 391 079, 0, 0, 0 |
| 2 | tmpfs | 800 000 calls, 130 032 moves, 0 | 800 000 calls, 279 652 moves, 800 000, 0, 0 | 800 000 calls, 133 442 moves, 395 357 and 404 643, 0, 0, 0 |

The three `NotFound` of case 3 on ext4 are the answer that Q3 names for that file system, the fault of 136 M9: a question that the system follows through a link which is being replaced found nothing, for a path that names a file at every moment. Case 3 judges no answer, and the product asks no such question (K6). On Linux no question for the text was without a text, in 3 200 000 calls of case 1 and 3 200 000 of case 2.

`config_links` and `config_open`, in the second run, against `pero-config` as the branch has it: 20 passed and 31 passed on ext4, 20 passed and 31 passed on tmpfs, none failed, and every swap case wrote “20 of 20 rounds passed”. In the first run, against the prototype, the same.

### What was run on the Mac

In this order, in the worktree:

- `ls -d ~/.pero`: “No such file or directory”. `df -h /System/Volumes/Data`: 64 GiB free.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed.
- The premise target five times, above.
- `cargo fmt --all -- --check` and `cargo clippy -p pero-acceptance --all-targets --locked -- -D warnings`: clean.
- `scripts/check.sh`, once, whole: “all checks passed”. Its test step wrote 79 result lines, the lines that start with `test result: ` with the space (corrected in development 3; the 106 and then the 94 that stood here counted names of tests too): 3 932 passed, 0 failed, 0 ignored. `config_link_premise` ran in front of `config_links`. Its four lines there:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 8791 moves, 397842 times the text one, 402158 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 888952 calls, 13684 moves, 888952 times a symbolic link; the text after it: 434500 times one, 454452 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 10761 moves, 402573 times the file of 1 byte, 397427 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `ls -d ~/.pero` after the check and at the end: “No such file or directory”.

No swap test of main failed in any run, on the Mac or on Linux.

### Seeded faults

The cases test the system, so a fault cannot be seeded into a product. What was seeded is a system that answers otherwise: in a scratch copy of the branch under `target/acc-139/ws/`, a stand-in took the place of the questions of `std` in the three calls, chosen by an environment variable, and one variant of the swapper never changed the text. Nothing in the worktree’s own files was changed for it. Without a fault the scratch copy passed like the worktree. Each row is one run of the target. “Not touched” is a case that ran in that run with the questions of the system and passed; “not run” is a case that the run left out.

| The system of the stand-in | Case 1 | Case 2 | Case 3 |
| --- | --- | --- | --- |
| B1 as the runner is said to answer: every 1 000th question for the text gives `InvalidInput`, the entry is a link | Passed: 806 questions without a text, at most 1 in one call | Passed: 800 times none | Not touched |
| 15 questions for the text in a row give `InvalidInput`, once a round | Passed: 60 questions without a text, at most 15 in one call | Passed | Not touched |
| 16 in a row | **Failed**, call 5 000: “the sixteenth question of the call for the text gave no text”; its line has `at most 16` | Passed: it counts them and judges nothing of the text | Not touched |
| The question for the text never gives a text | **Failed** at call 1, in the same way | **Failed** by the watchdog: neither text came, the swap was not seen | Not touched |
| An empty text, once a round | **Failed**: `read_link gave the text ""` | Passed: 4 times anything else | Not touched |
| A part of a text, `on`, once | **Failed**: `read_link gave the text "on"` | Not run | Not run |
| `NotFound` from the question for the text, once a round | **Failed**: names the error | Passed: 4 times anything else | Not touched |
| The entry is called a folder once, and no question is without a text | **Passed without seeing it**: case 1 asks about the entry only after a question without a text | **Failed**, call 5 000: “called the entry a folder, which is no symbolic link” | Not touched |
| The entry is called a folder right after a question without a text | **Failed**, call 1 000: names the error of the text and the folder | Not run | Not run |
| The question about the entry fails right after a question without a text | **Failed**, call 1 000: names both errors | Not run | Not run |
| The question about the entry fails once | Not run | **Failed**, call 5 000: names the error | Not run |
| B2: every 1 000th question through the link gives `InvalidInput` | Not run | Not run | Passed: 800 times `InvalidInput` |
| Another error through the link, once a round | Not run | Not run | Passed: 4 times anything else, with the first of them in the line |
| A folder for `cur/f`, once a round | Not run | Not run | Passed: 4 times anything else, with the first of them in the line |
| The question through the link always answers for the first tree | Not run | Not run | **Failed** by the watchdog: “no call got the file of 2 bytes” |
| The question through the link always gives `InvalidInput` | Not run | Not run | **Failed** by the watchdog: neither size came |
| A swapper that puts the same text there again and again | **Failed** by the watchdog: “no call got the text two” | **Failed** in the same way | **Failed**: “no call got the file of 2 bytes” |

Every failure by an answer named the answer, the round and the call and ended with the words of Q5. Every round that failed wrote its one line more, and the line of the case had the numbers of the failed round.

### What the cases catch, and what they cannot

They catch, on the system that runs them and by number, 800 000 calls of each case in a run:

- a question for the text of a link that is replaced which gives another text, an empty one or a part of one, or an error of another kind than `InvalidInput` (case 1);
- sixteen questions without a text in one call, with the longest run in the line (case 1);
- an entry that is not called a symbolic link, or a question about it that fails, at any moment (case 2), and right after a question without a text (case 1);
- a swap that was not seen, in every case: no case passes by counting.

They cannot catch:

- **Anything about the product.** They call no function of `pero-config`. Whether the walk does what K1 to K4 say is held by the unit cases and, on the runner, by the frozen cases of `config_links` and `config_open`.
- **B1 on a system that does not show it.** On the Mac of the loop and on Linux every count of a question without a text was 0, so the branch of case 1 behind such a question ran here only with the stand-in. The runner is the first system on which it runs for real.
- **A breach of B3 when no question is without a text,** in case 1: only case 2 sees it. Case 1 sees the entry only in the moment after a question without a text, which is the moment the change of the task relies on.
- **A text that is one of the two but was not the text of the link during the call.** Both cases take either text.
- **Anything in case 3.** It judges no answer, by Q3. It fails only when the two sizes never both come.
- **A rare answer.** Something that a system gives less often than about once in 800 000 questions under 8 000 to 280 000 moves may pass a run. The run of every night adds to the number.
- **Another file system than the one of the temporary folder,** and a load, a count of processors or a pace of the swapper other than those of the run.
- **Why** a system answers as it does (N1, N2).

### Not run

- Nothing on macOS 26: the three cases have not met the system they were written for.
- The unit tests of `pero-config` on Linux, and the whole check on Linux: the developer’s and the integration tester’s (case 52).
- No workflow on GitHub was started, started again or cancelled.

### Leftovers

Two containers ran, `pero-linux-acc-139-1` and `pero-linux-acc-139-2`, both with `--rm`, and both ended by themselves; none is left. No image was built or pulled, no volume was made, nothing was deleted on the Mac but build output with `cargo clean`, and no process was ended with a signal.

- `target/acc-139/` in the task worktree, ignored by git, 48 MiB; it can only be removed with `rm`, or goes with the worktree:
  - the output of the runs on the Mac: `premise-run-1.log` to `premise-run-5.log`, `prune-case-67.log`, `fmt.log`, `clippy-acceptance.log`, `clippy-linux.log`, `check.log`, `check.exit`;
  - `fault-00-none.log` to `fault-17-text-always.log`: the output of the runs with a stand-in;
  - `ws/`: the scratch copy of the branch with the stand-in, and `head.tar`, the archive from which it was unpacked. Its build output, 1.1 GiB, was removed with `cargo clean`;
  - `run-linux.sh` and `run-linux-2.sh`, the scripts of the two container runs, with `docker-run.log` and `docker-run-2.log`, which are empty;
  - `out/`: the output of the two container runs, `run.log` and `run-2.log` and one file for each target and pass.
- The folder `/e/acc-139` on the Docker volume `pero-linux-ext4`: 26 small files, the logs and the output of the two container runs. It is the person’s to remove.
- The folder `/tgt/139` on the Docker volume `pero-linux-target-137`: it now holds `pero-config` built from the branch, where it held the prototype of the design. Everything else in it is as the design left it, with the test programs of this step added.
- The volume `pero-linux-cargo` was used and holds nothing new of this step.

## Development 1

Development, iteration 1, on the branch at 14d3aa0 (the freeze). The code is `crates/pero-config/src/links.rs` and nothing else below `crates/`. Every path below is relative to the root of the repository.

### What was done

- **K1 to K4 in `walk_from`**, with the constant `MAX_TEXT_ASKS` (16). The arm for `InvalidInput` from the question for the text asks `Ask::about` for the entry: an error ends the walk with that error; an entry that is no link is added as a part; a link is asked for its text again in a loop, with nothing kept and nothing counted; when the sixteenth answer is such an error for a link too, the walk ends as `Halt::OutOfDate`. The existing second attempts and refusals follow (136 X8, 137 E3 and E4). The part is added in one place, behind `let Some(text) = text else`, which is reached only when the question about the entry said that it is no link. No public item, no error variant, no branch by system, no dependency, no `unsafe`, no manifest and no lock file changed. The two questions for a path followed by `/.` and the end check are untouched (D6, D7).
- **The comments of W5:** the documentation of the module and of `walk_from`, and the one of `Ask::text`, which said that `InvalidInput` means that the entry is no link.
- **The doubles of the test module, as section 5 allows.** `Staged` got `text_at` and `about_at`, answers by the number of a question about one entry (a value or an error), asked before `text_of` and `about_of`; and `most_texts`, 1 000, above which the double fails the test. `Scripted` is a double over `BuiltAsk` that fails the first questions for a text by their number. No double answers a test of main otherwise than before.
- **The unit cases 20 to 34**, 12 new tests and two cases in a test of 136:

  | Case | Test |
  | --- | --- |
  | 20 | `a_link_whose_text_does_not_come_at_once_is_asked_again_and_followed` |
  | 21 | `a_read_behind_a_link_without_a_text_two_times_gives_the_file_in_one_attempt` |
  | 22 | `a_lookup_behind_a_link_without_a_text_asks_nothing_through_the_link` |
  | 23 | `a_scan_behind_a_link_without_a_text_keeps_the_text_and_gives_one_tree` |
  | 24 | `two_files_behind_one_link_without_a_text_are_of_one_tree` |
  | 25 | `a_link_that_never_gives_its_text_ends_the_attempt_after_sixteen_questions` |
  | 26 | `an_error_of_the_question_about_an_entry_ends_the_walk` |
  | 27 | `a_question_without_a_text_counts_no_link` |
  | 28 | `a_kept_text_is_the_answer_and_neither_question_is_asked_for_its_link` |
  | 29 | `the_folder_questions_and_the_rules_of_a_link_are_as_they_were` |
  | 30 | `a_path_with_a_nul_byte_ends_the_walk_at_the_part_that_holds_it`, parts (a) and (b) in one loop |
  | 32 | The first part of `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again` |
  | 33 | `a_kept_link_without_a_text_at_the_end_check_makes_the_attempt_out_of_date` |
  | 34 | The third part of the same test of 136 |

- **The seven unit tests of section 9** (case 31). No expectation of a result changed in any of them.

  | Unit test | What changed | Statement |
  | --- | --- | --- |
  | `a_scan_and_a_lookup_without_links_ask_what_is_counted_and_nothing_at_their_end` | `p` + 7 and `p` + 14 questions about an entry, which may name a part of the text of the folder; 2`p` + 2 for the lookup, the last of them the look | Section 9, 8.3 (a) and (b) |
  | `the_question_about_an_entry_asks_once_for_what_is_no_link_and_walks_a_link` | One `about` of the file more in each of the two lists for `l`; the first question about `g` staged as “a regular file”; `Err(Halt::OutOfDate)` kept | Section 9, 8.3 (c) |
  | `a_lookup_whose_link_changed_is_made_a_second_time_and_then_refused` | The folder that is found is asked about 2 times for 1 | Section 9, K1 |
  | `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again` | First part: the two observations of case 32 added. Second part: 32 questions for 2, and its one comment, which said that the walk is told that the entry is no link. Third part: case 34 | Section 9, K2 |
  | `a_link_of_another_user_at_the_last_part_of_a_shared_folder_is_refused` | Three lists of the entries asked about gain the parts that are no link | Section 9, K1 |
  | `an_own_link_in_a_shared_folder_is_followed` | Two such lists | Section 9, K1 |
  | `a_link_that_may_not_be_read_is_named_and_a_closed_folder_is_not` | One such list | Section 9, K1 |

- **The 22 changes of section 8**, in `tasks/136-config-open/spec.md` (8), `tasks/137-config-scan-links/spec.md` (11) and `tasks/137-config-scan-links/test-cases.md` (3), made with the editor. A program in the scratch folder, `target/dev1-139/check_section8_applied.py`, made the 22 changes in memory on the three files of 14d3aa0 and compared: each file of the worktree is byte for byte that result; each new text stands once; the old text is left in 8.1 (b), 8.1 (h), 8.2 (i), 8.2 (k) and 8.3 (c) only.

### Departures and things for the reviewer

- **No departure from the specification in the product code.**
- *The count of case 25 is in every `Staged`,* not in the double of case 25 alone: `most_texts` is 1 000 for all of them. The reason was found by running: with a walk without a bound seeded, the second part of the test of 136 (a link that never gives its text, staged since 136) asked for ever and hung the test program before case 25 could fail. No test of main asks for one text 1 000 times, so none changed by it.
- *One comment in the second part of the test of 136 changed,* beside its number: it read “The walk is told that the entry is no link, and the look then meets one”, which reading 42 does not allow to stay. Reading 45 says that the part changed only in the one number; the staging and the assertions did.
- *Case 22 has one observation more than its row:* every part of `c` was asked for its text once. Without it the case passed under “the attempt ends at the first question without a text”, by a coincidence of counts (one question in the first attempt and two in the second are 3 too).
- *Case 23 counts 5 questions for the text of the link* (without a text, with one, the end check, and the walk and the end check of the second attempt); its row names the two listings only.
- *A process of this session was stopped.* The first run with the seeded walk without a bound hung in the test of 136, in the scratch copy. It was the session’s own background command and was stopped with the task tool of the session; no `kill` command was issued. `pgrep` found no test program afterwards.

### Which test fails under which wrong rule

In a scratch copy of the branch, `target/dev1-139/ws/`, the walk got eight wrong rules chosen by an environment variable; nothing in the worktree’s own files was changed for it. `cargo test -p pero-config --lib --locked`, 120 tests, macOS 27.3.1. Without a wrong rule: 120 passed.

| The wrong rule | Failed | The tests that fail |
| --- | --- | --- |
| 1. The rule of main: `InvalidInput` from the text adds the part | 18 | The cases 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, the test of 136 (the cases 32 and 34), and the six other tests of section 9. Case 33 passes, as design review 2 found |
| 2. The attempt ends at the first question without a text | 10 | The cases 20, 21, 22, 23, 24, 25, 27, 28, 29 and the test of 136 (case 32) |
| 3. No text at the end check is no change | 1 | Case 33, and no other |
| 4. No bound | 2 | Case 25 and the second part of the test of 136, both by the panic of the double at question 1 001; the program ends |
| 5. A bound of 15 | 3 | The cases 20 (`k` = 15) and 25, and the test of 136 (30 questions for 32) |
| 6. A bound of 17 | 2 | Case 25 and the test of 136 |
| 7. An error of the question about the entry is taken for “no link” | 3 | The cases 26 and 30, and `a_target_that_is_removed_after_its_link_was_read_is_walked_again` of 136 |
| 8. At the bound the error of the text is returned, not “out of date” | 2 | Case 25 and the test of 136 |

### The command cases

- **Case 50.** `scripts/check.sh` in the worktree, at 4162036: exit 0, “all checks passed”. 79 result lines, the lines that start with `test result: ` with the space (corrected in development 3; the 106 and then the 94 that stood here counted names of tests too): 3 944 passed, 0 failed, 0 ignored, which is the 3 932 of the freeze and the 12 new unit tests. The four lines:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 824611 calls, 8061 moves, 409289 times the text one, 415322 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 15658 moves, 800000 times a symbolic link; the text after it: 404515 times one, 395485 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 812545 calls, 9211 moves, 407263 times the file of 1 byte, 405282 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- **Case 51.** `git diff --exit-code main -- tests/acceptance`: exit 1, and `--stat` names the five new files below `tests/acceptance/tests/config_link_premise/` and nothing else. `git diff --stat main -- crates Cargo.toml Cargo.lock`: `crates/pero-config/src/links.rs`, 918 insertions and 41 deletions, and nothing else. The freeze check, `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0.
- Case 54 was the acceptance test author’s; case 55 is the publish session’s.

### What was run

On the Mac (macOS 27.3.1), in the worktree, in this order:

- `ls -d ~/.pero`: “No such file or directory”. `df -h /System/Volumes/Data`: 58 GiB free.
- `cargo test -p pero-config --lib --locked`: 120 passed.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed.
- One target at a time: `config_link_premise` 3 passed (no question without a text); `config_links` 20 passed; `config_open` 31 passed; `config_sources` 60 passed; `config_secrets` 64 passed; `preflight_layers` 105 passed. No swap case failed.
- `scripts/check.sh`, whole: above.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `ls -d ~/.pero` at the end: “No such file or directory”.

On Linux, once, in the container `pero-linux-dev1-139-1` of the image `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), as an ordinary user, the worktree mounted read-only, the build in `/tgt/139`. `cargo clean -p pero-config` came first (175 files, 59.5 MiB), and Cargo then compiled `pero-config` from the worktree for the unit tests and for the acceptance targets.

| Pass | Unit tests of `pero-config` | `config_link_premise` | `config_links` | `config_open` |
| --- | --- | --- | --- | --- |
| ext4 (`/e/dev1-139`) | 120 passed | 3 passed; no question without a text; case 3 counted 8 times `NotFound`, the fault of 136 M9 that Q3 names | 20 passed, “20 of 20 rounds passed” for each of its eleven swap cases | 31 passed, “20 of 20 rounds passed” for each of its thirteen |
| tmpfs | 120 passed | 3 passed; no question without a text, no `NotFound` | 20 passed, 20 of 20 for each | 31 passed, 20 of 20 for each |

### Not run

- Nothing on macOS 26. The arm of K1 behind a question without a text ran only against the doubles of the unit tests, on both systems; no system of the loop gave such an answer. The run of `check-macos` on the pushed branch is the first run of the fix against the fault (case 53).
- The whole check on Linux; the reading cases 40 to 46, which are the reviewer’s; the cases 52, 53 and 55.
- No workflow on GitHub was started, started again or cancelled. Nothing was pushed.

### Leftovers

The one container ran with `--rm` and ended by itself. No image was built, no volume was made, nothing was deleted but build output with `cargo clean`.

- `target/dev1-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree:
  - `ws/`: the scratch copy of the branch with the eight seeded rules, and `head.tar`, the archive from which it was unpacked. Its build output, 342 MiB, was removed with `cargo clean`;
  - `out/`: the output of the runs on the Mac, `rule-0.log` to `rule-8.log` of the seeded rules, and the output of the container run (`linux-run.log` and one file for each target and pass);
  - `check_section8_applied.py`, `run-linux.sh`, and `docker-run.log`, which is empty.
- The folder `/e/dev1-139` on the Docker volume `pero-linux-ext4`: 18 small files, the logs and the output of the container run. It is the person’s to remove.
- The folder `/tgt/139` on the Docker volume `pero-linux-target-137`: it holds `pero-config` built from the branch at 4162036. A later step that builds there runs `cargo clean -p pero-config` first.

## Development 2

Development, iteration 2, on the branch at 1dd2794, for `code-review-1.md` (changes requested: one P2, three P3). Tests only: no line of product code changed. Every path below is relative to the root of the repository.

### How each finding was closed

- **Finding 1 (P2), closed by three unit tests** at the end of the test module of `crates/pero-config/src/links.rs`, with the staging that section 5 allows (`about_at`, an answer of `about` by the number of the question, as a value or as an error). They have no number in `test-cases.md`; their statements are K1, points 1 to 3, and K4.

  | Test | What it stages | What it holds |
  | --- | --- | --- |
  | `an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error` | A link `l` to a folder; the text of `l` gives no text 2 times; the first question about `l` is answered by the system, “a symbolic link”, the second with an error. Once each with `PermissionDenied`, `NotFound` and `InvalidInput` | The walk of `<c>/l/f` ends with that error, of the same kind and not the one of 136 X14, with the count 0; the text was asked 2 times and the entry 2 times; the last question is the one about `l`; no question names a path through `l`, nor the folder behind it |
  | `an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part` | A folder `d` on the way, and a file `p` through `open_file`: the first question about the entry is answered “a symbolic link”, every later one by the system | The walk of `<c>/d/f` returns that path with the count 0, after 2 questions for the text of `d` and 2 about it, and goes on to `f`. The read returns the bytes of `p` in one attempt: 2 questions for its text, 3 about it (two of the walk, one of the look), and the text of `c` asked once |
  | `a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed` | An attempt with the bound 1 that has kept the text of one link; a second link whose text gives no text 1 time. Then a lookup with the bound 1 whose candidate leads through two links, the text of the second coming at its second question | `Halt::Full`, nothing asked after the text that did not fit, nothing asked behind the link. The lookup: `WorkdirError::Read` with the candidate and `more than 1 symbolic links were read`. With the bound 2 the same staging gives the folder |

- **Finding 2 (P3), left as it is and named here:** the test of case 26 (b) walks `<c>/g/h` with a folder `g`, and its row has a regular file `g` and the walk of `<c>/g`. The test is the stronger of the two: it shows that nothing is asked below the part. `test-cases.md` is the designer’s.
- **Finding 3 (P3), corrected** in the two places of this file, in “Acceptance tests” and in “Development 1”. The number is 79 (corrected again in development 3, for finding 2 of code review 2): a search for lines that start with `test result: `, with the space, finds 79 in the log of the check of step 2a (`target/acc-139/check.log`), 79 in the log of development 1 and 79 in the log of this iteration, one for each test program. The 94 that stood here came from a search without the space, which also counts 15 names of tests of a module `result`, written `test result::case_…`; the 106 before it counted 12 more names, of a module `result_check`. The sums were right.
- **Finding 4 (P3)** is for the designer.

### The five rules of the review

In a scratch copy of the branch at b61edfe, `target/dev2-139/ws/`, each rule seeded into the walk, from the second question for the text of one entry on, and chosen by an environment variable; nothing in the worktree’s own files was changed for it. `cargo test -p pero-config --lib --locked`, 123 tests, each run under a time limit of 170 seconds, macOS 27.3.1. Without a rule, and in the worktree with the product code unchanged: 123 passed.

| The seeded rule | Failed | The test that fails, and its message |
| --- | --- | --- |
| 1. An error of a later question about the entry is taken for “no link”, and the part is added | 1 | `an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error`: `unexpected end of the walk: Ok(Walked { path: […], links: 0 })` |
| 2. That error is dropped and the text is asked again | 1 | The same test: `unexpected end of the walk: Ok(Walked { … })`, the third question having given the text |
| 3. That error ends the attempt as out of date | 1 | The same test: `unexpected end of the walk: Err(Stopped { why: OutOfDate, links: 0 })` |
| 4. An entry that is no link at a later question ends the attempt as out of date | 1 | `an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part`: ``called `Result::unwrap()` on an `Err` value: Stopped { why: OutOfDate, links: 0 }`` |
| 5. A late text that does not fit into the kept texts is followed all the same | 1 | `a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed`: `unexpected answer: Ok((Place(Walked { … }), …))` |

Each of the five fails exactly one test, and no other test of the 123.

### That no product line changed

`git diff --stat 1dd2794 HEAD` before the notes: one file, `crates/pero-config/src/links.rs`, 165 insertions and no deletion. `git diff -U0 1dd2794 HEAD -- crates/pero-config/src/links.rs` has one hunk, `@@ -3493,0 +3494,165 @@`, and `mod tests` starts at line 762 of the file: the 165 lines are added at the end of the test module, and no line above line 3494 changed. No manifest and no lock file changed. `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0.

### What was run

On the Mac (macOS 27.3.1), in the worktree:

- `ls -d ~/.pero` at the start and at the end: “No such file or directory”. `df -h /System/Volumes/Data`: 83 GiB free.
- `cargo test -p pero-config --lib --locked`: 123 passed.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first of the acceptance runs: 1 passed.
- `scripts/check.sh`, once, whole, at b61edfe: exit 0, “all checks passed”. 79 result lines, the lines that start with `test result: ` with the space (corrected in development 3; 94 stood here): 3 947 passed, 0 failed, 0 ignored, which is the 3 944 of development 1 and the 3 new unit tests. No swap case failed. The four lines:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 8420 moves, 402304 times the text one, 397696 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 17300 moves, 800000 times a symbolic link; the text after it: 400437 times one, 399563 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 10167 moves, 400396 times the file of 1 byte, 399604 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.

### Not run

- Nothing on Linux but the lint: the change is three unit tests over doubles, with no branch by system. The new tests have not run on Linux; the check on GitHub and case 52 run them there.
- Nothing on macOS 26. No workflow on GitHub was started, started again or cancelled. Nothing was pushed.

### Departures

None. No process was stopped, and no file was edited with a script or a heredoc.

### Leftovers

No container ran. Nothing was deleted but build output with `cargo clean`.

- `target/dev2-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree: `ws/`, the scratch copy with the five seeded rules (its build output, 342 MiB, was removed with `cargo clean`); `head.tar`; `out/` with `rule-0.log` to `rule-5.log`, `links.diff` and the logs of the runs on the Mac.
- The leftovers of “Development 1” are as they were.

## Development 3

Development, iteration 3, on the branch at 24620a4, for `code-review-2.md` (changes requested: one P2, one P3). Tests only: no line of product code changed. Every path below is relative to the root of the repository.

### How each finding was closed

- **Finding 1 (P2), closed by turning the three tests of development 2 into loops**, in the test module of `crates/pero-config/src/links.rs`, with the staging they had (`text_at` through `no_text_times`, `about_at`) and nothing new in a double. Every failure message names the number of the question, and the bound where there is one. The expected values are those of the specification: the error itself with the count 0 (K1, point 1), the part added (K1, point 2), `Halt::Full` and the text of 137, `more than N symbolic links were read` (K1, point 3, with K4, point 1).

  | Test | The loop | What it holds at every step |
  | --- | --- | --- |
  | `an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error` | `n` from 2 to 16, each with `PermissionDenied`, `NotFound` and `InvalidInput`: the text of the link gives no text `n` times, the questions about it below the number `n` are answered by the system, “a symbolic link”, and the one of the number `n` is the error | The walk ends with that error, of the same kind and not the one of 136 X14, with the count 0; the text was asked `n` times and the entry `n` times; the last question is the one about the link; nothing names a path through the link or the folder behind it |
  | `an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part` | `n` from 2 to 16: every question about the entry below the number `n` is answered “a symbolic link”, the one of the number `n` by the system. A folder on the way through the walk, and a file at the last part through a read | The walk returns the path with the count 0, after `n` questions for the text and `n` about the entry, in turn, and goes on to the next part. The read returns the bytes in one attempt: `n` questions for the text of the file, `n` + 1 about it, the text of the folder asked once |
  | `a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed` | The bounds 1 and 3, and for each `n` from 2 to 16: the text of the late link comes at its question of the number `n`. An attempt that has kept as many texts as its bound, the same with the bound larger by one, and both again through a lookup whose candidate leads through one link more than the bound | At the bound: `Halt::Full`, the last question is the one that gave the text, `n` questions for the text and `n` − 1 about the entry, nothing asked behind the link; through the lookup `WorkdirError::Read` with the candidate and `more than <bound> symbolic links were read`. With room for one text more: the link is followed to its folder with the count 1, the end check holds, the text was asked `n` + 1 times (the walk and the end check); the lookup gives the folder in one attempt |

  The number of unit tests is unchanged, 123: three tests changed, none added.

- **Finding 2 (P3), corrected** in the four places of this file (in “Acceptance tests”, in “Development 1” and twice in “Development 2”): the number is 79. Counted here with a search for lines that start with `test result: `, with the space: 79 in `target/acc-139/check.log`, 79 in the logs of the checks of developments 1 and 2, and 79 in the log of this iteration. The 94 counted 15 names of tests of a module `result` as well, and the 106 another 12 of a module `result_check`.

### The fifteen rules of the review, and one more

In a scratch copy of the branch at 5866207, `target/dev3-139/ws/`, each rule seeded into the changed arm of `walk_from` and chosen by an environment variable; nothing in the worktree’s own files was changed for it. `cargo test -p pero-config --lib --locked`, 123 tests, each run under a time limit of 170 seconds, macOS 27.3.1. Without a rule, in the scratch copy and in the worktree with the product code unchanged: 123 passed. The loops stop at their first failing step, so the column names the first `n` that fails.

Short names: E is `an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error`, N is `an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part`, T is `a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed`.

| The seeded rule | From which question | Failed | The test, and where it fails |
| --- | --- | --- | --- |
| 1. (a) An error of the question about the entry is “no link”, and the part is added | the second on | 1 | E: `question 2, PermissionDenied: the walk went on` |
| 2. (b) That error is dropped and the text is asked again | the second on | 1 | E: `question 2, PermissionDenied: the walk went on` |
| 3. (c) That error ends the attempt as out of date | the second on | 1 | E: `question 2, PermissionDenied: unexpected end: OutOfDate` |
| 4. (d) An entry that is no link ends the attempt as out of date | the second on | 1 | N: `question 2: the walk ended: Stopped { why: OutOfDate, links: 0 }` |
| 5. (e) A late text that does not fit into the kept texts is followed | the second on | 1 | T: `bound 1, question 2: unexpected answer: Ok(…)` |
| 6. (a) | the third on | 1 | E: `question 3, PermissionDenied: the walk went on` |
| 7. (a) | the sixteenth only | 1 | E: `question 16, PermissionDenied: the walk went on` |
| 8. (b) | the third on | 1 | E: `question 3, PermissionDenied: the walk went on` |
| 9. (c) | the third on | 1 | E: `question 3, PermissionDenied: unexpected end: OutOfDate` |
| 10. (c) | the sixteenth only | 1 | E: `question 16, PermissionDenied: unexpected end: OutOfDate` |
| 11. (d) | the third on | 1 | N: `question 3: the walk ended: Stopped { why: OutOfDate, links: 0 }` |
| 12. (d) | the sixteenth only | 1 | N: `question 16: the walk ended: Stopped { why: OutOfDate, links: 0 }` |
| 13. (e) | the third on | 1 | T: `bound 1, question 3: unexpected answer: Ok(…)` |
| 14. (e) | the sixteenth only | 1 | T: `bound 1, question 16: unexpected answer: Ok(…)` |
| 15. (e) | the second on, only in an attempt whose bound is larger than 1 | 1 | T: `bound 3, question 2: unexpected answer: Ok(…)` |
| 16. The bound is judged before the entry is asked: the sixteenth question without a text ends the attempt as out of date | the sixteenth | 3 | E: `question 16, PermissionDenied: unexpected end: OutOfDate`; N: `question 16: the walk ended: Stopped { why: OutOfDate, links: 0 }`; and case 25, `a_link_that_never_gives_its_text_ends_the_attempt_after_sixteen_questions`, by its count of questions |

Each of the fifteen fails exactly one test, at the question and the bound where it was seeded. The sixteenth is the order of the two arms that the review names under K2; it now fails also where the sixteenth question about the entry is an error and where it says “no link”.

### That no product line changed

`git diff --stat 24620a4 HEAD` before the notes: one file, `crates/pero-config/src/links.rs`, 238 insertions and 127 deletions. `mod tests` starts at line 762 of the file. The hunk headers of `git diff -U0 24620a4 HEAD -- crates/pero-config/src/links.rs`, all below line 3494:

```text
@@ -3495,4 +3495,5 @@ mod tests {
@@ -3510 +3511,2 @@ mod tests {
@@ -3518,26 +3520,52 @@ mod tests {
@@ -3547,2 +3575,2 @@ mod tests {
@@ -3558,24 +3586,37 @@ mod tests {
@@ -3583,13 +3624,18 @@ mod tests {
@@ -3598,3 +3644,4 @@ mod tests {
@@ -3603,15 +3650,118 @@ mod tests {
@@ -3619,39 +3768,0 @@ mod tests {
```

No manifest and no lock file changed. `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0.

### What was run

On the Mac (macOS 27.3.1), in the worktree:

- `ls -d ~/.pero` at the start and at the end: “No such file or directory”. `df -h /System/Volumes/Data`: 71 GiB free at the start, 76 GiB before the whole build.
- `cargo test -p pero-config --lib --locked`: 123 passed.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first of the acceptance runs: 1 passed.
- `scripts/check.sh`, once, whole, at 5866207: exit 0, “all checks passed”. 79 result lines (lines that start with `test result: `): 3 947 passed, 0 failed, 0 ignored. No swap case failed. The four lines:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 850610 calls, 8044 moves, 428317 times the text one, 422293 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 14901 moves, 800000 times a symbolic link; the text after it: 401043 times one, 398957 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 10481 moves, 400689 times the file of 1 byte, 399311 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.

### Not run

- Nothing on Linux but the lint: the change is three unit tests over doubles, with no branch by system. The changed tests have not run on Linux; the check on GitHub and case 52 run them there.
- Nothing on macOS 26. No workflow on GitHub was started, started again or cancelled. Nothing was pushed.

### Departures

- The error test loops from the second question, as the finding asks; the first question is held by the tests of development 1.
- The two helpers `io_of` and `unwrap` of the three tests gave way to a `match` with a message of its own, so that a failure names the question and the bound.

No process was stopped, and no file was edited with a script or a heredoc.

### Leftovers

No container ran. Nothing was deleted but build output with `cargo clean`.

- `target/dev3-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree: `ws/`, the scratch copy with the sixteen seeded rules (its build output, 342 MiB, was removed with `cargo clean`); `head.tar`; `out/` with `rule-0.log` to `rule-16.log` and the logs of the runs on the Mac.
- The leftovers of “Development 1” and “Development 2” are as they were.

## Development 4

Development, iteration 4, on the branch at 2849490, for `code-review-3.md` (changes requested: one P2). Tests only: no line of product code changed, and no test or double that the branch had was changed. Every path below is relative to the root of the repository.

### How the finding was closed

**Finding 1 (P2), closed by five unit tests** added behind the last test of the test module of `crates/pero-config/src/links.rs`, with the doubles that exist (`text_at` and `about_at` of `Staged`; `Scripted` over `BuiltAsk`) and nothing new in a double. Three small helpers of the tests were added: `io_at` (the error of a walk, with a message that names the step), `scripted_pub` (the built values of case 29 (b), with one more link, `mine`, of the user of the questions) and `pub_then` (the expected record). Every loop runs `n` from 2 to 16, and every failure message names `n`. The expected values are those of the specification: the error itself with the count 0 (K1 point 3, 136 X3), the two texts of 136 X13 and X14 as case 29 (b) has them, the part never added (D1, K6), one text for one link in an attempt (K4 point 2).

| Test | The staging at step `n` | What it holds |
| --- | --- | --- |
| (a) `an_error_of_another_kind_at_a_later_question_for_the_text_ends_the_walk_with_it` | A link to a folder; its text gives no text `n` − 1 times and the question of the number `n` answers `NotFound`, `NotADirectory` or `Other`; every question about the entry is answered by the system, “a symbolic link” | The walk ends with that error, of the same kind and without the words of X14, with the count 0; the text was asked `n` times and the entry `n` − 1 times; the last question is the one for the text; nothing names a path through the link or the folder behind it |
| (b) `a_link_whose_text_may_not_be_read_at_a_later_question_is_the_error_of_the_link` | `Scripted`: `InvalidInput` `n` − 1 times and then `PermissionDenied` for the link `/pub/dark` | The error of 136 X14, `the symbolic link /pub/dark may not be read by the user of the daemon`, of the kind `PermissionDenied`, with the count 0; the text and the entry asked `n` times each, and nothing after |
| (c) `a_text_that_may_not_be_asked_at_a_later_question_for_what_is_no_link_is_that_error` | A folder; the questions about it below the number `n` are answered “a symbolic link”; the question of the number `n` for its text answers `PermissionDenied`. Once the question of the number `n` about the entry is answered by the system, “a folder”, and once it fails with `NotFound` | The walk ends with `PermissionDenied` itself, without the words of X14, with the count 0; the text and the entry asked `n` times each; the last question is the one about the entry; nothing names a path through the folder |
| (d) `a_text_that_comes_at_a_later_question_in_a_shared_folder_is_under_the_rule_of_x13` | `Scripted`: the text of `/pub/l501`, a link of another user at the last part of a folder that every user may write, comes at its question of the number `n`; the same for `/pub/mine`, the user’s own link | For `l501` the error of 136 X13 with its text, the count 0; the text asked `n` times, the entry `n` − 1 times by K1 and once by X13, behind the question about the folder. The own link is followed to `/src/f` with the count 1, its text asked `n` times |
| (e) `a_text_that_came_at_a_later_question_is_kept_and_not_asked_again` | An attempt of the bound 1; the text of a link on the way comes at its question of the number `n`; the path through the link is walked twice | Both walks end at the same place with the count 1; after the second the text is still asked `n` times and the entry `n` − 1 times; the end check holds and asks once more |

The number of unit tests is 128: the 123 of development 3 and these five.

### The cells of the changed arm

What the loop of `walk_from` reads: the number of the question, the answer for the text, the answer about the entry where it is asked, and the room of the kept texts. Every cell, with the unit test that holds it at every `n` from 2 to 16. “Loop 1”, “loop 2” and “loop 3” are the three tests of development 3: `an_error_of_a_later_question_about_an_entry_ends_the_walk_with_that_error`, `an_entry_that_is_no_link_at_a_later_question_is_added_as_a_part`, `a_text_that_comes_late_into_an_attempt_at_its_bound_is_not_followed`.

| The answer for the text at question `n` | Then | What the walk does | Held at every `n` from 2 to 16 by |
| --- | --- | --- | --- |
| A text | There is room | Kept, followed, counted once | Loop 3, the side with room (the walk and the lookup), for the bounds 2 and 4; (e) for the bound 1 |
| A text | There is room, and the link is crossed again in the attempt | The kept text answers; no further question for the text | (e) |
| A text | No room | The error of the bound; nothing asked behind the link | Loop 3, for the bounds 1 and 3, through the attempt and through the lookup |
| A text | The last part, in a folder that every user may write, the link of another user | The error of 136 X13 | (d), `l501` |
| A text | The same folder, the user’s own link | Followed | (d), `mine` |
| `InvalidInput` | The question about the entry fails | That error, the count 0 | Loop 1, with three kinds of error |
| `InvalidInput` | The entry is no link | The part is added, the walk goes on | Loop 2, a folder through the walk and a file through a read |
| `InvalidInput` | The entry is a link, `n` below 16 | The text is asked again, in place | Every loop and each of (a) to (e) on its way to `n`: each counts the questions for the text and about the entry |
| `InvalidInput` | The entry is a link, `n` = 16 | The attempt is out of date | Case 25, `a_link_that_never_gives_its_text_ends_the_attempt_after_sixteen_questions` (this cell exists at 16 only) |
| `PermissionDenied` | The entry is a link | The error of 136 X14 | (b) |
| `PermissionDenied` | The entry is no link | The error itself | (c), the entry answered by the system |
| `PermissionDenied` | The question about the entry fails | The error of the question for the text itself | (c), the entry fails |
| An error of another kind | The entry is not asked | That error, the count 0 | (a), with three kinds of error |

The room of the kept texts is read only where a text came; an error ends the walk before it, and “no link” keeps nothing. The first question of each cell is held by the tests that review 3 names in its table (the tests of 136 and 137, and the cases 20 to 26 and 29 to 30).

### The ten rules of review 3

In a scratch copy of the branch at ac7d76c, `target/dev4-139/ws/`, each rule seeded into `walk_from` and chosen by an environment variable; nothing in the worktree’s own files was changed for it. `cargo test -p pero-config --lib --locked`, 128 tests, each run under a time limit of 170 seconds, macOS 27.3.1. Without a rule, in the scratch copy and in the worktree with the product code unchanged: 128 passed. A loop stops at its first failing step, so the column names the first `n` that fails.

| The seeded rule | From which question | Failed | The test, and where it fails |
| --- | --- | --- | --- |
| 17. An error of another kind is “no link”, and the part is added | the second on | 1 | (a): `question 2, NotFound: unexpected end of the walk: Ok(Walked { … })` |
| 18. The same | the sixteenth only | 1 | (a): `question 16, NotFound: … Ok(Walked { … })` |
| 19. An error of another kind is dropped, and the text is asked again | the second on | 1 | (a): `question 2, NotFound: … Ok(Walked { … })` |
| 20. An error of another kind ends the attempt as out of date | the second on | 1 | (a): `question 2, NotFound: … Err(Stopped { why: OutOfDate, links: 0 })` |
| 21. `PermissionDenied` is “no link”, and the part is added | the third on | 2 | (b): `question 3: … Ok(Walked { … })`; (c): `question 3, the entry fails: false: … Ok(Walked { … })` |
| 22. The same | the sixteenth only | 2 | (b) and (c), each at `question 16` |
| 23. `PermissionDenied` ends the attempt as out of date | the third on | 2 | (b) and (c), each at `question 3`: `Err(Stopped { why: OutOfDate, links: 0 })` |
| 24. `PermissionDenied` is returned as it is, not as the error of 136 X14 | the third on | 2 | (b): `question 3`, the text `permission denied` in the place of the text of X14; (c): `question 3`, the entry asked 2 times and not 3 |
| 25. The error of 136 X14 is returned without the question about the entry | the third on | 2 | (b): `question 3`, by the record of the questions; (c): `question 3`, the words of X14 for a folder |
| 26. The rule of 136 X13 is not applied to a text of the third question or later | the third on | 1 | (d): `question 3: unexpected end of the walk: Ok(Walked { path: /src/f, links: 1 })` |

Eight narrower forms, which the review names under “What was not run”, were seeded as well, and each fails:

| The seeded rule | From which question | Failed | Where |
| --- | --- | --- | --- |
| 27. An error of another kind is “no link” | the third on | 1 | (a), `question 3` |
| 28. An error of another kind is dropped, and the text is asked again | the third on | 1 | (a), `question 3` |
| 29. An error of another kind ends the attempt as out of date | the third on | 1 | (a), `question 3` |
| 30. The same | the sixteenth only | 1 | (a), `question 16` |
| 31. `PermissionDenied` ends the attempt as out of date | the sixteenth only | 2 | (b) and (c), `question 16` |
| 32. `PermissionDenied` is returned as it is | the sixteenth only | 2 | (b) and (c), `question 16` |
| 33. The error of X14 without the question about the entry | the sixteenth only | 2 | (b) and (c), `question 16` |
| 34. The rule of X13 is not applied | the sixteenth only | 1 | (d), `question 16` |

### The sixteen rules of development 3, run again

In the same scratch copy, with the same numbers as in “Development 3”. The three loops did not change; the table is as it was, and each rule fails the same test at the same step, now among 128 tests.

| Rule | Failed | Where |
| --- | --- | --- |
| 1. (a) of review 2, the second on | 1 | Loop 1, `question 2` |
| 2. (b), the second on | 1 | Loop 1, `question 2` |
| 3. (c), the second on | 1 | Loop 1, `question 2` |
| 4. (d), the second on | 1 | Loop 2, `question 2` |
| 5. (e), the second on | 1 | Loop 3, `bound 1, question 2` |
| 6. (a), the third on | 1 | Loop 1, `question 3` |
| 7. (a), the sixteenth only | 1 | Loop 1, `question 16` |
| 8. (b), the third on | 1 | Loop 1, `question 3` |
| 9. (c), the third on | 1 | Loop 1, `question 3` |
| 10. (c), the sixteenth only | 1 | Loop 1, `question 16` |
| 11. (d), the third on | 1 | Loop 2, `question 3` |
| 12. (d), the sixteenth only | 1 | Loop 2, `question 16` |
| 13. (e), the third on | 1 | Loop 3, `bound 1, question 3` |
| 14. (e), the sixteenth only | 1 | Loop 3, `bound 1, question 16` |
| 15. (e), the second on, a bound larger than 1 | 1 | Loop 3, `bound 3, question 2` |
| 16. The bound judged before the entry is asked | 3 | Loop 1 and loop 2 at `question 16`, and case 25 |

### That no product line changed

`git diff --stat 2849490 HEAD` before the notes: one file, `crates/pero-config/src/links.rs`, 295 insertions and no deletion. `git diff -U0 2849490 HEAD -- crates/pero-config/src/links.rs` has one hunk, `@@ -3769,0 +3770,295 @@ mod tests {`, and `mod tests` starts at line 762 of the file: the 295 lines are added behind the last test of the module, and no line above line 3770 changed, so the three loops are as review 3 read them. No manifest and no lock file changed. `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/`: exit 0.

### What was run

On the Mac (macOS 27.3.1), in the worktree:

- `ls -d ~/.pero` at the start and at the end: “No such file or directory”. `df -h /System/Volumes/Data`: 78 GiB free before the whole build.
- `cargo test -p pero-config --lib --locked`: 128 passed.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first of the acceptance runs: 1 passed.
- `scripts/check.sh`, once, whole, at ac7d76c, the commit that holds the tests: exit 0, “all checks passed”. 79 result lines (lines that start with `test result: `): 3 952 passed, 0 failed, 0 ignored, which is the 3 947 of development 3 and the 5 new unit tests. No swap case failed. The four lines:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 9794 moves, 399995 times the file of 1 byte, 400005 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 14961 moves, 800000 times a symbolic link; the text after it: 401440 times one, 398560 times two, 0 times none, 0 times anything else
  config_link_premise: case 1: 4 of 4 rounds passed; 805255 calls, 8264 moves, 404544 times the text one, 400711 times the text two, 0 questions without a text, at most 0 of them in one call
  ```

- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.

### Not run

- Nothing on Linux but the lint: the change is five unit tests over doubles, with no branch by system. The new tests have not run on Linux; the check on GitHub and case 52 run them there.
- Nothing on macOS 26. No workflow on GitHub was started, started again or cancelled. Nothing was pushed.
- The branch was not updated with main; that is the publish session’s.

### Departures

- One test more than the four that the review names: (e), for the cell “a text that came late is crossed again in the attempt”.
- (a) runs with three kinds of error, `NotFound`, `NotADirectory` and `Other`; the review asks for `NotFound` and one more.
- (d) also walks the user’s own link, so that a rule that refuses every late text in a shared folder fails too.
- The check ran while this section was being written, so the notes were not committed at that moment; the commit after it changes `notes.md` only.
- This section stands before the section “Code review 3” of this file, not after it.
- Some shell calls of this iteration and of development 3 joined a test run and a search of its log file with `;` in one call. No shell loop was used.

No process was stopped, and no file was edited with a script or a heredoc.

### Leftovers

No container ran. Nothing was deleted but build output with `cargo clean`.

- `target/dev4-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree: `ws/`, the scratch copy with the 34 seeded rules (its build output, 344 MiB, was removed with `cargo clean`); `head.tar`; `out/` with `rule-0.log` to `rule-34.log` and the logs of the runs on the Mac.
- The leftovers of the developments 1 to 3 are as they were.

## Code review 3

The review is `code-review-3.md`: changes requested, with one P2 finding on the unit tests. It also rules on the eight answers of run 53008539593 of `check-macos`, which ran the walk of main.

It ran `scripts/check.sh` once on the Mac of the loop, and the unit tests of `pero-config` once on Linux, in one container that was started with `--rm` and ended by itself. No image was built or pulled and no volume was made. No workflow was started, started again or cancelled. Nothing was deleted but build output with `cargo clean`, and no process was ended with a signal. `ls -d ~/.pero` at the start and at the end of the session: “No such file or directory”, both times.

### Leftovers

- `target/cr3-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree: `ws/`, the scratch copy of the head with the seeded rules and the tests of the review (its build output, 383 MiB, was removed with `cargo clean`); `head.tar`; `out/` with the logs; `summarise.py`; `linux-outer.sh` and `linux-inner.sh`, the two scripts of the container run.
- `target/cr1-139/` and `target/cr2-139/`, the scratch folders of the code reviews 1 and 2, are as those reviews list them; they were read and not written.
- The folder `/e/cr3-139` on the Docker volume `pero-linux-ext4`: three small files, the logs of the container run.

## Code review 4

The review is `code-review-4.md`: approved, with two P3 findings for the backlog. Finding 1 of review 3 is closed, and the review states that the cell table of “Development 4” is whole.

It ran `scripts/check.sh` once on the Mac of the loop, and the unit tests of `pero-config` once on Linux, in one container that was started with `--rm` and ended by itself. No image was built or pulled and no volume was made. No workflow was started, started again or cancelled. Nothing was deleted but build output with `cargo clean`, and no process was ended with a signal. `ls -d ~/.pero` at the start and at the end of the session: “No such file or directory”, both times.

### Leftovers

- `target/cr4-139/` in the task worktree, ignored by git; it can only be removed with `rm`, or goes with the worktree: `ws/`, the scratch copy of the head with the seeded rules and the tests of the reviews (its build output, 355 MiB, was removed with `cargo clean`); `head.tar`; `out/` with the logs; `summarise.py` and `check_sums.py`; `linux-outer.sh` and `linux-inner.sh`, the two scripts of the container run.
- `target/cr1-139/`, `target/cr2-139/` and `target/cr3-139/` are as the earlier reviews list them; they were read and not written.
- The folder `/e/cr4-139` on the Docker volume `pero-linux-ext4`: three small files, the logs of the container run.
- `/tgt/139` on the Docker volume `pero-linux-target-137` holds the unit tests of `pero-config` built from 763e204.

## Integration 1

The report is `integration-1.md`: approved. The branch was merged locally with main `355e126` in the merge commit `0bafe11`, with no conflict. No test failed, either on the Mac or on Linux. Four containers ran, each with `--rm`, and each ended by itself. No workflow was started, and nothing was pushed. `ls -d ~/.pero` at the start and at the end: “No such file or directory”.

### Leftovers

- `target/it1-139/` in the task worktree, ignored by git: the container scripts and the logs.
- `/e/it1-139` on the Docker volume `pero-linux-ext4`: the logs of the container runs.
- The empty folder `/tgt/u139` on the Docker volume `pero-linux-target-137`; its build folder was removed with `cargo clean`.

## Publish

Attempt 1, at the head `de8b05d`. What is below ran before the one push; nothing is committed after it, so the results of the push, of the Linux check and of the run of `check-macos` (V2 to V5) are in the report of the publish session and on the board, not here.

- `ls -d ~/.pero` at the start: “No such file or directory”. The free space of the data volume: 55 GiB.
- `git fetch origin`: `origin/main` is still `355e126`, which the branch holds by the merge `0bafe11`. No merge was made.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole, on the Mac of the loop (macOS 27.3.1): exit 0, “all checks passed”. 79 result lines (lines that start with `test result: `), 3 953 passed, 0 failed, 0 ignored; every result line is `ok`. The unit tests of `pero-config` 128; `config_link_premise` 3, `config_links` 20, `config_open` 31, `platform_open` 31. Every swap case wrote “2 of 2 rounds passed”: 11 of `config_links` and 13 of `config_open`. The four lines of the premise target:

  ```text
  config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
  config_link_premise: case 1: 4 of 4 rounds passed; 1252750 calls, 8493 moves, 622676 times the text one, 630074 times the text two, 0 questions without a text, at most 0 of them in one call
  config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 16477 moves, 800000 times a symbolic link; the text after it: 402872 times one, 397128 times two, 0 times none, 0 times anything else
  config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 8711 moves, 413759 times the file of 1 byte, 386241 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
  ```

- The Linux lint, `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning.
- The test step of `scripts/check.sh` has `--no-fail-fast` (V1).
- The freeze: `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/tests/config_link_premise/`: exit 0. Against `origin/main` the branch adds, below `tests/acceptance/`, the five files of `tests/acceptance/tests/config_link_premise/` and changes no other file there; below `crates/` it changes `crates/pero-config/src/links.rs` only; no manifest and no lock file.
- The lines that the branch adds against `origin/main` were searched for an absolute path of the machine of the loop and for a user or account name: none. The only paths below `/home` are those of the user `pero` inside the containers.
- No Docker, no container, no process ended with a signal, nothing deleted.

### Leftovers

- `target/publish-139/` in the task worktree, ignored by git: the output of the check and of the lint, the diff of the branch, the body of the pull request and, after the push, the log of the run on macOS.
