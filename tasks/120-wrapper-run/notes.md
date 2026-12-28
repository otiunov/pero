# 120-wrapper-run: notes

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 2 (approved in `design-review-2.md`), after main (6bc7175) was merged into the task branch.

Main moved to 657cad7 (130-config-main) while this step ran. It was merged a second time, after the commit of the tests (cfdd39b), so that the frozen `tests/acceptance/Cargo.toml` holds the line of 130 (`pero-config`, under `[dev-dependencies]`) below the line of this task. The merge was clean and touched no other file of the list below; the formatting check and both lints were repeated after it, the lint of the tree with `--locked`.

**The tests were compiled and linted. They were not run.** They build the `pero` executable from the tree and start it, the tree does not hold the code of this task yet, and X7 of the specification forbids running them on a tree with a stand-in or unfinished code. No `pero` process was started in this step, by a test or by hand, no shell command of a test step was tried, and nothing was signalled.

### Files added or changed under `tests/acceptance/`

| File | Change |
| --- | --- |
| `tests/acceptance/Cargo.toml` | One line, `pero-wrapper = { workspace = true }`, under `[dependencies]`, because the helper in `src/` uses it (specification, section 9) |
| `tests/acceptance/src/lib.rs` | Two lines: `mod wrapper;` and `pub use wrapper::{launcher, wait_wrapper};`. No other line: the comment of line 13 stays as it is |
| `tests/acceptance/src/wrapper.rs` | New: `launcher` and `wait_wrapper` (7.3, WH1 to WH4) |
| `tests/acceptance/tests/wrapper_run/main.rs` | New: the target, with the safety rules |
| `tests/acceptance/tests/wrapper_run/support.rs` | New: the ten commands of `test-cases.md` and the conventions |
| `tests/acceptance/tests/wrapper_run/groups.rs` | New: cases 1 to 5 |
| `tests/acceptance/tests/wrapper_run/time.rs` | New: cases 6 to 8 |
| `tests/acceptance/tests/wrapper_run/timeout.rs` | New: cases 9 to 16 |
| `tests/acceptance/tests/wrapper_run/stop_request.rs` | New: cases 17 to 20 |
| `tests/acceptance/tests/wrapper_run/daemon_gone.rs` | New: cases 21 and 22 |

Outside `tests/acceptance/`: `Cargo.lock` gained one line, `"pero-wrapper"` in the dependency list of `pero-acceptance`, written by Cargo; nothing else changed there. `child.rs`, `daemon.rs` and every test file of another task are untouched.

### The tests

22 tests, one for each case of kind A. The number in a name is the number of the case.

| Test | Case | File |
| --- | --- | --- |
| `case_01_the_wrapper_and_the_shell_each_lead_a_process_group_of_their_own` | 1 | `groups.rs` |
| `case_02_under_a_daemon_the_daemon_the_wrapper_and_the_step_are_three_groups` | 2 | `groups.rs` |
| `case_03_the_standard_input_of_the_command_is_at_its_end` | 3 | `groups.rs` |
| `case_04_the_output_of_the_command_does_not_reach_the_output_of_the_daemon` | 4 | `groups.rs` |
| `case_05_a_command_that_exits_with_3_gives_that_code_and_no_stop` | 5 | `groups.rs` |
| `case_06_the_two_times_of_the_result_are_read_from_the_clock` | 6 | `time.rs` |
| `case_07_a_second_before_the_deadline_nothing_is_stopped` | 7 | `time.rs` |
| `case_08_without_a_timeout_a_day_passes_and_nothing_is_stopped` | 8 | `time.rs` |
| `case_09_the_timeout_ends_a_command_with_the_termination_signal` | 9 | `timeout.rs` |
| `case_10_a_command_that_handles_the_signal_keeps_its_exit_code_and_is_stopped` | 10 | `timeout.rs` |
| `case_11_a_command_that_ignores_the_signal_is_killed_when_the_grace_has_passed` | 11 | `timeout.rs` |
| `case_12_with_a_grace_of_0s_the_kill_follows_the_termination_signal_at_once` | 12 | `timeout.rs` |
| `case_13_the_grace_is_counted_from_the_termination_signal` | 13 | `timeout.rs` |
| `case_14_after_a_stop_nothing_of_the_group_is_left` | 14 | `timeout.rs` |
| `case_15_a_timeout_of_0s_stops_the_command_as_soon_as_it_is_started` | 15 | `timeout.rs` |
| `case_16_what_a_command_leaves_behind_after_a_normal_end_is_not_signalled` | 16 | `timeout.rs` |
| `case_17_a_request_through_the_stopper_stops_the_command` | 17 | `stop_request.rs` |
| `case_18_a_request_through_the_process_of_the_step_stops_the_command` | 18 | `stop_request.rs` |
| `case_19_a_requested_stop_kills_a_command_that_ignores_the_signal_after_the_grace` | 19 | `stop_request.rs` |
| `case_20_a_request_right_after_the_start_stops_the_command_or_ends_the_wrapper` | 20 | `stop_request.rs` |
| `case_21_the_step_ends_and_its_result_is_written_after_the_daemon_was_terminated` | 21 | `daemon_gone.rs` |
| `case_22_the_wrapper_outlives_the_kill_of_the_process_group_of_the_daemon` | 22 | `daemon_gone.rs` |

