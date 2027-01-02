Verdict: approved

# Code review 2 of 212-scheduler-recovery

Reviewed: head `abc93a4`, two commits on top of `code-review-1.md` at `268a1f3` (`c1c0dba` the code, `abc93a4` the notes), and the whole branch against its merge base with main, `80a1c1c`. No P0, P1 or P2 finding is open. Three P3 findings go to the backlog.

While this review ran, main moved to `f614578` (task 174). It is not an ancestor of the head. See “For the main session” below; it does not change this verdict.

## The findings of code review 1

- **P2-1, closed.** The closing condition was: tests of the crate fail under each of four faults. Seeded one at a time in a scratch copy, each fails a unit test of `crates/pero-scheduler/src/tests/recovery.rs`:

  | Fault | Fails |
  | --- | --- |
  | The line of a marker not written by `recover` | `a_recovery_logs_each_marker_once_and_then_the_line_at_the_end` |
  | That line written twice | the same test |
  | The line at the end not written | that test and `a_recovery_without_a_marker_logs_the_line_at_the_end_with_zeros` |
  | A line written on the path that answers `Err` | `a_recovery_whose_list_cannot_be_read_logs_nothing` |

  The three tests call `Scheduler::recover` with the merged engine and compare every record of the call as one list, so U3 (“a recovery without a marker logs it with zeros”) and U4 (“`recover` logs nothing for it”) are now held as the test cases word them.
- **P3-1, closed.** The two U3 tests on `log_end` compare the whole line (`crates/pero-scheduler/src/recover/tests.rs` lines 193 to 197 and 210 to 214). The fault that counts every marker as driven now fails two tests.
- **P3-3, closed.** The comment of `recover` (`crates/pero-scheduler/src/recover.rs` lines 71 to 76) says both things truthfully: nothing in the crate enforces the order of the loop, with the consequence that KL9 names, and a dropped future leaves the gate and the schedule held until a second call, as KL7 and R12 say.
- **P3-2, open, backlog.** Unchanged: the line of `Finished` says “found finished as cancelled” for a run that the adoption gave up (`recover.rs` lines 135 to 138; R41, R44). R44 fixes the members of the line and not its words.
- **P3-4, open, backlog, about the frozen cases.** Unchanged: no case reads `Limits::reserve` at the return beside a run that was found queued alone (R20).

## New finding

### P3-5. No test through `recover` has a run that was found finished, a marker left over, or a run that is held

- Where: `crates/pero-scheduler/src/tests/recovery.rs` lines 165 to 220; `crates/pero-scheduler/src/recover.rs` line 97.
- Reference: spec R44, R45, R12; test cases U1, U5 and RD3.
- What is wrong: the one test with markers has an address without a marker (`NotActive`) and a run without its context (`Failed`). Two seeded faults pass all 50 unit tests: the line left out for `Finished` only, and the line left out for `Leftover` only.
- Why it is P3 and not P2, by the specification and the test cases: U1 and U5 ask for the lines of those outcomes, their level and their members, and the tests on `log_outcome` hold exactly that for every outcome. What only the call can show is that `recover` writes the line of a marker, and that is one call for every outcome (line 97), which the new test holds. A fault that leaves the line out for one outcome alone needs a branch on the outcome at that call, which no plain implementation has. The approved test cases leave `Driven` to reading (RD3): a line of the recovery for a driven run also passes every test, and by reading `recover` writes none. That half is no finding.
- Closing condition: a unit test that calls `recover` over a list that holds a run found finished and a marker left by a creation that did not complete, and compares the whole list of records. It closes the finding when it fails under each of the two faults named above.

## Rulings on the six points

1. **P2-1: closed as worded.** The gross fault, a `recover` that does nothing, fails all three new tests. The four faults each fail a unit test, as the table shows. The developer's own gap is P3-5 for `Finished`, `Leftover` and `Held`, and no finding for `Driven`.
2. **The manifest and the lock line: exactly what section 11 allows.** The manifest gains `pero-wrapper = { workspace = true }` under `[dev-dependencies]` and nothing else. The workspace entry is a path with no feature, `pero-wrapper` defines no feature, and it does not depend on `pero-scheduler`. `pero-engine`, a normal dependency of `pero-scheduler`, already depends on it, so nothing new is compiled into the product and the only new edge is for the test targets of this crate. Every build ran with `--locked` and passed: in the worktree, in a fresh build folder of the scratch copy, and in a fresh build folder on Linux. The tree was clean after all of them. The lock line stands at its sorted place, between `pero-workflow` and `tempfile`, in the form of the same entry that cargo wrote in the list of `pero-engine`. What is not shown: a cargo run that is allowed to write the lock file, which the rules of this loop exclude; see “Not verified”.
3. **The product code: unchanged but for comments.** `git diff 268a1f3 HEAD` changes seven lines of `recover.rs`, all of them comment lines, and no other product file. The comment is true (P3-3 above).
4. **The changed tests: none became weaker.** The two U3 tests are stricter. The two new switches of the store are off by default. `active_runs` of that store now sorts its answer by `RunRef::list_order` after it has added the extra addresses; the file store answers in that order already (`crates/pero-state/src/file.rs` line 336), so the sort changes nothing for a test without extras. No test was removed or renamed: 47 unit tests became 50.
5. **The line of the gate: what 211 writes, and no rule forbids expecting it.** `the limits are open; run places taken: 0` is the `info` line of `crates/pero-scheduler/src/limits.rs` line 607, written when the gate opens inside `Limits::release`. The specification of 211 does not fix its words; the unit test of 211 for the opening already reads it. The new tests name it through one constant. Two consequences to know, neither a finding: a change of that wording is a change of this constant too, in the same crate; and because the line stands at its place in the expected lists, the tests also fix that the lines of the markers come before `Limits::release` and the line at the end after both releases. R44 to R46 leave that order open, so a reordering that the specification allows would fail them (seeded: both fail the tests).
6. **The runs: all green on both systems.** See below. The rule from 174 does not apply to the new file and is not broken: its tests run on the local test flavor, on their own thread, start no process, move no clock and give no signal. They work in temporary folders; the paths in their stand-in errors are made-up strings.

