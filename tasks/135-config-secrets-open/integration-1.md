Verdict: approved

# 135-config-secrets-open: integration 1

Run in the task worktree on the local branch `task/135-config-secrets-open` at 70716cf (code review 1, approved), on a clean tree. The branch holds main 5fd30e1; main is now 29ab853 and was not merged in (the publish step does that). macOS only (Darwin 27.3, arm64, 12 processors), as the ordinary user 502. Scratch and logs are in `target/it1-135/` of the worktree.

Open: 0 P0, 0 P1, 0 P2, 1 P3.

**In short.** `scripts/check.sh` is green (2 633 passed). The four targets this task adds or leans on gave the same result in 80 of 80 runs. The swap cases 24, 25 and 43 ran 405 more rounds, with up to 16 copies of the target at once and at a load average of up to 88. **None gave an answer that is not allowed.** 81 rounds were ended by the 60 s watchdog, and every one of them was in a run of 12 or 16 copies at macOS background priority (`taskpolicy -b`). In each of them the reader's numbers were still going up, and none of them happens again when the target runs alone, at that priority or at normal priority. This is no finding against the function. It shows how much room the floor of moves in case 43 leaves on a starved machine, and that is recorded as P3 finding 1. The skeleton and the two `pero-config` targets that will call the function pass. The freeze holds. No process or temporary folder of mine was left behind.

## Findings

### P3

1. **P3. Under heavy starvation, the floor of 2 000 moves in case 43 cannot be reached within the 60 s watchdog.** The rule is in `test-cases.md`, convention "The swap", end condition (3). The specification, section 7, "Load", says: "A loaded machine does make a round longer … the floors are counted in calls and moves, not in time". With 12 or 16 copies of the target started at once under `taskpolicy -b` (36 to 48 swap rounds at once on throttled cores, at a load of 56 to 82), every round of case 43 was ended by the watchdog. At that moment the reader had made 68 281 to 146 793 calls (floor 20 000, met), but the swapper had made only 743 to 1 601 of its 2 000 moves: making a hard link is slow at background priority. Some rounds of cases 24 and 25 ended the same way, just short of their floors (see the table below). No answer was disallowed. The same rounds pass:
   - with one copy at background priority: 10 of 10, 5.4 to 7.3 s;
   - with 8 copies at background priority: 8 of 8, up to 40.5 s;
   - with 16 copies at normal priority: 32 of 32, up to 18.0 s at a load of 88.

   A check run starts one test binary at a time, so none of this happens in `scripts/check.sh` as it stands, and the target itself is correct. It matters only if a future runner is far slower than this machine at background priority. If so, the watchdog output tells it apart: every condition except the moves floor is met. Backlog only. There is nothing to change now.

## 1. `scripts/check.sh` (case 37)

Run once on the clean tree, from the build folder as it was: **exit 0**, "all checks passed", 32 s wall time, load average 9.8 at the end. There were 60 result lines: **2 633 passed, 0 failed, 0 ignored**. By target:

| Target | Result |
| --- | --- |
| `platform_open` | 27 passed |
| `pero-platform` unit tests | 74 passed |
| `platform` | 64 passed |
| `platform_group_members` | 15 passed |
| `skeleton` | 43 passed |
| `config_secrets` | 64 passed |
| `config_sources` | 60 passed. It also prints the known line "case 26 did not run: the file system refuses a name that is not UTF-8 (part a, on Macos)", from merged 134 |

The log contains no `unused` and no `FAILED`. These counts are the same as code review 1 reported. Log: `target/it1-135/check.log`.

## 2. Flakiness: ten runs with default threads and ten with one thread

Each run started the built test binary directly, under `perl -e 'alarm shift; exec @ARGV' 300`. No run hit the alarm. Script: `target/it1-135/run-flaky.sh`. Logs: `target/it1-135/flaky/`.

| Binary | Default threads | `--test-threads=1` | Slowest run |
| --- | --- | --- | --- |
| `platform_open` | 10 of 10: 27 passed | 10 of 10: 27 passed | 1.29 s (default), 2.51 s (one thread) |
| `platform` | 10 of 10: 64 passed | 10 of 10: 64 passed | 0.38 s, 0.60 s |
| `platform_group_members` | 10 of 10: 15 passed | 10 of 10: 15 passed | 1.72 s, 2.38 s |
| `pero-platform` unit tests | 10 of 10: 74 passed | 10 of 10: 74 passed | 0.04 s, 0.07 s |

**Every run gave the same result.** No output had a panic, a watchdog message or a user-0 line. The slowest run of `platform_open` took **2.51 s**, with one thread. Together with `scripts/check.sh` and the run in point 5, `platform_open` ran 22 times in all. That covers case 39, which asks for 20.

## 3. The swap cases 24, 25 and 43 under load

Each copy is the built `platform_open` binary with the filter `swapped`, so the three cases run at once in one process. Each copy ran under an alarm of 300 s, and no copy hit it. The load is the one-minute load average from `vm.loadavg`, sampled every second while the copies ran. The machine was also in use by other sessions. Script: `target/it1-135/run-load.sh`. Logs: `target/it1-135/load/`.