Cases 2, 4, 21 and 22 run through a daemon and are plain tests; the other 18 use the launcher and are `#[tokio::test(flavor = "local")]`.

### How they keep section 6

- **X2.** No test names `pero_platform::send_signal`, and no test and no command runs `kill`, `pkill` or `killall`. The ten commands were compared with the table of `test-cases.md` by a script, byte for byte.
- **X3.** A `Stopper` is asked in cases 17, 19 and 20, each time before the `StartedStep` is given to `wait_wrapper`. The public `pero_wrapper::request_stop` is called in one place, case 18, with a clone of `StartedStep::process()` that is never changed, while the step is held and only after `wrapper_is_alive` said `Ok(true)`. After the end of the wrapper the same value is given only to `wrapper_is_alive`, which reads. No test builds a `ProcessRef`.
- **X1.** A number read from a file is compared (`wpid.txt`, `wpgid.txt`, `wppid.txt`, `pgid.txt`) or becomes a `support::Seen` (`shell.txt`, `child.txt`), which offers only a look with `process_is_alive`.
- **X5.** The longest `sleep` is 25; the one loop is that of GATE, with its 200 rounds.
- **X10.** `Launcher::new` is named only in `src/wrapper.rs`, and so is `StartedStep::wait`. Every wait is `wait_for` or a function of the harness that uses it.
- **The interim (design review 2, F16).** No test asserts it. Case 14 moves the clock the second time, after it has seen that the shell has ended, and allows `ended_at` of `T0 + 60 s` and of `T0 + 70 s`. It asserts nothing about S4, which case 14 never carries out in this task (F21).

### How they were checked

- **Compiled and linted against a stand-in.** `target/standin-120/` holds a scratch workspace: a crate named `pero-wrapper` with the public names and signatures of section 4 of the specification and of section 5.5 of 020, whose bodies do nothing (it starts no process, does not name `send_signal`, calls nothing of the system), and a manifest that builds the real files `tests/acceptance/src/lib.rs` and `tests/acceptance/tests/wrapper_run/main.rs` against it. `cargo clippy --all-targets -- -D warnings` there, with the `clippy.toml` of the repository, is green for macOS and for `--target x86_64-unknown-linux-gnu`. Nothing of it was executed.
- **In the tree.** `cargo fmt --all -- --check` is green. `cargo clippy -p pero-acceptance --lib --test skeleton -- -D warnings` is green: the helper uses only what 020 already has (`Launcher::new`, `StartedStep::process`, `StartedStep::wait`), so the library of the harness and the tests of the other tasks compile today. The target `wrapper_run` does not compile in the tree until the developer has built `StepStart::timeout`, `StepStart::grace`, `StartedStep::stopper`, `Stopper`, `StopRequest`, `wrapper_is_alive` and `request_stop`; so `scripts/check.sh` is red on this branch until then, and it was not run.
- **By reading.** Each test was read against its case, its statements and the table “What 122 changes”.

### Readings of the test cases

None of these left an expected value open; they are written down so that a reviewer can check them.

