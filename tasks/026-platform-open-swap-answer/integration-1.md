Verdict: approved

# 026-platform-open-swap-answer: integration 1

Tested: the local task branch at b2545cb, standing on main 18f3b9d (main has not moved), in the task worktree, on this Mac (macOS, arm64, 12 processors, an ordinary user), with other sessions building and testing beside it (load average 6.6 to 21.3 during the runs). Every command ran under a time limit (`perl -e 'alarm shift; exec @ARGV' <s>`), and every output is under `target/it1-026/`.

## Findings

No P0, P1, P2 or P3 finding. No test failed, no run met its alarm or the 60 s watchdog of a round, and no swap case named an answer that its case does not allow (the rule of 135; specification, P3 and 9.3).

**The Linux branch of this change has not run, in any form, in this step.** Nothing in this loop runs Linux. On macOS only the macOS branch ran: 2 rounds a case, the answer (c) not allowed, no line of the system. The third answer of the cases 24 and 25, the 20 rounds, the line of the system with its two reads of `/proc`, the branch of `folder_on_linux` that answers `Some(2)`, and case 44 as a strict case on Linux wait for the one Linux run of the pull request (cases 56 and 57). What holds them until then: the lint for `x86_64-unknown-linux-gnu` (clean, below), the acceptance crate having no `cfg` so both branches compile on both systems, case 58 (which takes the Linux branch of the judge in every Linux run), case 59 (the text of the line of the system, on both systems), and the readings of the cases 47, 49, 51 and 60 in code review 1.

### Flaky

None. The known harness race (`pero_exe()`) and the known rare failure of case 41 of `dashboard_ui` did not occur.

### Failure in merged code

None.

## What ran

### 1. `scripts/check.sh` (case 53)

On the clean tree at b2545cb (`git status --porcelain` empty): exit 0, `==> all checks passed` (`check-1.txt`, `check-1-results.txt`). All six steps ran: dashboard install, dashboard check, formatting, linter, build, tests.

- 64 test result lines, **2 869 passed, 0 failed, 0 ignored**.
- `platform_open`: `30 passed; 0 failed`, finished in 4.74 s, with its four lines of numbers, each `2 of 2 rounds passed`, (c) 0 times in the cases 24 and 25, and no line of the system.
- Unit tests of `pero-platform`: `74 passed`; of `pero-config`: `79 passed`.
- `config_secrets` 64 passed; `skeleton` 43 passed.
- Targets with 0 tests (ran, nothing to run): the unit tests of `pero-dashboard`, `pero-engine`, `pero-ops`, `pero-preflight`, `pero-scheduler`, and the doc tests of every crate. No target was skipped.
- Parts that report themselves as not run, on macOS, unchanged by this task and known: `config_sources: case 26 did not run: the file system refuses a name that is not UTF-8 (part a, on Macos)`, and `pero-config: a unit test of the scan did not run with a real name: the file system refuses a name that is not UTF-8`.

### 2. Case 52 through `cargo test`, twenty times in a row

`cargo test -p pero-acceptance --test platform_open --locked`, each under an alarm of 300 s, standard output and standard error kept apart (`runs/c52-NN.out`, `.err`), read by `target/it1-026/analyze.py` (`c52-analysis.txt`):

- **20 of 20 runs: exit 0, `30 passed; 0 failed`.**
- Every run: exactly four lines of numbers, for the cases 24, 25, 43 and 44, each `2 of 2 rounds passed`; the cases 24 and 25 end with `0 times (c) on Linux only: NotRegular(Folder) with the path t/p`; case 44 names two answers; **no line that begins with `platform_open: the system`**; no other `platform_open:` line. Besides cargo's two lines, standard error held nothing else.
- Time of the target per run (the `finished in` of the test runner): 3.96, 3.51, 4.07, 3.51, 3.99, 4.10, 4.14, 4.15, 4.21, 4.11, 4.11, 3.76, 4.13, 4.05, 3.53, 3.30, 3.31, 4.35, 3.99, 3.81 s. Wall time of the cargo call 3.42 to 4.48 s.
- Sums over 40 rounds a case: case 24, 800 000 calls, 143 827 moves, 399 368 times (a), 400 632 times (b), **0 times (c)**; case 25, 800 000 calls, 141 864 moves, 394 301, 405 699, **0**; case 43, 8 253 798 calls, 80 232 moves, 124 966 (a), 8 115 191 (b), 13 641 times its own (c); case 44, 800 000 calls, 63 563 moves, 400 213 (a), 399 787 (b).

The lines of one run, the first (`runs/c52-01.err`), whole:

