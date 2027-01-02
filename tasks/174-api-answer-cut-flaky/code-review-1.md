Verdict: approved

# 174-api-answer-cut-flaky: code review 1

Code review, iteration 1, of the head `c77f7b2` of the task branch against main `80a1c1c` (`git diff main...HEAD`; `origin/main` is the same commit and an ancestor of the head). The task has no product code and no step 3: the branch changes two frozen acceptance test files by the ruling of design review 1, the task folder and the task's own section of `docs/open-questions.md`. Read: `spec.md` whole, `test-cases.md`, `frozen-change.diff`, `design-review-1.md` whole, `notes.md`, the two changed files and what they call (the two `support.rs` files, `tests/acceptance/src/http.rs`, `ui.rs`, `wait.rs`, `served.rs`), the two servers (`crates/pero-api/src/server/connection.rs` and `serving.rs`, `crates/pero-dashboard/src/connection.rs` and `serving.rs`), `crates/pero-contracts/src/clock.rs` and `scripts/check.sh`.

No P0, P1 or P2 finding is open. Two P3 findings follow; neither asks for a line under `tests/acceptance/` to change, so nothing goes to the design reviewer as a `test-change-N.md`.

In short, for the main session:

- The two files differ from main by exactly the ruled lines, and nothing else under `tests/acceptance/`, `crates/` or `scripts/` changed.
- `scripts/check.sh` is green on the head: 113 result lines, all `ok`, 5 748 tests passed.
- Every seeded fault of the specification failed the changed cases in the way the specification states (F1, F2, F4, F5), and the loop of F3 gave 80 whole answers of 500 in the order of main and none of 500 in the order of the branch.
- Nothing was flaky in any run of this review.
- Linux was not run by this review: section 9.2 gives the code review rows 1 and 2, both on macOS. The rows 3 to 5 are the integration tester's, row 6 is the publish session's.

## Findings

1. **P3. Taken alone, a changed case no longer tells a close made by the clock from a close that the arrival of `g` causes; the specification's H2 leaves out the condition under which it holds.** `tests/acceptance/tests/api_server/time_limits.rs:105` and `tests/acceptance/tests/dashboard_ui/time_limits.rs:123`; specification, section 7 (H1, H2) and section 5 (D3); N6 of 150 and N4 of 160. Against a scratch server that never closes a connection because of its answer time and that closes its oldest connection when one beyond the limit arrives, both changed cases pass, while the order of main read the whole answer in 3 rounds of 3. The suite loses nothing: with the same server the whole targets fail in case 53 of `api_server` and in case 42 of `dashboard_ui`, the cases of the limit in the same two files. So H2 is true for a server that meets N6 (N4), which H1 names and H2 does not. In the product the arrival of `g` can cause nothing: the listener is not polled while the limit is reached. No line of the tests needs to change; the missing words are in the specification, and they need no design pass.
2. **P3. Case 41 passes against a server whose clock wakes nobody; nothing is lost by the change, and case 51 has become stricter.** `tests/acceptance/tests/dashboard_ui/time_limits.rs:123`; specification, section 7 (H1, H2) and 9.4; T4 of 160 as A1 reads it. With the sleep of the answer polled without the waker of its task, case 41 passed twice, after 5.30 and 5.23 seconds where it takes 0.05 without the fault: the task was polled again about five seconds after the move with nobody reading, and it then found its sleep complete. The order of main passed against that server as well (0 whole answers in 20 rounds, because the reader woke the task), and the changed case 51 fails against it at the watchdog of `g`, which the case of main did not. Recorded so that nobody reads case 41 as holding that the move of the clock alone wakes the server. What woke the task is reasoned and not traced: the only waker left is that of the connection, so the system made room on the loopback connection by itself.

Already on record and unchanged: test case 12 points to “9.2, row 5” where the check of the pull request is row 6 (finding 4 of design review 1).

## Rulings on the six points