| Run | Copies at once × rounds | Copies passed | Slowest copy | Highest load seen |
| --- | --- | --- | --- | --- |
| Alone | 1 × 10 | 10 of 10 | 1.19 s | 5.7 |
| 4 at once | 4 × 3 | 12 of 12 | 4.03 s | 12.9 |
| 8 at once | 8 × 2 | 16 of 16 | 8.21 s | 26.3 |
| 16 at once | 16 × 2 | 32 of 32 | 18.01 s | 87.6 |
| `taskpolicy -b`, alone | 1 × 5 | 5 of 5 | 7.34 s | 81.7 |
| `taskpolicy -b`, 8 at once | 8 × 1 | 8 of 8 | 40.50 s | 50.2 |
| `taskpolicy -b`, 16 at once | 16 × 1 | 0 of 16: watchdog (41 rounds) | 60.79 s | 78.6 |
| `taskpolicy -b`, alone, again | 1 × 5 | 5 of 5 | 6.86 s | 52.9 |
| `taskpolicy -b`, 12 at once | 12 × 1 | 0 of 12: watchdog (case 43 in all 12; 24 and 25 passed) | 60.76 s | 55.8 |
| `taskpolicy -b`, 16 at once, again | 16 × 1 | 0 of 16: watchdog (case 43 in 16, case 24 in 12; case 25 passed in all) | 60.49 s | 82.2 |
| Alone, after the above | 1 × 3 | 3 of 3 | 1.15 s | 75.3 |

In total there were 135 copies and 405 swap rounds: **324 passed and 81 were ended by the watchdog. No round gave an answer that is not allowed.** I searched every log for the four other ways a round can fail: "an answer that is not allowed", "the swapper ended", "ended without a result" and "joined twice". There were none. All 81 failures panicked at `tests/acceptance/src/wait.rs:25` with "the watchdog of 60 seconds has passed while waiting for case N: the reader of the swap to end".

- The slowest round that passed took 18.0 s at normal priority (16 at once, load 87.6) and 40.5 s at background priority (8 at once, load 50). The slowest round alone took 1.19 s.
- I started a run at background priority with `taskpolicy -b`, which works without root. I did not change the processor count in any other way.

**Whether the watchdog failures repeat alone: they do not.** All 10 rounds alone at background priority passed, in 5.4 to 7.3 s, while the load was still 37 to 82 from the runs before. All 13 rounds alone at normal priority passed, in 1.14 to 1.19 s, the last three at a load of 75.

**The reader's numbers at the moment of each watchdog failure.** The test's guard prints them.

| Case | Calls returned (floor) | Moves (floor) | Rounds |
| --- | --- | --- | --- |
| 24 | 16 873 to 19 105 (20 000) | 2 849 to 3 252 (3 000) | 28 |
| 25 | 19 276 to 22 678 (20 000) | 2 655 to 3 000 (3 000) | 9 |
| 43 | 68 281 to 146 793 (20 000) | 743 to 1 601 (2 000) | 44 |

In every failure, both answers (a) and (b) had been seen. In one round of case 25, all three end conditions were met when the guard printed. That reader had reached its floors in the short time between the last poll of the watchdog and the print. These were rounds that had not yet finished, not stopped calls.

Full output of one copy of the first `taskpolicy -b` round with 16 at once (`target/it1-135/load/bg16.r1.c1.log`). The load was 78.6 at the time:

```
running 3 tests
test swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file has been running for over 60 seconds
test swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call has been running for over 60 seconds
test swapped::case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link has been running for over 60 seconds
platform_open: case 24: the round failed; the numbers of the reader: 19105 calls returned, 2930 moves, 10510 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 8595 times (b) Ok(0640, me, 20) whose file gives twenty bytes y
platform_open: case 24: end condition 1, at least 20000 calls: not met (19105)
platform_open: case 24: end condition 2, at least 3000 moves: not met (2930)
platform_open: case 24: end condition 3, each of the answers (a) and (b) seen at least once: met
platform_open: case 25: the round failed; the numbers of the reader: 19575 calls returned, 2926 moves, 8375 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 11200 times (b) NotRegular(NamedPipe) with the path t/p
platform_open: case 25: end condition 1, at least 20000 calls: not met (19575)
platform_open: case 25: end condition 2, at least 3000 moves: not met (2926)
platform_open: case 25: end condition 3, each of the answers (a) and (b) seen at least once: met
test swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file ... FAILED
test swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call ... FAILED
platform_open: case 43: the round failed; the numbers of the reader: 73191 calls returned, 847 moves, 2390 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 70777 times (b) NotRegular(Link) with the path t/p: the name was the link, 24 times (c) Io with the path t/p whose source has the number of a link in a circle
platform_open: case 43: end condition 1, at least 20000 calls: met (73191)
platform_open: case 43: end condition 2, at least 2000 moves: not met (847)
platform_open: case 43: end condition 3, each of the answers (a) and (b) seen at least once: met
test swapped::case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link ... FAILED

failures:

---- swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file stdout ----

thread 'swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file' (9003613) panicked at tests/acceptance/src/wait.rs:25:13:
the watchdog of 60 seconds has passed while waiting for case 24: the reader of the swap to end

---- swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call stdout ----

thread 'swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call' (9003614) panicked at tests/acceptance/src/wait.rs:25:13:
the watchdog of 60 seconds has passed while waiting for case 25: the reader of the swap to end

---- swapped::case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link stdout ----

thread 'swapped::case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link' (9003616) panicked at tests/acceptance/src/wait.rs:25:13:
the watchdog of 60 seconds has passed while waiting for case 43: the reader of the swap to end
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file
    swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call
    swapped::case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link

test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 24 filtered out; finished in 60.30s
```