- **Which cases call `timeout` and `grace`.** The conventions say that a case calls them “where the case names them” and that “a case that names no timeout calls neither”; case 19 names a grace and no timeout. It is read as: each call is made exactly when the case, or the line above its table, names that value. So cases 9 to 11, 13, 14 and 16 call `.timeout(1m).grace(10s)`; case 12 `.timeout(1m).grace(0s)`; case 15 `.timeout(0s).grace(10s)`; cases 7 and 17 `.timeout(1m)` alone; case 19 `.grace(10s)` alone, which its `ended_at` of `T0 + 10 s` needs; cases 1, 3, 5, 6, 8, 18 and 20 neither.
- **What is not asserted.** Only what a case lists: `ended_at` is not compared in cases 1, 3, 8, 18 and 20 and in the daemon cases, and the status of the run is not compared in cases 2, 4, 21 and 22.
- **Where “the wrapper ends with 0” stands.** At the end of every launcher case but 20, after the last look of the case (after `survived.txt` in cases 14 and 16); in case 18 before the second `wrapper_is_alive`, as the case says.
- **A request is asserted at once.** The answer of a stop request is compared right after the call and before the wait for the result, so a request that was not sent fails the case there and not on the watchdog.
- **Case 4** rests on the daemon and the wrapper not writing the command of a step into their log, because the command itself holds the two marks. S13 says so for the wrapper, and the log lines of 020 hold no command.

### Leftovers

- `target/standin-120/` in this worktree, about 255 MB: the stand-in, the scratch manifests, a copy of `Cargo.lock`, five log files and the build output. It is under the ignored `target/`, in no commit, and `cargo clean` in the worktree removes it together with `target/proto-120/`, `target/review-120/` and `target/review2-120/`. The lint of the tree also left build output in `target/debug/`.
- No process: `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing at the end of the session.

## Design, iteration 2

Design review 1 (`design-review-1.md`) asked for changes: one P1, three P2 and ten P3 findings. All fourteen are closed in `spec.md`, `test-cases.md` and the section `## 120-wrapper-run` of `docs/open-questions.md`. No P3 is left open. No statement and no case was renumbered.

### How each finding was resolved