1. **The change against the ruling: exact.** `git apply --check --reverse tasks/174-api-answer-cut-flaky/frozen-change.diff` ends with 0 on the head. `git diff --numstat main...HEAD -- tests/acceptance` prints two lines and no other: 17 and 3 for `tests/acceptance/tests/api_server/time_limits.rs`, 12 and 5 for `tests/acceptance/tests/dashboard_ui/time_limits.rs`. The two files of the head with the diff applied in reverse are the blobs `4326c78` and `6206820`, which are the files of main `80a1c1c` and also of `bffecbd`; applied forward again they are the blobs of the head, `6f3cdae` and `95b1e8c`. `frozen-change.diff` is the blob `c7c2a4f`, the one of `cbf9c61` that the ruling names. The diff of the two files was read against the block of the ruling: the same lines, word for word. `git diff --name-only main...HEAD` names the two files, five files of the task folder and `docs/open-questions.md`: nothing under `crates/` or `scripts/`, no `Cargo.toml`, not `Cargo.lock`, nothing under `tests/acceptance/src/`, no `support.rs`. The merges brought nothing of their own: `git diff --stat e30dee5 2be2b52` and `git diff --stat 80a1c1c 619a9b2` each show only the task's own six files.
2. **The changed cases as code: sound.** Each holds what the case of main held: the sleep of the answer until T(20) (the first wait, unchanged), fewer bytes than the body from `x`, one finished call of the script, and a server that still answers afterwards. In case 51 the count of finished calls is read before the move, because `g` is a second call; that is right, since the script counts a call before it returns and the server makes the sleep of the answer afterwards. New in both is the limit of one connection. The answered `g` is a valid sign: both servers poll their listener only while fewer connections are open than the limit, and each drops the connection before it frees the place, so when `g` is accepted nothing more can be written to `x`. By runs, a server that never cuts fails both cases at the watchdog of `g` (F1, F2), a server that never cuts and does not hold the limit fails both at the assertion on the bytes (my G1), a server that cuts one second late fails both at the first wait (F5), and a body that the system takes whole fails both at the first wait (F4). What a changed case does not tell by itself is in the two findings. No new way to hang or to flake was found: every read of the harness has the watchdog of 60 seconds, `g` waits in the queue of the listener as the frozen cases 35, 36 and 53 of `api_server` and 35, 42 and 43 of `dashboard_ui` already do, the clock is not moved after `g`, and the test opens no connection to the server of the case besides `x` and `g`.
3. **The runs of section 9 that belong to the code review: made, with the counts it names.** Row 1 and row 2, below. Nothing failed that was expected to pass.
4. **The flakiness is gone as far as these runs can show.** Under the condition that forces the old failure of case 41 on macOS, the order of main gave 80 whole answers in 500 rounds and the order of the branch none in 500, with `x` reading 327 212 to 3 314 744 bytes, inside the range that section 4 measured. By the construction, every order of the two threads ends with the connection closed before `g` is accepted. The old failure of case 51 does not show on macOS at all (0 of 2 800 rounds in the design and its review), so my runs say nothing about it beyond the construction: that is rows 4 and 5, on Linux, for the integration tester, and row 6 for the check of the pull request.
5. **The committed tree is what it should be.** `c77f7b2` has one parent, `619a9b2`, and `git diff --numstat 619a9b2 c77f7b2` names three files: the two test files with 17 and 3, and 12 and 5, and `notes.md` with 108 lines added. The merge commit `619a9b2` itself carries the two files of main, so the change that was uncommitted across the second merge reached the history only in `c77f7b2`. `docs/open-questions.md` has 15 lines added against main and none removed, the section of 174 whole at the end. No commit message has a co-author line, and no added line of the branch holds a machine path or an e-mail address.
6. **Nothing else with the same fault was found.** Main did not change the two targets, `tests/acceptance/src/` or the four server files between `bffecbd` and `80a1c1c`, so the sweep of section 8 still describes them. Sampled again: cases 46, 47 and 53 of `api_server/time_limits.rs`, cases 33 to 36 of `daemon_limits.rs`, cases 38 to 40, 42 and 43 of `dashboard_ui/time_limits.rs`; the verdicts of section 8 hold. In the cases 53 and 42 the test reads right after a move of the clock, and rightly: no connection holds a sleep at that moment, so the move decides nothing about what is read. The new targets `scheduler_limits` and `daemon_run_queries` were looked at by their headers and by a search for threads, processes and sockets, not line by line: both run the product on the thread of the test, so they cannot have the fault.

## The runs of section 9

macOS 27.3, arm64. Every cargo command with `--locked`; in the scratch copy also `--offline`. One command at a time, except the two runs of F4. The logs are in `target/cr1-174/logs/`.

**Row 1, in the worktree, on the head `c77f7b2`.**

| Log | Test case | Command | Result |
| --- | --- | --- | --- |
| `01-case67.log` | 3 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 46 filtered out |
| `02-api-alone.log` | 5 | `cargo test -p pero-acceptance --test api_server --locked` | 48 passed, 0 failed; case 51 among them |
| `03-ui-alone.log` | 6 | `cargo test -p pero-acceptance --test dashboard_ui --locked` | 49 passed, 0 failed; case 41 among them |
| `04-check.log` | 10 | `scripts/check.sh`, whole | Ended with 0; the last line is `==> all checks passed`. 113 result lines, all `ok`; 5 748 tests passed, 0 failed, 0 ignored. `api_server` 48 passed, `dashboard_ui` 49 passed. No line with `FAILED`, `panicked`, `warning:` or `error[`. How the log was counted is under “What nobody has verified” |

**Row 2, in the scratch copy, no fault in the product, one test of the target `dashboard_ui` each (test cases 17 and 18).**