The other 40 failed copies print the same text with other numbers, all in the ranges of the table above. In every one, the process ended by itself at about 60.2 to 60.8 s.

I do not record these failures as flaky. They happen every time under that one load and never alone, and the cause is the load, not the code. That load is far beyond what a check run puts on the target, so they are not a finding against the function either (P3 finding 1).

## 4. Case 42

**Not run.** Case 42 is the job `check (ubuntu-latest)` on the pull request of the task. No pull request exists while the task is in work ("Push once per task"), and nothing runs on Linux here. It runs when the task is published. It is the first run of `platform_open` and of the unit test 29 on Linux, and every row of section 14 of the specification is unverified until then. As code review 1 says, the frozen expectation most at risk there is in case 15: `open(t/l/, R)` behind a link to a regular file is expected to be `Io` with the kind `NotADirectory`, against a possible `FilesystemLoop` (`ELOOP`). If that fails, the expectation is wrong for Linux, which needs a change through specification review. It is not a fault of the function, which passes the error of the system on unchanged (E2). What I did run for Linux is the lint, which compiles the Linux side and runs nothing: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` exited with 0 (case 38). `aarch64-unknown-linux-gnu` is not installed and was not checked.

## 5. The skeleton and the future callers

- `cargo build --workspace --locked`: exit 0. The output contains `unused` 0 times (case 41).
- `cargo test -p pero-acceptance --locked --test skeleton --test config_secrets --test config_sources --test platform_open`: exit 0. `skeleton` 43 passed, `config_secrets` 64 passed, `config_sources` 60 passed, `platform_open` 27 passed. Log: `target/it1-135/targets.log`.
- `git diff main...HEAD --stat -- crates/pero-config` is empty, so the crate that will call the function is unchanged.
- Case 40: `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md crates/pero-platform/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/tests/platform tests/acceptance/tests/platform_group_members` prints nothing. `platform` and `platform_group_members` pass (points 1 and 2).

## 6. The freeze

- `git diff --exit-code 6bd35df HEAD -- tests/acceptance/tests/platform_open`: no difference, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows exactly the ten added files listed in `notes.md`: `interface.rs`, `kinds.rs`, `links.rs`, `main.rs`, `refused.rs`, `regular.rs`, `source.rs`, `support.rs`, `support/swap.rs` and `swapped.rs` under `tests/acceptance/tests/platform_open/`. No other file under `tests/acceptance/` is changed.
- The whole diff `git diff --name-status main...HEAD`: the three files of `crates/pero-platform/src` (`lib.rs`, `open.rs`, `sys/mod.rs`), `docs/open-questions.md` (one added section, `## 135-config-secrets-open`), the task folder and the ten test files. These are the files of W1 and nothing else.

## 7. After everything

- `pgrep -fl platform_open` finds no process, and `pgrep` finds none of my two scripts. I sent no signal.
- `$TMPDIR` (`/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/`) held 340 entries before my first run and 340 after the last. `comm` of the two sorted lists shows no new name and no missing name. The six folders the code reviewer left behind are still there: `.tmp7dqJ3B`, `.tmprvBqUS`, `.tmp1Edcgr`, `.tmpkjX0K0`, `.tmp3wGfMY`, `.tmprD7dD8`. The 81 rounds ended by the watchdog also removed their temporary folders.
- The worktree has no change except this file. I ran no `rm` and wrote no deletion.

## By hand

There is no main case to try through the built `pero` binary. Nothing calls `open_regular` yet, because the callers come in 136, so no command reaches it. The failure cases of the specification are all calls of the function, and the frozen target makes them.

## Not run

- Anything on Linux. The first Linux run is case 42, on the pull request.
- Anything as the user id 0 or as root. So no line of `as_user_0` was ever printed, and what the cases 6, 11, 12 (b), 22 and 23 expect of the user 0 is still unrun.
- A machine with a different number of processors. Background priority was the only means used, as asked.
- The lint for `aarch64-unknown-linux-gnu`, which is not installed.

## Left under `target/`

`target/it1-135/` in the worktree, which git ignores. It holds the two scripts (`run-flaky.sh` and `run-load.sh`, which remove nothing and signal nothing), `check.log`, `build.log`, `targets.log`, `clippy-linux.log`, the two lists of `$TMPDIR`, about 80 logs under `flaky/` and about 140 under `load/`. `cargo clean` removes it with the build output. Nothing is left anywhere else.