| Finding | Level | Resolution |
| --- | --- | --- |
| F1. The wait after the termination signal is not given to the processes of the step | P1 | The behaviour is now an **interim**, marked in D4, S3, S6, S10 (list 1), the note under E7, K-L1 and K-L8. A4 is no assumption and no question for the person any more: the concept answers it (section 12 and `docs/open-questions.md`). The two tasks are named by their board ids and are not optional: 017-platform-group-members and 122-wrapper-grace-group (depends on 121 and 017; 300-assembly depends on it). Section 10.2 says what 017 must offer and has the table of what 122 changes. K-L1 no longer gives “a single command” as a rule and names the shells. D4 says why the output pipes of 121 are not a way to the full wait. **No acceptance case asserts the interim** (see below) |
| F2. Every launcher case waits for the wrapper without a watchdog | P2 | New harness helper `pero_acceptance::wait_wrapper` (7.3, WH2): `wait_for` until `process_is_alive` of the wrapper process is `Ok(false)`, then `StartedStep::wait`. It is the only place of the acceptance crate that awaits `StartedStep::wait` (X10, review case 78). “The wrapper ends with 0” and case 20 use it. 7.3 says what happens to the wrapper and the step of a test that fails |
| F3. R4 has no test that can pass | P2 | The installation of the listeners is a value (K7), as the sender of K1 is. Case 68 leaves `real`: a unit test hands in an installation that fails, for SIGTERM and for SIGCHLD. R4 gives the exact error text. 4.5 states the I/O driver as a condition on the caller of `run_wrapper`. U5 is closed |
| F4. The ids of the recorder tests are not fixed | P2 | New rule X11: 2147483647 for the scripted P (cases 30 to 48) and for cases 23 and 59 to 61. Beyond what the review asked: no test calls a `request_stop` for a real id it no longer holds. Cases 54 and 55 look at the held state itself, and new case 23 tests the stopper over the fixed id; case 47 builds the deciding part of the shell type over P, without a process |
| F5. A hung wrapper under test is never ended | P3 | 7.3 (“When a launcher test fails”), limit K-L13, X9 (look after every run that failed on a watchdog; do not repeat a run that left a wrapper), command cases 93 and 94 |
| F6. Two comments of the frozen harness go out of date | P3 | As the main session decided, this task does not change them: section 9 says so, and section 10.1 has a note for the next task whose acceptance test author changes the harness, with both lines quoted. 10.1 also lists every text of 020 that the design replaces: W1 (the clause on the group), W7 and D7, A14, H9 in its effect, H11 point 2, A18, and two notes of its section 10 |
| F7. GATE runs longer than the 30 seconds of X5 | P3 | GATE gives up after 200 rounds: 23.2 s measured under `/bin/sh` and `/bin/dash`. Every `sleep 30` became `sleep 25`. X5 states the longest |
| F8. “The second kill closes the gap” | P3 | D6 says “narrows”. New limit K-L10 names the survivor. A6 in `docs/open-questions.md` says the same |
| F9. X7 names no commands | P3 | X7 gives `cargo test -p pero-wrapper --lib -- --skip real::`, names what is not run on a tree with a mutant or with unfinished code, and gives the order. New command case 95, run first |
| F10. C3 promises the default action for every signal | P3 | C3 names SIGTERM and SIGPIPE. New limit K-L11. R8 and A3 no longer say “default action” for the signals the wrapper does not handle |
| F11. What D2 rests on is not written down | P3 | D2 has the premise. K2 and review case 71 forbid ignoring SIGCHLD, waiting for any child and dropping the `Child` of the shell early. 7.3 has the sentence on Tokio’s handler in the test process |
| F12. S1 (a) does not say how the end is learned | P3 | S1 (a) says `try_wait`; the look of S7 belongs to the stop sequence alone. Unit case 39 checks that the look of S7 is never asked while running |
| F13. The stop handle: one thread, two paths without a case | P3 | New Q6: the look and the send, and the collecting poll and the end of the held state, are each under one lock, so a `Stopper` is sound on any thread and is `Send + Sync` (4.2, case 69). Q2 has the order of the drop. New cases 23 and 24 (Q4), 25 (K3), review case 81. K3 says what a shell without a usable id means. Tried in the prototype |
| F14. A wrapper that writes to a terminal from a background group | P3 | New limit K-L12 |

Taken over from the review into the notes for other tasks (section 10.1): a failing or a killed test can leave a wrapper and a step running, and for how long; what the process group means under systemd and under launchd, with the proof left to 232 and 301; that the `dash` of the Linux runner is unverified, with no case depending on it (7.4, U7).

### Acceptance cases and the interim

No acceptance case asserts the interim behaviour, so 122 has no frozen test of this task to change. The reviewer named case 14 as the one that 122 would have to change; it was rewritten instead:

- **Case 14** now asserts what holds in this task and with 122 alike: after the stop nothing of the group is left and the child never reached the end of its `sleep`. It allows `ended_at` to be `T0 + 60 s` or `T0 + 70 s`. That pair of values is the one trace of the interim in the frozen tests; 122 may narrow it and need not.
- **Case 10** (TRAP): the trap now waits for its `sleep` before the shell exits. So the group is empty when the shell has ended, and the case cannot depend on which of the two dies first once a wrapper looks at the group. The race was not seen with the old command (see the prototype), but nothing orders the two.
- Cases 9, 15, 17, 18 and 20 stop one process, the shell itself; cases 11, 12, 13 and 19 let the grace pass while the shell runs. Both are the same in either design.

The table “What 122 changes” in `test-cases.md` has this per case, and section 10.2 of the specification has what changes in the statements and in unit cases 32, 37, 42, 43 and 45.

### Changed statements