| Log | Loop | Result |
| --- | --- | --- |
| `30-F3-oldorder-500x24.log` | The body of case 41 in the order of main, 500 rounds beside 24 spinning threads | 80 whole answers of 500, each of 16 777 585 bytes. The 420 cut answers had 327 212 to 16 426 684 bytes. 409 seconds |
| `31-F3-neworder-500x24.log` | The same loop with the body of case 41 as the branch has it | 0 whole answers of 500. `x` gave 327 212 to 3 314 744 bytes; `g` was 200 and the script had one finished call in every round. 286 seconds |

The design counted 144 of 500 in the order of main; mine is 80 of 500, on a machine that two other sessions loaded at the time. Whole answers came at the first attempt, so the loop was not repeated.

**Where the specification and the brief differ.** Nowhere in what the code review runs. Section 9.2 and section 10 give this step rows 1 and 2 and the test cases 3, 4 (second half), 5, 6, 9, 10, 13 to 18 and 23 to 26, which is also the reading of the acceptance test author. No run on Linux belongs to this step and no container was started. One deviation of mine from the test cases: the scratch copy was made with `git checkout-index` and not with `git archive`; it was compared with the head and is the same tree.

## The seeded faults

All in one scratch copy of the head under `target/cr1-174/`, with a build folder of its own, never in the worktree. Case 67 ran first there as well, 1 passed; the two changed cases passed there by their names before any fault was switched on. The faults in the product were switched by an environment variable; the cases 13 to 16 ran the changed case by its exact name.

| Test case | Fault | Log | Result |
| --- | --- | --- | --- |
| 13 | F1: in `crates/pero-api/src/server/connection.rs` a completed sleep of the answer does not end the task | `13-F1-nevercut-case51.log` | Case 51 failed after 60.02 seconds at `tests/acceptance/src/http.rs:42:25`: `the request POST /v1/daemon_status on the socket … failed: cannot read the header of the answer: Resource temporarily unavailable (os error 35)` |
| 14 | F2: the same in `crates/pero-dashboard/src/connection.rs` | `14-F2-nevercut-case41.log` | Case 41 failed after 60.05 seconds at `tests/acceptance/src/ui.rs:366:17`: `the connection of GET /<key>/ on 127.0.0.1:<port> was kept open after 0 bytes: … (os error 35)` |
| 15 | F5: the deadline of the sleep of the answer is one second later, in both servers | `21-F5-late-case51.log`, `22-F5-late-case41.log` | Both cases failed after 60.02 seconds at `tests/acceptance/src/wait.rs:26:13`: `the watchdog of 60 seconds has passed while waiting for the sleep of the answer, until T(20)` |
| 16 | F4: `BIG_BYTES` is 4 096 and `BIG16_BYTES` is 65 536 in the scratch support files; the servers unchanged | `32-F4-smallbody-case51.log`, `33-F4-smallbody-case41.log` | Both cases failed at the first wait, after 60.02 and 60.03 seconds, with the message of case 15. The constants were put back afterwards |
| 17, 18 | F3 and its control | Row 2 above | 80 of 500; 0 of 500 |

Every one is as the specification, 9.3, and the test cases state it.

**Faults of my own, beyond the list of the specification.**

| Name | Fault | Log | Result |
| --- | --- | --- | --- |
| G1 | The server never cuts and does not hold the limit of open connections | `15-…`, `16-…` | Case 51 failed at `tests/acceptance/tests/api_server/time_limits.rs:111:5` with `4194399 bytes`; case 41 at `tests/acceptance/tests/dashboard_ui/time_limits.rs:128:5` with `16777585 bytes` |
| G2 | The server never cuts by time, and a connection beyond the limit closes the oldest open one | `17-…` to `20-…`, `23-…` | Case 51 and case 41 passed. The whole target `api_server`: 47 passed, 1 failed, case 53 at `time_limits.rs:147:22` with `0 bytes that are not one HTTP/1.1 answer: ""`. The whole target `dashboard_ui`: 48 passed, 1 failed, case 42 at `time_limits.rs:165:22` with `0 bytes that are not one HTTP/1 answer: ""`. The order of main, 3 rounds: 3 whole answers. Finding 1 |
| G3 | The sleep of the answer is polled without the waker of its task | `24-…` to `27-…` | The order of main, 20 rounds without load: 0 whole, 1 808 040 to 15 993 388 bytes. Case 51 failed after 60.02 seconds at `tests/acceptance/src/http.rs:42:25`, at the read of `g`. Case 41 passed twice, after 5.30 and 5.23 seconds. Finding 2 |

## The reading cases