```text
platform_open: case 24: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 6815 moves, 20082 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19918 times (b) Ok(0640, me, 20) whose file gives twenty bytes y, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
platform_open: case 25: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 6846 moves, 19721 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20279 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
platform_open: case 43: 2 of 2 rounds passed; the numbers of the reader: 412955 calls returned, 4004 moves, 5855 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 406456 times (b) NotRegular(Link) with the path t/p: the name was the link, 644 times (c) Io with the path t/p whose source has the number of a link in a circle
platform_open: case 44: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3333 moves, 19972 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20028 times (b) Ok(0640, me, 20) whose file gives twenty bytes y
```

### 2b. The built binary, four copies at once, three rounds

`target/debug/build/pero-acceptance/ce308899e287c12a/out/platform_open-ce308899e287c12a` (the binary that the cargo runs above used, fresh for the head), each copy under `perl -e 'alarm shift; exec @ARGV' 300` (`runs/par-rR-cC.*`, `par-analysis.txt`):

- **12 of 12 runs: exit 0, `30 passed; 0 failed`**, the same four lines with `2 of 2 rounds passed`, (c) 0 times, no line of the system, and nothing else on standard error.
- Time of the target: round 1 12.82 to 12.86 s, round 2 12.29 to 12.35 s, round 3 13.16 to 13.20 s; load average 13.0, 17.3 and 21.3 at the start of the three rounds.
- Sums over 24 rounds a case: case 24, 480 000 calls, 0 times (c); case 25, 480 000 calls, 0 times (c); case 43, 5 933 235 calls; case 44, 480 000 calls.

### 3. The rule of task 135

Over the 32 runs of the target and the one in the check (66 rounds of each swap case), no swap case failed, so nothing named an answer, nothing was rerun, and no watchdog fired.

### 4. The neighbouring targets, each alone

Each through cargo, under an alarm of 300 s (`neighbours.txt`, `runs/n-*.txt`):

| Target | Runs | Result each run |
| --- | --- | --- |
| `config_secrets` (frozen, task 132, the secrets read of `pero-config`) | 5 | 64 passed, 0 failed |
| `platform` (frozen, the platform module) | 5 | 64 passed, 0 failed |
| `config_sources` (frozen, task 134, `WorkflowFile::read`) | 3 | 60 passed, 0 failed; its case 26 part (a) reports “did not run” on macOS, as in the check |
| `cargo test -p pero-platform --lib` | 5 | 74 passed, 0 failed; case 45, `open::tests::look_refuses_a_folder_handle_when_the_path_names_a_regular_file`, ok in all 5 |
| `cargo test -p pero-config --lib` | 5 | 79 passed, 0 failed |

The frozen target of task 135 for the open of the secrets file is `platform_open` itself (points 1 and 2).

### 5. The end-to-end skeleton

`cargo test -p pero-acceptance --test skeleton --locked`, 5 times alone: 43 passed, 0 failed each time; and once in the check.

### 6. Documentation and the Linux lint (case 54)

- `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps --locked`: exit 0, no warning, in the worktree's `target/` and again from nothing in a build folder of my own (`doc.txt`, `doc-fresh.txt`). The page of `open_regular` holds `Three limits` and no longer `never affected`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning, in the worktree's `target/` (cached) and again from nothing in my own build folder, 102 crates checked, `pero-platform` and `pero-acceptance` among them (`clippy-linux.txt`, `clippy-linux-fresh.txt`). The target is installed, so the exception of case 83 of 014 does not apply.

### 7. The kind C cases

- **52**: passes (point 2).
- **53**: passes, exit 0 (point 1).
- **54**: passes, exit 0 (point 6).
- **55**: passes (`case55.txt`). `git diff --stat main...HEAD` lists 15 files, all of W1: `crates/pero-platform/src/open.rs`, `docs/open-questions.md`, the seven files of this task folder, `tasks/135-config-secrets-open/spec.md` and `test-cases.md`, and the three files of `tests/acceptance/tests/platform_open/` (`main.rs`, `support/swap.rs`, `swapped.rs`). `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md .github crates/pero-platform/Cargo.toml crates/pero-platform/src/lib.rs crates/pero-platform/src/sys tests/acceptance/Cargo.toml tests/acceptance/src` prints nothing (exit 0), and the same for each of the other 31 entries under `tests/acceptance/tests/`.
- **The freeze**: `git diff --exit-code 7cb68e3 HEAD -- tests/acceptance/` prints nothing. Under `tests/acceptance/` the branch changes exactly the three files that `notes.md` lists (“Acceptance tests”, “The files”) and no other. No commit of the branch has a `Co-Authored-By` line.

