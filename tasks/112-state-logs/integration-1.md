Verdict: approved

# Integration test 1 of 112-state-logs

Tested: the committed tree of the branch `task/112-state-logs` at `e7fd7cb`. It holds main `9e0a27d`, which is also `origin/main` and the merge base. Everything ran in the worktree on macOS (Darwin 27.3.0), with the machine under load from other sessions (load average 8 to 14 on 12 cores). Every command had a time limit. Every built test binary and the probe ran under `perl -e 'alarm shift; exec @ARGV' 600`. The outputs are under the git-ignored `target/it1-112/`.

No finding. No test failed, none was flaky, and no run hit its time limit. I found no failure in merged code.

## Runs

| # | Command | Exit | Tests |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` (`check.log`) | 0, "all checks passed", 40.9 s wall | 57 test binaries: 2 334 passed, 0 failed, 0 ignored. This matches the developer's and the reviewer's 2 334 |
| 2 | `cargo test -p pero-acceptance --test state_logs --locked` (`state_logs-cargo.txt`) | 0 | 67 passed, 0 failed, in 2.16 s |
| 2a | The built binary `target/debug/build/pero-acceptance/0798e1d4a6d6568c/out/state_logs-0798e1d4a6d6568c`, five runs under the alarm (`state_logs-run1.txt` to `run5.txt`) | 0, 0, 0, 0, 0 | Each run: 67 passed, 0 failed. Wall times 2.20, 2.21, 2.30, 2.43 and 2.43 s; the harness reported 2.18 to 2.40 s |
| 3 | `cargo test -p pero-state --locked` (`pero-state-cargo.txt`), and its binary `pero_state-70b4cf81afa4e9f3` under the alarm | 0, 0 | 89 passed, 0 failed (plus 0 doc tests) |
| 3a | Frozen targets, each built binary under the alarm (`run-*.txt`) | 0 for every target | `state_runs` 76, `state_workflows` 95, `state_history` 62, `wrapper_logs` 25, `wrapper_logs_pure` 49, `skeleton` 43. All passed, none failed. The end-to-end skeleton builds and passes |
| 4 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.txt`) | 0 | No warning and no error |
| 4a | `cargo build --workspace --locked` (`build-debug.txt`) | 0 | |
| 4b | `cargo build --workspace --locked --release` (`build-release.txt`) | 0 | Built in 25.8 s, no warning |
| 7 | `git diff --exit-code 1c331a6f56914f3028fd2daf10da4fd04742386f HEAD -- tests/acceptance/tests/state_logs` | 0 | Empty |
| 7a | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | 0 | `A` for the 11 files of `tests/acceptance/tests/state_logs/` (`attempt.rs`, `damaged.rs`, `file.rs`, `forward.rs`, `general.rs`, `interface.rs`, `main.rs`, `scan.rs`, `search.rs`, `support.rs`, `tail.rs`), which are the files that `notes.md` lists, and nothing else. `git diff main...HEAD --stat` shows no other change under `tests/acceptance/` |

Every one of the cases 1 to 66 has a test whose name carries its number: the run output names 66 distinct `case_NN` numbers, and case 26 is two tests.

The temporary files of the cases 58 to 61, which write 72 MB each:

- Before the runs the system temp directory had 163 GiB free.
- Its listing (`$TMPDIR`, 322 entries) was saved before the first run and compared after each of the five binary runs and at the end. The count stayed at 322, and `diff` against the saved listing was empty every time. So the runs left nothing in the temp directory, and nothing was deleted by hand.

## The kind C cases

| Case | How it ran | Result |
| --- | --- | --- |
| 98 | `scripts/check.sh`, run 1 | Exit 0 |
| 99 | `cargo test -p pero-acceptance --test state_logs`, run 2, and five more runs of the binary | 67 of 67 passed each time. There is at least one test for each of the cases 1 to 66 |
| 100 | `cargo test -p pero-state`, run 3 | 89 of 89 passed |
| 101 | `git diff --stat main...HEAD -- Cargo.lock Cargo.toml crates/pero-state/Cargo.toml tests/acceptance/Cargo.toml crates/pero-contracts crates/pero-platform crates/pero-wrapper` | No output |
| 102 | `cargo test -p pero-state --locked case_53`, without `--nocapture` (`case53.txt`) | 1 passed. The output holds `case 53 DID NOT RUN and gives no verdict: the file system of this system (Macos) refuses a name that is not UTF-8: Illegal byte sequence (os error 92)`. The same line is in `check.log` |
| 103 | The three targets `state_runs`, `state_workflows` and `state_history` (run 3a), and `git diff --stat main...HEAD -- tests/acceptance/tests/state_runs tests/acceptance/tests/state_workflows tests/acceptance/tests/state_history` | 76, 95 and 62 passed. The diff gives no output |

## The probe: the real wrapper and the store together

### What the probe is

A scratch crate at `target/it1-112/probe/`, built with `cargo build --offline --release` into its own target folder, `target/it1-112/probe-target/`. It depends by path on `pero-state`, `pero-wrapper`, `pero-contracts` and the acceptance harness `pero-acceptance`. It is not a member of the workspace, and nothing of it is committed.

How it runs a step:

- It uses the harness's own `Sandbox`, `launcher`, `wait_for` and `wait_wrapper`. So a real `pero wrapper` process, built from this tree, runs one plain `sh -c` command that writes output and ends by itself.
- The run is made through `RunStore`, and the step state holds one attempt that is running. The wrapper writes the log to `AttemptFiles::log_file` and the result to `AttemptFiles::result_file`.
- Once the result file exists, the probe writes the step state with the attempt ended, as N9 says the daemon will.
- Every `read_log` call of these runs is awaited on a `LocalRuntime` built as the `pero` binary builds it. So the reads go through `blocking::off_thread`.

What it does not do:

- It sends no signal, stops no step and calls neither `send_signal` nor `request_stop`, which keeps the rules X1 to X11 of 120.
- Every command ends by itself. The gated one gives up after at most 200 rounds of 0.1 s.
- `TMPDIR` pointed to `target/it1-112/tmp`, so every sandbox lived in a temporary folder there that removed itself. That folder is empty now, and the listing of `/tmp` was unchanged.

The steps mode ran three times (`probe-steps-1.txt` to `-3.txt`). Each run took 2.1 s wall and exited with 0, and every check passed in all three runs. The numbers below are from run 1; runs 2 and 3 differ only in the counts of polls.

### Scenario 1: a finished step that writes everything at once

The command writes, in this order:

- a few short lines;
- `token=$TOKEN here` to standard output and `err token $TOKEN` to standard error, where `TOKEN` is the made-up value `tok-112-not-real`, which is also given as a value to mask;
- `a\377b` to standard output and `\377\376 page` to standard error;
- one line of 49 386 bytes: 16 380 `x`, then `ACROSS`, then 33 000 `y`;
- 1 000 lines `line-$i` to standard output, interleaved with 1 000 lines `e-$i` to standard error;
- `cr line` followed by a carriage return, then `end`.

The wrapper exited with 0.

The log file has 122 566 bytes. Decoded by hand with `LogEntry::decode` it gives 2 011 entries: 1 009 from standard output and 1 002 from standard error. No line failed to decode, no bytes follow the last line feed, and the file does not hold the masked value.

| Call | Result |
| --- | --- |
| Before the start: no file, the attempt running, `req()` | 0 entries, `next` 0, `more` false, `ended` false, clean (FI3, FI4) |
| Tail with the default limits | 200 entries, from 115 263 to 122 522, `next` 122 555, `more` false, `ended` true, `cut` false, damaged (0). The last texts are `end`, `cr line\r` and `line-999`: the carriage return stays (PO2) |
| Tail with limit 1 000 and 1 MiB | 1 000 entries, from 86 057 on. They are identical, position and entry, to the last 1 000 entries decoded by hand from the file |
| Search `line-500` | 1 entry at 85 809, text `line-500` |
| Search `e-99` | 22 entries, 11 from each stream (`line-99`, `line-990` to `999`, `e-99`, `e-990` to `999`). Standard output and standard error mixed |
| Search for the masked value `tok-112-not-real`, from the end and forwards from 0 | 0 entries both times, clean (SR8) |
| Search `***` | 2 entries, at 35 and 114: `token=*** here` (out) and `err token ***` (err) |
| Search U+FFFD | 2 entries, at 79 and 157: `a\u{FFFD}b` (out) and `\u{FFFD}\u{FFFD} page` (err). The wrapper writes bytes that are not UTF-8 as U+FFFD, so a log of a real step has no line that is not UTF-8. The store returns these lines as entries, and none is counted as damaged |
| Search ` page` | 1 entry, at 157 |
| Search `cr line` | 1 entry, text `cr line\r` |
| The long line: searches for `xxxxx` and `yyyyy` forwards | The wrapper cut the line into four entries of 16 384, 16 384, 16 384 and 234 bytes of text. The first has `continued` false and the other three have it true. The search for `x` gives the first, and the search for `y` gives the other three |
| Search `ACROSS`, which lies across the first cut | 0 entries (SR4: no entries are joined). `xACRO`, the part before the cut, gives the first part |
| Follow from 0 to the end with `next`, limit 100 | 21 calls. The 2 011 entries joined are identical to the file |
| Follow from 0 to the end with `next`, limit 1 000 | 3 calls, identical as well |
| `after` equal to the end, 122 555 | 0 entries, `next` 122 555, `more` false |
| `after` 122 556 | `NotAPosition { after: 122556 }` |

### Scenario 2: following while the step writes, with gates

The command writes 10 rounds. Each round is 300 lines `o r i` to standard output, interleaved with 300 lines `e r i` to standard error. After each round the command waits for the file `go-<r>.txt`.

The probe follows the log from position 0 in a loop that never sleeps. It calls `read_log` with `attempt` 1, `after` set to the last `next` and limit 1 000, and yields to the runtime between calls. It writes `go-<r>.txt` only when every line of round r has arrived through `read_log`, so each round is read while the wrapper is still writing the log.

Results:

- The follow took 1.13 s and 17 243 calls; 17 242 of them were made while the attempt was running.
- 229 calls returned new entries and 17 014 returned none. The largest answer had 105 entries. All 10 gates were written.
- No call was `cut`, none had damaged lines, and `next` never went back.
- The wrapper exited with 0. The final file has 219 811 bytes and 6 000 entries, with no bytes after the last line feed.
- The joined entries of the follow are identical to the file, position and entry.
- Each stream has its 3 000 lines exactly once and in order, and the positions strictly increase.

### Scenario 3: following while the step writes, without gates

The command writes 20 000 lines `out-$i` to standard output and 20 000 lines `err-$i` to standard error as fast as `sh` writes them. After every 5 000th pair it writes a line of 40 000 zeros.

Results:

- The follow took 0.18 s and 2 283 calls; 2 282 of them were made while the attempt was running.
- 1 830 calls returned new entries and 453 returned none. The largest answer had 82 entries.
- The wrapper exited with 0. The final file has 1 698 151 bytes and 40 012 entries: 40 000 short lines and 4 long lines of 3 parts each.
- The joined entries are identical to the file. Each stream has its 20 000 numbered lines exactly once and in order, the positions strictly increase, and no call was cut or had damaged lines.
- Reads that landed while a line was only partly written gave no fragment and repeated no entry (TL6, FW7, VR2).

## Cost (reported, not asserted)

These numbers come from the probe's `cost` mode (`probe-cost-1.txt`). Each call ran in place, outside a runtime, in a release build with overflow checks on. Each was made three times; the table gives the best wall time. The files had just been written, so they were in the page cache. The test files have lines of 1 000 bytes, as `BIG`:

- 1 MB: 1 000 011 bytes;
- 64 MiB: 67 108 011 bytes, below the bound, so never cut;
- 72 MB: 72 000 011 bytes.

The peak heap is measured by a counting global allocator of the scratch crate. It is the peak above what was in use before the call, and it adds no dependency to the tree.

| Call | 1 MB | 64 MiB | 72 MB |
| --- | --- | --- | --- |
| Tail with the default limits | 0.0002 s, 273 610 B | 0.0002 s, 273 610 B | 0.0002 s, 273 610 B |
| Tail with limit 1 000 and 1 MiB | 0.0007 s, 1 086 503 B | 0.0007 s, 1 086 474 B | 0.0007 s, 1 086 474 B |
| Search from the end for a text that is nowhere | 0.0007 s, 68 321 B | 0.048 s, 68 345 B | 0.048 s, 68 345 B, `cut` true |
| Search from the end for the last line | 0.0006 s, 69 490 B | 0.042 s, 69 514 B | 0.042 s, 69 514 B, `cut` true (TL5, A13) |
| Forward from 0 with the default limits | 0.0002 s, 273 610 B | 0.0002 s, 273 610 B | 0.0002 s, 273 610 B |
| Forward from 0 with limit 1 000 and 1 MiB | 0.0007 s, 1 085 504 B | 0.0007 s, 1 086 474 B | 0.0007 s, 1 086 474 B |
| Search forwards from 0 for a text that is nowhere | 0.0007 s, 68 322 B | 0.048 s, 68 346 B, `next` 67 108 000, `more` false | 0.049 s, 68 346 B, `next` 67 108 000, `more` true, `cut` true |

The largest peak is 1 086 503 bytes, under the 2 MiB of BD2. With rows of 1 000 bytes this agrees with the reviewer's 1 086 734; the reviewer's 1 149 169 bytes were measured on entries of 16 414 bytes, which this probe did not repeat. The tail does not depend on the size of the file. A full scan of 64 MiB takes about 0.05 s in this release build.

Blocking threads (`probe-burst-1.txt`). The 72 MB file, a `LocalRuntime` built as the binary builds it, and the threads of the process counted with `ps -M -p <pid>`:

- **100 calls awaited together**, each a search from the end that scans all 64 MiB. They took 1.35 s, and all 100 were `cut`. The process had 101 threads while the calls ran and still 101 right after all of them had ended: the runtime thread and 100 blocking threads, which stay until the keep-alive of the runtime ends. After the runtime was dropped, which took 0.00 s, 1 thread was left.
- **100 calls polled once and then dropped.** Right after the drop the process had 101 threads. A tail made right after took 0.002 s and gave 200 entries; the process then had 102 threads. Dropping the runtime took 0.33 s, because it waited for the 100 dropped scans to end on their own (TH3), and then 1 thread was left.

So a burst of 100 log requests leaves 100 blocking threads until the keep-alive ends. This is the bound that N15 names, and it agrees with the reviewer's note for 300-assembly (`max_blocking_threads`).

## Findings

None: no P0, P1, P2 or P3.

## Flaky

None. Each of the six runs of `state_logs` passed 67 of 67, and each of the three runs of the probe passed every check.

## Failure in merged code

None. The wrapper of 120 and 121 wrote every log that the store read, and the store read each one exactly as a decode by hand of the same bytes does.

## What did not run

- **Linux.** Nothing ran on Linux. The linter passed for the target `x86_64-unknown-linux-gnu`. Its first run of the tests is the check of the pull request (`check (ubuntu-latest)`); whoever reads that check should look for case 53 of 114 in it (code review 1, point 9).
- **The scan of entries of 16 414 bytes for the peak heap.** I did not repeat it; the reviewer measured it.
- **A line that is not UTF-8 written by a real step.** It cannot reach the store, because the wrapper writes such bytes as U+FFFD. The store's own handling of lines that are not UTF-8 is covered by frozen case 55 and unit case 81.

## Leftovers

- No process is left. After every run of a target or of the probe, `pgrep -fl 'state_logs|/out/pero_state-|it1-112|it1probe|pero wrapper|pero daemon'` filtered for this worktree's path showed nothing. I signalled no process.
- Nothing was deleted, and nothing needs `rm`. The system temp directory and `/tmp` hold the same entries as before the runs.
- Under the git-ignored `target/` of the worktree, which `cargo clean` removes:
  - `target/it1-112/` (178 MB, almost all of it the probe's build output in `probe-target/`): the probe crate `probe/`, the outputs of every run, the listings of the temp directories, and the empty `tmp/`;
  - `target/release/`, from run 4b;
  - the debug builds in `target/debug/`.