- **23.** The text of the two cases is that of sections 6.1 and 6.2, by the hashes of point 1 and by reading. The steps are those of O1 and O2, in that order. Between the move of the clock and the statement that takes `g` no statement names `x` (O3).
- **24.** No sleep and no time of the system; the only waits are `wait_for` and the reads of the harness, each with the watchdog of 60 seconds. The connections are the Unix socket of the sandbox in case 51 and the loopback port of the case's own `pero ui` in case 41, as on main (O4).
- **25.** No number of section 4 stands in an assertion. The only bound on the bytes of `x` is the size of the body, at `api_server/time_limits.rs:111` and `dashboard_ui/time_limits.rs:128` (H6).
- **26.** Each comment names the fact P, says that the case fails where it does not hold, and points to section 4; each says why nothing is read of `x` before `g`, and points to section 3. The sentence of case 41 about Linux being unverified is gone (D5).

## What else ran on the machine

Another session's whole `scripts/check.sh`, in the worktree of another task, during my fault runs and during both loops of row 2; during the loops also a Linux container of another task's code review. The five notices below and the longer loops are from that load.

Seen in `04-check.log` and not of this task: five notices of the test harness that a test `has been running for over 60 seconds`, case 26 of `platform_attempt` and the cases 24, 26, 27 and 28 of `platform_walk`; each then passed. The acceptance test author saw four such notices, partly on other cases.

## Flaky

Nothing. No test failed in any run that was expected to pass, and nothing was rerun because of a failure. Each of the two targets ran whole three times in this review (alone, inside the whole check, and once in the scratch copy under G2), one at a time and never with copies at once. That is far below the limit of 100 runs of `dashboard_ui` within a minute; the loops of row 2 made two loopback connections a round, about 1 000 each in five to seven minutes, on macOS.

## What nobody has verified

- **The committed tree on Linux.** The runs of the design and of its review on Linux were made on scratch copies with the diff applied, before main was merged twice. The rows 4 and 5 of section 9.2 are the first runs of this tree there, and row 6 the first on x86-64.
- **Copies at once on macOS** (row 3), and any comparison of case 51 with its old order after the merges: on macOS the old failure of case 51 does not show.
- **F4 and F5 on Linux.** Both ran on macOS only, here and before.
- **What woke the task of case 41 under G3.** Reasoned, not traced.
- **The count of `04-check.log`.** The log has more lines than one read takes, so a helper session read it whole, in 14 pages without a gap, and returned every result line. I checked its report against the file at the lines 1 to 82, 264 to 275, 2 046 to 2 054 and 6 596 to 6 611; all agree. The exit code 0 and the last line are my own reading.
- **The targets `scheduler_limits` and `daemon_run_queries`** line by line, and the rest of section 8 beyond the cases named in point 6.
- **P on the runners of GitHub**, and A1, which is the person's.

## For other tasks

**For 176:** case 03 of `api_server` (`socket_file`) was not met. The target ran three times in this review, one at a time; the case passed each time.

**For 300:** nothing changes in the row that design review 1 wrote. One thing to add from finding 2: on a loopback connection of macOS a writer that waits, with nobody reading, was polled again after about five seconds in two runs of two, so a test of the assembled binary must not take it from a quiet client that the server stays asleep until the clock moves.

**For 301:** from finding 1: an answered second request shows that a connection was closed, not why. A failure test that uses such a sign holds the cause of the close somewhere else, as the cases of the limit do here.

## Leftovers

Nothing of this review can be removed without `rm`, so it stays in the worktree, where git ignores it, and goes with the worktree:

- `target/cr1-174/tree/`, the scratch copy of the head, about 38 MB of source, with the fault switches in four files of the two servers, each marked `SCRATCH`, and the probe of row 2 in the target `dashboard_ui`. The two changed test files and the two support files in it are again those of the head.
- `target/cr1-174/logs/`, 26 log files.

The build folder of the scratch copy was cleared with `cargo clean` (1.9 GiB) as soon as the fault runs were done; the build output of the worktree itself was not touched. No container, no Docker volume.

`ls -d ~/.pero` at the start and at the end: no such folder. `pgrep -fl "pero "` at the end shows no process. The `pero` binary was never started by hand, and `pero prune` was not started. 51 GB were free at the end.

## Refused commands

None.

## Slips and deviations of this review

- `grep` was used on source files, on the specification and on the notes to find lines, and `pgrep` listings twice showed the command lines of other sessions; nothing of theirs was touched. No search command was used on a log.
- `04-check.log` was read by a helper session, as said above.
- The scratch copy was made with `git checkout-index`, not `git archive`.
- I ran faults of my own (G1 to G3) and two whole targets with a fault switched on, beyond what the specification lists.
- I expected case 41 to fail at the watchdog under G3; it passed. The expectation was wrong, and finding 2 records what was seen.
- One command did not start because a message arrived first; it was run later (`27-G3-nowake-case41-again.log`).
- Near the end the session's start folder was reported as another worktree. Every command of this review named the worktree of the task by its path, and nothing was read or written elsewhere.