## Seeded faults

In one scratch copy under `target/cr2-212/`, with its own build folder, `--locked --offline`, by run-time switches in a rewritten copy of `recover.rs`; never in the worktree. Without a switch the copy passes the 50 unit tests. Each fault ran against the 50 unit tests of the crate. 24 faults: 21 caught, 3 survive.

- **Gross.** A `recover` that does nothing: the three new tests fail.
- **The four of P2-1.** All caught; the table above.
- **The path that answers `Err`.** A line at `warn`, a line at `debug`, the line at the end written there, the schedule released, the gate released: each fails `a_recovery_whose_list_cannot_be_read_logs_nothing`.
- **The line of a marker.** Left out for `NotActive` only, for `Failed` only, for the first marker, for the last marker; written twice for the last marker: each fails the test with markers. Left out for `Finished` only, and for `Leftover` only: survive (P3-5).
- **The line at the end.** Left out without a marker, left out with markers, written twice: caught.
- **The order.** The lines of the markers written after the releases, and the line at the end written before them: caught, by the place of the gate's line (ruling 5).
- **A line of the recovery for `Driven`.** Survives; held by RD3, no finding.
- **Every marker counted as driven.** Caught by two tests (P3-1 closed).

The behaviour faults of code review 1 were not seeded again: the product code did not change.

## What I ran

macOS, in the worktree, each its own command, all with `--locked`:

- `ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-scheduler --lib`: 50 passed.
- `scheduler_recovery`: 46 passed, and 46 passed on one test thread.
- `scheduler_limits`: 96 passed. `scheduler_schedule`: 78 passed.
- `cargo test -p pero-engine --lib`, before the whole check: 193 passed.
- `scripts/check.sh`, whole: exit 0, “all checks passed”, 114 `test result: ok` lines and no other result line, 5806 passed, 0 failed, 0 ignored. Afterwards no wrapper process, and the tree was clean.

Linux, two containers one after the other from `ubuntu:26.04` (aarch64, 12 processors, rustc 1.101.0, an ordinary user, the worktree read-only, a fresh build folder):

- `cargo clippy -p pero-scheduler --all-targets --locked --offline -- -D warnings`: clean.
- `cargo test -p pero-scheduler --lib`: 50 passed.
- `scheduler_recovery`: 46 passed. No wrapper process left.

Read-only: a trial merge of main `f614578` into the head with `git merge-tree`, which prints the result and changes neither the index nor the working tree.

Disk, free on the data volume: 38 GB at the start, 37 GB before the whole check, 50 GB before the first container, 45 GB at the end. No Pero folder in the home folder at the start or at the end.

## For the main session

- **Main moved.** Main is `f614578` (174) since this review began; the merge base of the branch is still `80a1c1c`, and the branch is one commit behind. The facts “main is an ancestor” and “the branch changes only eight files under `tests/acceptance`” hold against `80a1c1c`. Against `f614578` a plain diff also shows the two files that 174 changed, until the branch is updated.
- **A trial merge is clean.** 174 touches two acceptance files of other targets, its own task folder and `docs/open-questions.md`. Only the last is changed on both sides, and it merges by the `union` rule of the repository: both sections are kept, the one of 174 directly under the last line of the section of 212, without an empty line between them. Nothing ran on the merged tree.

## Not verified

- Anything on the branch merged with main `f614578`.
- Linux on x86-64, which is what the check on GitHub runs, and the whole check on Linux.
- That cargo would write the lock line byte for byte as it stands. Shown: the same dependencies under `--locked` on both systems, and the form and place of the line by reading. Not shown: a run that may write the file.
- Through `recover`: the lines of a run that is driven, found finished, left over or held (P3-5 and RD3).
- `scheduler_limits` and `scheduler_schedule` on Linux at this head; they ran there in code review 1, and the product code has not changed since.
- The engine targets that start a real wrapper ran only inside the whole check on macOS.
- A real daemon that is stopped and started again: the tests of 300.

## For other tasks

For 300:

- A call of `recover` writes, between the lines of the markers and its own line at the end, the line of the gate, `the limits are open; run places taken: N`, when no run that was found running is awaited. An acceptance test of 300 that reads the log of a start will meet it.
- The notes of code review 1 for 300 stand: the two errors with the same words, the order that the crate does not enforce, and the first test through a real logger.

For 304: nothing new.

## Leftovers

Under `target/cr2-212/` of the worktree, ignored by git, none removed because no session runs `rm`:

- `tree/`: the scratch copy of the tracked files, with the fault switches in its `crates/pero-scheduler/src/recover.rs`.
- `out/`: 36 output files; `summary-1.txt` to `summary-3.txt`; `summary.py`; `linux/` with three scripts.
- The scratch build folder was emptied with `cargo clean` (4510 files, 1.0 GiB) and no longer exists.
- In the Docker volume `pero-linux-target-137` the folder `u212c` is empty after `cargo clean` there (6176 files, 2.3 GiB).
- The leftovers of code review 1 under `target/cr1-212/` are as they were.

## Refused commands

None.

## Slips of this session

- The log of the second container and the output of the trial merge were searched with `grep`, and the lines of the latter counted with it, where the rule asks for the Read tool. The results of the container are also in the summary, which was read.
- For a while I took the merge with main for a certain conflict in `docs/open-questions.md`, from reading the two diffs. The trial merge showed the `union` rule; nothing was written before that.