| Statement | Change | Cause |
| --- | --- | --- |
| Section 1, out of scope | 017 and 122 by name, not optional | F1 |
| D2 | The premise: SIGCHLD not ignored, no wait for any child, the `Child` not dropped early | F11 |
| D4 | Rewritten as an interim; why the pipes of 121 are not the way | F1 |
| D6 | “narrows”, with K-L10 | F8 |
| 4.2 | `Stopper` is also `Send` and `Sync` | F13 |
| 4.5 | The I/O driver as a condition on the caller | F3 |
| C3 | SIGTERM and SIGPIPE only | F10 |
| R2 | The order of the two listeners; installed through the value of K7 | F3 |
| R4 | The installation returns an error; the exact error text | F3 |
| R8 | “keep the action they had when the wrapper was started” | F10 |
| S1 | (a) is `try_wait` | F12 |
| S3, S6, S10 (list 1), E7 (note) | Marked **Interim** | F1 |
| S11 | Also for a signal dropped because the shell has no usable id | F13 |
| E3 | Which text `error` holds for R4 | F3 |
| Q2 | The order of the drop | F13 |
| Q6 | New: two steps under one lock | F13 |
| K2 | Three more things the crate never does | F11 |
| K3 | A shell without a usable id: nothing is sent, the sequence runs as S9 and S11 | F13 |
| K4 | The deciding part can be built over a given id without a process | F4 |
| K7 | New: the installation of a listener is a value | F3 |
| X3, X4 | Wording for `wait_wrapper` and for X11 | F2, F4 |
| X5 | The longest command is stated; `sleep` at most 25 | F7 |
| X6 | No unit test stops a real command | F2 |
| X7 | The command, what is forbidden, the order; unfinished code | F9 |
| X9 | After a watchdog failure; a person ends what is left | F5 |
| X10 | `wait_wrapper` is the only place that awaits `StartedStep::wait` | F2 |
| X11 | New: fixed ids | F4 |
| 7.2, 7.3 (WH1 to WH4), 7.4 | Unit tests have no watchdog and stop nothing; the helper `wait_wrapper`; what a failing test leaves; Tokio’s handler; the pull request check is Linux only; no case depends on the shell replacing itself | F2, F5, F11, the main session |
| Section 9 | The second export line; no other line of the frozen harness changes | F2, F6 |
| Section 10 | Rewritten: notes for 121, 232 and 301, the harness, the texts of 020; 10.2 with 017 and 122 | F1, F6, the main session |
| K-L1, K-L8 | Interim; K-L1 names the shells | F1 |
| K-L10 to K-L13 | New | F8, F10, F14, F5 |
| A4, A6 | A4 is answered by the concept; A6 names the survivor | F1, F8 |
| U1 to U8 | U3 partly tried, U5 closed, U7 and U8 new | F3, F13, the main session |

### Changed cases

| Case | Change | Cause |
| --- | --- | --- |
| Conventions | “The wrapper ends with 0” is `wait_wrapper`; “the process of `x.txt`”; what happens when a case fails | F2, F5 |
| Commands | `sleep 30` is `sleep 25` in SLEEP, TRAP, STUBBORN, LEFTOVER, EARLY and case 15; GATE has 200 rounds; TRAP waits in its trap; LEFTOVER writes `shell.txt` | F7, F1 |
| 9 | Checks C3 and no longer S6, which it cannot see | F1 |
| 10 | The new TRAP | F1 |
| 14 | Rewritten, see above | F1 |
| 15, 17, 18 | `sleep 25` through their commands | F7 |
| 20 | Waits with `wait_wrapper` | F2 |
| 23, 24 | New: the stopper over a fixed id after the held state ended; a wrapper without a usable id | F4, F13 |
| 25 | New: a shell without a usable id | F13 |
| 30 to 48 | P is 2147483647 | F4 |
| 39 | Also: the look of S7 is never asked while running | F12 |
| 47 | Built over P, without a process | F4 |
| 52 | Calls the private function behind `run_wrapper` with a recorder, so that the product holds no real sender in it (X4) | F4 |
| 53, 56 | `request_stop` only while the `StartedStep` is held; 53 also checks that the stand-in was not signalled | F4 |
| 54, 55 | Look at the held state; `request_stop` is not called for a free id; 55 also a cancelled `wait` | F4, F13 |
| 59 to 61 | The id is 2147483647 | F4 |
| 62 | The ids are named | F4 |
| 64 | `/bin/ps` by its path, so that the case does not depend on `PATH`; it waits for the stand-in; the comparison with the group of the test process is dropped, because a group that equals the own process id already says it | Own review |
| 67 | Withdrawn: a real stop in a unit test has no watchdog; acceptance case 15 is the same case | F2 |
| 68 | Outside `real`, through K7, for both signals | F3 |
| 69 | `Stopper` is `Send + Sync` | F13 |
| 71, 72, 73, 75, 77, 78 | Extended for D2, K3, K4, R2, X6, X10 | F11, F13, F2 |
| 81, 82, 83 | New review cases: Q6, K7, X11 | F13, F3, F4 |
| 93, 94 | What to do after a watchdog failure | F5 |
| 95 | New: the command of X7, run first | F9 |