## For the publish: what the Linux run must show (cases 56 and 57)

Not run here; this is for the developer session that publishes and for its report (specification, 9.2, 9.3 and P2; test cases 56 and 57; code review 1, finding 1).

**How to get the lines.** With the id of the run of `check (ubuntu-latest)` on the pull request:

```sh
mkdir -p target/publish-026
gh run view <run-id> --log > target/publish-026/check-log.txt
grep -F 'platform_open: ' target/publish-026/check-log.txt
awk '/Running tests\/platform_open\/main.rs/{f=1} f && /test result:/{print; exit}' target/publish-026/check-log.txt
```

Each log line carries the prefix `check (ubuntu-latest)<TAB>Build, formatting, linter and tests<TAB><timestamp> ` before the text; the `grep -F` finds the lines anywhere in the line, and the report copies the text after the timestamp.

**What must be there, all of it, for case 56 to pass:**

1. The test result of the target: `test result: ok. 30 passed; 0 failed; ...`.
2. Exactly four lines of the cases, one each for 24, 25, 43 and 44, each with `20 of 20 rounds passed`:
   - `platform_open: case 24: 20 of 20 rounds passed; the numbers of the reader: C calls returned, M moves, K times (a) Ok(0600, me, 10) whose file gives ten bytes x, K times (b) Ok(0640, me, 20) whose file gives twenty bytes y, K times (c) on Linux only: NotRegular(Folder) with the path t/p`
   - `platform_open: case 25: 20 of 20 rounds passed; ... K times (a) ..., K times (b) NotRegular(NamedPipe) with the path t/p, K times (c) on Linux only: NotRegular(Folder) with the path t/p`
   - `platform_open: case 43: 20 of 20 rounds passed; ...` with its three answers (a), (b), (c) of 135.
   - `platform_open: case 44: 20 of 20 rounds passed; ...` with two answers, (a) and (b).
3. Exactly one line of the system: `platform_open: the system: kernel <release, expected 7.0.0-...-azure or -aws>; processors <N>; the folder of a round /tmp/.tmpXXXXXX; its mount <mount point>, type <file system type>, source <source>, options <mount options> and <options of the file system>`.

**How the count of (c) is read.** In the lines of the cases 24 and 25 the count of (c) is the third `K times`, the one before `(c) on Linux only`. The report gives both counts with the calls `C` of the same line.

- 0 or more times, and at most `C / 1000` in each of the two cases: the first or second row of 9.3, merge.
- More than `C / 1000` in either case (with the floors that is more than 400 when `C` is 400 000): P4 and the third row of 9.3. The test is green, but the report states it as a finding; merge is not held by this alone, and the main session opens a task.

**A green run that is a failed case 56** (code review 1, finding 1, as the main session reads it): a line of a case missing, or one that does not say `20 of 20 rounds passed`; no line of the system, or more than one; or a line of the system whose mount is `not read:`. Then, as with a failed integration test, the task goes back (CLAUDE.md, “A failed integration test is a P0 or P1 finding”). Note that case 56 as written allows a part that “was not read, with the error”, and code review 1 read a mount `not read:` as allowed; the stricter reading here is the main session's addition, so the main session applies it as it decides.

**A green run that does not hold the merge but opens a task**: the line of the system names a file system type other than `ext4` for the mount of the folder (fourth row of 9.3).

**A red run (case 57):** not started again to make it pass. The report names the row of 9.3 that the failing message meets (a third answer in case 44 or a fourth in case 43; another error or a wrong `Ok` in the cases 24 and 25; a held call; a round that failed in its own setup; a failing case 58 or 59) and copies the line of the system. Only a round that the watchdog ended while all its numbers were still rising may be rerun once, and that is recorded.

## What did not run

- Nothing on Linux (see Findings): the Linux branch of the change is held only by the lint for `x86_64-unknown-linux-gnu`, the cases 58 and 59, and reading, until the pull request's check.
- Nothing as the user 0; no container tool, no virtual machine, no network.
- The nightly macOS workflow.

## Leftovers

- `target/it1-026/`, ignored by git: `analyze.py`, the outputs of the check, of the 32 runs (`runs/`), of the neighbouring targets, of `cargo doc` and of the lints. My own build folder `target/it1-026/fresh/` was emptied with `cargo clean --target-dir`. Left in place; it goes with the worktree. The worktree's `target/` was not cleaned, and the folders of other sessions were not touched.
- Processes: after the last run, `pgrep -fl "platform_open|config_secrets|skeleton-|scripts/check.sh|026-platform-open-swap-answer"` printed nothing. Nothing was killed, no `rm` was run, and no tracked file other than this one was written.