### The prototype in iteration 2

The throwaway program of iteration 1, `target/proto-120/`, was extended; it is not product code and is in no commit. It ran on macOS 27.3 only. Every signal went through `pero_platform::send_signal`, for the process group or the process of a shell child that the program had started itself with `process_group(0)` and had not collected; the program asserts “not collected” before every send. Ids read from files (`child.txt`, `shell.txt`) were only looked up. Every child ended by itself within five seconds (`sleep 5` in place of `sleep 25`). No `pero` process was started, and nothing was signalled by hand.

| Part | What ran | Result |
| --- | --- | --- |
| `held-flag` | The held state of Q2 and Q6 with Tokio’s `Child`: one lock around the look and the “send”, and around each poll of the wait and the clearing. Only a recorder: no signal at all | Before `wait` a request was recorded, by the stopper and by its clone. After `wait`, after a drop of the started step, and after a `wait` that was dropped before it was polled, nothing was recorded. The started type compiled as `Send`, the stopper as `Send + Sync` |
| `iter2`, as this task has it | The new TRAP and the new LEFTOVER, 20 rounds each, and the commands of cases 9, 11, 12, 13, 15, 17, 18 and 19 once each; under `/bin/sh` and under `/bin/dash` | TRAP: `exited 7`, `T0 + 60 s`, `[Terminate→Group, Kill→Group]`, and `pgrep -g` listed nobody when the shell was seen as ended, 20 of 20. LEFTOVER: `signaled 15`, `T0 + 60 s`, two processes listed when the shell was seen as ended, the child gone, no `survived.txt`, 20 of 20. The others as in iteration 1. The same under both shells |
| `iter2`, waiting for the whole group | The same, with a stop sequence shaped as 122 would be: after the termination signal it waits until the shell has ended and `pgrep -g` lists nobody, or the grace has passed. `pgrep -g` stands for the function of 017 | The exit, the cause and `ended_at` were the same as above for every command but LEFTOVER, which gave `T0 + 70 s`, with the child gone and no `survived.txt`. The same under both shells. So the expected values of the acceptance cases hold both ways, and case 14 needs its two values |
| The TRAP of iteration 1 | `trap 'exit 7' TERM; sleep 5 & …; wait`, whose trap does not wait, 50 rounds per shell, in the whole-group shape | `pgrep -g` never listed the `sleep` when the shell was seen as ended. The race was not seen; the new TRAP removes it by construction |
| `scenarios` of iteration 1 | All of it once more, under `/bin/dash` | The same values as under `/bin/sh` |
| GATE | The loop with 200 rounds and no `go.txt`, under `/bin/sh` and under `/bin/dash`, no signal | 23.2 s each, exit code as given |

`pgrep -g` did not list the ended, held leader of a group. That is the one observation behind what section 10.2 asks of 017; everything else there is from reading.

### Unverified

Section 13 of the specification has the list. In short: everything on Linux, the `dash` of the Linux runner included; a real `pero wrapper` on the clock file; that two threads cannot divide the two steps of Q6 (tried on one thread only); what 017 can do on either system; how 122 will really be built, which the whole-group run above only imitates.

### Leftovers

- `target/proto-120/` in this worktree, now with `src/heldflag.rs`, the changes of this iteration, its build output and its scratch folders; and `target/review-120/`, the scratch program of the design reviewer. Both are under the ignored `target/`, are in no commit, and `cargo clean` in the worktree removes them.
- Outside the repository, in the temp directory of this session: `/private/tmp/claude-502/s/192299795534/scratchpad/gate-sh/ready.txt` and `/private/tmp/claude-502/s/192299795534/scratchpad/gate-dash/ready.txt`, left by the timing of GATE. They can only be removed with `rm`, so they stay.
- No process: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"`, `pgrep -fl "proto-120"` and `pgrep -fl "review-120"` found nothing at the end of the session.

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 120-wrapper-run` of `docs/open-questions.md` (assumptions A1 to A13; A4 and A5 carry a question for the person).

### The prototype

A throwaway program, `target/proto-120/` (ignored by git), with path dependencies on `pero-contracts` and `pero-platform`. It ran on macOS only, with the toolchain of the repository, built offline. Every signal went through `pero_platform::send_signal`, for the process group or the process of a `/bin/sh` child that the program had started itself with `process_group(0)` and had not collected; a type asserted “not collected” before every send. Every child ended by itself within five seconds. No `pero` process was started.

What it showed:

| Part | What ran | Result |
| --- | --- | --- |
| `observe` | 300 children `exit 3`, a SIGCHLD listener made before each spawn | At every notification `process_start` already returned `Ok(None)` and `try_wait` collected at once. A kill for a group that holds only the ended, held leader: `NoSuchProcess`, 300 of 300 |
| `sweep` | A shell that notes the termination signal and lives on, with a child that ignores it; a shell that dies of it, with such a child | After the kill of the group the end of the shell was seen without collecting; for a moment `try_wait` still said “not ended”. A second kill for the group, with the leader ended and held, killed the child that had outlived the shell; a third answered `NoSuchProcess` |
| `loops` | Each of the two 100 times, with the collect loop of S8 | First: “ended” was visible at once after the kill in 13 rounds, and in those the collect needed one more notification; no round hung; every shell `signaled 9`. Second: every sweep answered `Sent`, every shell `signaled 15`, no process was left |
| `misc` | Small facts | `yes` in a pipe dies of SIGPIPE (status 141): the dispositions of a step are the defaults. `/bin/sh -c 'sleep 2'` replaces itself with `sleep` on macOS; a compound command keeps the shell. Standard input of `/dev/null` reads as ended; `/dev/fd/1 -ef /dev/null` holds |
| `scenarios` | Sections 5.5 and 5.6 as one function on a `ManualClock`, with the commands of `test-cases.md` (with `sleep 5` in place of `sleep 30`); a stop request was an event inside the process | The expected values of acceptance cases 5 and 9 to 17 and of unit cases 32 to 35, 38 and 39 came out as written: for example `[Terminate→Group, Kill→Group]` with `signaled 15` for SLEEP; `exited 7` with `stop` for TRAP; the four signals, `signaled 9` and `ended_at = T0 + 70 s` for STUBBORN; the child of LEFTOVER gone at once and no `survived.txt`; `survived.txt` written for BACKGROUND; `requested` when a request and the deadline came together; no `stop` when the shell had ended at the look; the end of the grace at `T0 + 610 s` after a jump of the clock to `T0 + 600 s` |

| `stop-signal` | The program started itself as a stand-in wrapper, in a new process group, and held it; the stand-in read its input, installed its listener for SIGTERM and ran the same function. The request was `Terminate` for the process of the held stand-in | Sent at once, 60 rounds: the stand-in died of signal 15 every time, with no result and no `started.txt`, which is outcome (ii) of acceptance case 20. Sent when the command was ready, 20 rounds: the stand-in exited with 0 and reported `signaled 15` with `requested`, as cases 17 and 18 expect. Sent after the listener existed and before the shell was started, 20 rounds: the same result, so the listener keeps a request that comes before the first look (R5), which is outcome (i) of case 20. In all 20 ready rounds the stand-in led its own group, the step was in another, and neither was the group of the program |

The plain commands GATE, STDIN and WHO and the SIGPIPE check were also run once under `/bin/sh` with the environment `PATH=/usr/bin:/bin`, without any signal.

Not run: anything on Linux; a real `pero wrapper` on the clock file; the `Stopper` with its held flag; acceptance case 19 and the cases through a daemon. Section 13 of the specification lists what is unverified.

### Leftovers

- `target/proto-120/` in this worktree: the sources of the prototype, a copy of `Cargo.lock`, its build output and its scratch folders. It is under the ignored `target/`, is not part of any commit, and `cargo clean` in the worktree removes it.
- No process: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"` and `pgrep -fl "proto-120"` found nothing at the end of the session.
