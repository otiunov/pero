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

## Development, iteration 1

### What was built

All of it in `crates/pero-wrapper`. Nothing outside the crate and this folder changed, except one line of `Cargo.lock` (`log` in the dependency list of `pero-wrapper`). `crates/pero` is unchanged.

| File | What it holds |
| --- | --- |
| `src/signals.rs` | `Sender`, the one way a signal leaves the crate; `Sender::system` is the one function that names `pero_platform::send_signal` (K1). `Listener`, `Install`, and `system_listener`, the one function that names `tokio::signal::unix::signal` (K7) |
| `src/shell.rs` | The type of K4: `HeldShell` (the `Child` of the shell and its `SignalGate`), the only place with `try_wait` and `SignalTarget::Group`. `SignalGate` is the part that decides "may a signal be sent": a usable id and not collected. The interface `Shell` of K6: `has_ended`, `try_collect`, `signal` |
| `src/sequence.rs` | Sections 5.3 to 5.5: the running look S1 and the stop sequence S2 to S10, written against `Shell`. The only place with `Signal::Kill` (K5) |
| `src/command.rs` | `run_wrapper` hands in the system sender and the system installation; `run_with` carries out R2 (input, SIGTERM listener, SIGCHLD listener, `started_at`, shell); `supervise` builds the result; the write through `write_atomic` |
| `src/launcher.rs` | P1 (`process_group(0)` for the wrapper process), `Held` (the held state behind one lock, Q6), `Stopper`, `StopRequest`, `StopError`, `ProcessRefError`, `Drop` for `StartedStep` (Q2) |
| `src/adopted.rs` | `wrapper_is_alive` and `request_stop` for a `ProcessRef` (5.8), the checks of L3 in order |
| `src/document.rs` | The members `timeout` and `grace`, `StepStart::timeout`, `StepStart::grace` |
| `src/tests/` | The unit tests, one module per group of cases; `real.rs` is the module `real` (X6) |
| `tests/fixtures/record-wrapper.sh` | Extended to write its process group (case 64) |
| `tests/fixtures/gate-wrapper.sh` | New: a stand-in that ends when `go.txt` exists and gives up after 200 rounds (the case of F15) |

The interim of D4 is marked with "Interim (122-wrapper-grace-group)" in `sequence.rs` where S3, S4, S6, S8, S10 (list 1) and T6 are carried out, and in the head of that file (design review 2, F17).

### Kind U cases and their tests

All in `crates/pero-wrapper/src/tests/`; the name is `tests::<module>::<test>`.

| Case | Test |
| --- | --- |
| 30 | `sequence::a_shell_that_exits_is_reported_and_nothing_is_sent` |
| 31 | `sequence::a_shell_that_a_signal_ended_is_reported_without_a_stop` |
| 32 | `sequence::the_timeout_stops_a_shell_that_dies_of_the_termination_signal` |
| 33 | `sequence::the_grace_passes_and_the_group_and_the_shell_are_killed` |
| 34 | `sequence::a_grace_of_zero_kills_without_a_wait` |
| 35 | `sequence::the_grace_counts_from_the_termination_signal` |
| 36 | `sequence::the_longest_timeout_does_not_overflow` |
| 37 | `sequence::a_stop_request_stops_a_step_without_a_timeout` |
| 38 | `sequence::a_request_and_a_passed_deadline_at_one_look_give_requested` |
| 39 | `sequence::a_shell_that_has_ended_at_the_look_ended_by_itself` |
| 40 | `sequence::a_second_request_changes_nothing` |
| 41 | `sequence::the_deadline_is_not_looked_at_once_a_stop_has_begun` |
| 42 | `sequence::a_collection_that_is_not_ready_waits_for_the_next_notification` |
| 43 | `sequence::without_the_look_a_shell_that_ends_within_the_grace_is_not_swept` |
| 44 | `sequence::without_the_look_the_grace_passes_and_the_kill_is_sent_once` |
| 45 | `sequence::a_signal_that_the_system_refuses_does_not_end_the_sequence` |
| 46 | `sequence::a_collection_that_fails_gives_the_wait_error_and_sends_nothing`, and `sequence::a_collection_that_fails_after_the_sweep_sends_nothing_more` |
| 47 | `sequence::nothing_is_sent_for_a_collected_shell` (and `sequence::the_gate_of_a_held_shell_sends_to_its_group_and_its_process` for the other side) |
| 48 | `sequence::the_times_of_the_result_are_the_times_of_the_clock` |
| 25 | `sequence::nothing_is_sent_for_a_shell_without_a_usable_id` |
| 49 | `document::a_step_without_timeout_and_grace_writes_no_timeout_and_the_default_grace` |
| 50 | `document::the_timeout_and_the_grace_are_written_and_the_last_call_wins` |
| 51 | `document::a_document_of_the_020_form_is_a_step_without_a_timeout_and_with_the_default_grace` |
| 52 | `document::a_document_with_an_unknown_member_starts_nothing_and_writes_nothing` |
| 53 | `stopping::a_stopper_and_its_clone_send_the_termination_signal_to_the_held_wrapper` |
| 54 | `stopping::a_wait_that_returns_ends_the_held_state` |
| 55 | `stopping::a_drop_and_a_cancelled_wait_end_the_held_state` |
| 56 | `stopping::the_answers_of_the_system_become_the_answers_of_the_request` |
| 23 | `stopping::a_stopper_sends_nothing_once_the_step_is_no_longer_held` |
| 24 | `stopping::a_stopper_sends_nothing_for_a_wrapper_without_a_usable_id` |
| F15 of design review 2 | `stopping::a_stop_request_is_sent_while_the_wait_is_pending` |
| 57 | `adopted::the_id_zero_is_no_process_id` |
| 58 | `adopted::process_one_and_the_own_process_are_refused` |
| 59 | `adopted::a_start_that_cannot_be_read_is_an_error` |
| 60 | `adopted::a_process_that_does_not_run_or_cannot_be_looked_at_is_not_signalled` |
| 61 | `adopted::a_process_that_runs_gets_the_termination_signal_and_nothing_else` |
| 62 | `adopted::liveness_is_the_same_id_with_the_same_start` |
| 68 | `listeners::a_listener_that_cannot_be_installed_gives_not_started` |
| 63 | `real::the_wrapper_writes_the_result_of_a_command_that_exits`, `real::the_command_gets_its_folder_its_environment_and_its_own_process_group`, `real::a_command_that_cannot_be_started_is_reported_as_not_started`, `real::an_input_that_holds_no_step_starts_nothing_and_writes_nothing`, `real::start_runs_the_executable_as_the_wrapper_and_hands_the_step_over`, `real::an_executable_that_does_not_exist_gives_a_spawn_error` |
| 64 | `real::the_wrapper_process_leads_its_own_process_group` |
| 65 | `real::the_three_standard_streams_of_the_command_are_dev_null` |
| 66 | `real::a_command_that_writes_into_a_closed_pipe_dies_of_sigpipe` |
| 67 | Withdrawn, not written |
| 69 | `types::the_public_types_keep_their_traits` |

50 unit tests: 41 outside `real`, 9 in `real`.

### Departures from the specification

None in behaviour, names, signatures or errors. Readings that a reviewer should know:

- **Case 46 is tested one level below the file.** The scripted shell enters at `command::supervise`, which returns the `StepResult` or the error; `run_with` writes the file only from its `Ok` value. So "no result file" is asserted as "the error is returned", not by looking at a folder.
- **Case 42 scripts two "not ended" answers, not one.** A listener keeps one notification until it is taken, as Tokio's does. The notification of the end of the shell is still kept when the first collection after the sweep says "not ended", so the wrapper tries once more at once; only the second "not ended" makes it wait for a new notification, which is what the case asserts.
- **Case 34, "no sleep was pending between the first and the second record".** Asserted by the sequence ending with all four records while the clock stays at `T0 + 60 s`, with no pending sleep left.
- **S7, the look after the kill of S4.** After the kill the wait without a limit is a new wait, so the sequence looks at the shell once at its begin, as S7 says for the begin of a wait, and then after every notification of SIGCHLD.
- **K3, a shell without a usable id.** `HeldShell::start` logs it once; a stop sequence then logs the look that cannot be made once more and every dropped signal (S11). Three kinds of lines for a state that no system produces.
- **E3, "in one line".** Line breaks in the error text of the system are replaced by spaces; the text of R4 is passed on as it is.
- **A listener whose Tokio stream has ended** (`poll_recv` gives `None`, which Tokio does not do for a signal stream) counts as "no notification".
- **X6 and `wrapper_is_alive`.** Case 62 calls the public `wrapper_is_alive` outside `real`: it only reads and holds no sender. The public `request_stop(&ProcessRef)` is called by no unit test; its body is `request_stop_with` with the two values of the system.

No question for `docs/open-questions.md` came up: the specification answered everything that was needed.

### Unverified

- **Everything on Linux** (U1). No Linux machine was used; only `cargo clippy --target x86_64-unknown-linux-gnu` ran, which compiles and lints. Read for Linux: `process_start` returns `Ok(None)` for the states `Z`, `X` and `x` of `/proc/<pid>/stat` (`pero-platform/src/sys/procfs.rs`), so S7 sees an ended, held shell; the kernel sets that state before it notifies the parent, so the look after the notification of SIGCHLD finds it. `Child::try_wait` of Tokio does not collect in the background on Linux either: its pidfd reaper collects only inside a polled `wait`, which the wrapper never calls on the shell. The pull request check is the first Linux run of the stop sequence and of the `dash` of the runner (U7).
- **Two threads on the lock of Q6.** One thread was tested (the case of F15); that two threads cannot divide the look and the send is from reading: both are under one `Mutex`.
- **The real public `request_stop(&ProcessRef)`** runs only in acceptance case 18.
- **K-L10** (a process created at the moment of the kill, macOS) was not looked for.

### Checks, in the order asked

All on macOS, output in `target/dev-120/`.

| # | Command | Result | Time |
| --- | --- | --- | --- |
| 1 | `cargo build --workspace --locked` | green | 6 s |
| 1 | `cargo fmt --all -- --check` | green | under 1 s |
| 1 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | green | 7 s |
| 1 | The same with `--target x86_64-unknown-linux-gnu` | green | 9 s |
| 2 | `cargo test -p pero-wrapper --lib -- --skip real::` (case 95) | 41 passed | 0.30 s of tests |
| 3 | `cargo test -p pero-wrapper --lib -- real::` | 9 passed | 0.06 s of tests |
| 4 | `cargo test -p pero-acceptance --locked --test wrapper_run` | 22 passed | 1.67 s of tests, 11 s with the build |
| 4 | `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"` | nothing | |
| 5 | `cargo test -p pero-acceptance --locked --lib --test skeleton` | 3 and 43 passed | 3 s |
| 6 | `scripts/check.sh` | green, "all checks passed" | 29 s |
| 7 | `wrapper_run` twice more | 22 passed, 22 passed | 1.44 s and 1.44 s of tests |
| 7 | The three `pgrep` looks, 30 s after the last run (`pero wrapper`, `pero daemon`, `pero_wrapper-`) | nothing | |
| 8 | `git diff --exit-code 0f7ab0f HEAD -- tests/acceptance/` | no output | |
| 8 | `git diff origin/main HEAD -- Cargo.lock` | two lines: `pero-wrapper` under `pero-acceptance` (from the acceptance tests) and `log` under `pero-wrapper` (this iteration) | |

Case 95 was green before `real::`, the acceptance target or `scripts/check.sh` ran for the first time, and the code of sections 5.5, 5.7 and 5.8 was not changed afterwards (only `cargo fmt`). The first runs of the two unit commands and of the first build used `--offline` in place of `--locked`, because the lock file did not have the `log` line yet; Cargo added that one line and no package. Command case 93 asks for ten runs of `wrapper_run`; three were made here, as the main session asked, and the other seven are left to the integration tester.

No test failed at any point, no run reached a watchdog or a time limit, and no `pero` process was ever left behind. No signal was sent by hand, and no experiment outside the tests was run (X8).

### For the reviewer

- The unit test of case 55 leaves two stand-in scripts running for a moment after the test has ended (that is the case: a dropped `StartedStep` signals nothing). They end by themselves at once; when the temporary folder is gone first they print "No such file or directory" lines on the standard error of the test run. Nothing is left afterwards.
- `Sender` is `Arc<dyn Fn … + Send + Sync>`, so `Launcher` and `Stopper` stay `Send + Sync` (case 69). A test recorder is the same type built with `Sender::recording`, which exists only under `cfg(test)`, as do `Stopper::over`, `Stopper::held` and `Held::pid`.

### Leftovers

- `target/dev-120/`: the outputs of the checks and `tests_old.rs`, the old test file after its tests were moved into `src/tests/real.rs` (the deletion in the tree was made with `git rm --cached`, the file itself was moved, not removed). It goes with `cargo clean`.

## Code review, iteration 1

The result is `code-review-1.md`: changes requested, one P1 (a stop request that arrived before the shell was started is found one look late; with a timeout of `0s` the cause in the result is then `timeout` and not `requested`, against R5 and R6) and four P3 for the backlog. Reviewed at 14cebcf. The review was paused once by the person; the state at the pause was committed as `code-review-1-wip.md` (889dc10), and that file is removed in the commit of the review.

### What was run

- On the unchanged tree, in the order of X7: the unit tests outside `real` (41 passed), `real::` (9 passed), `wrapper_run` (22 passed, 1.58 s), `scripts/check.sh` (green, 998 tests), the linter for the Linux target, the build. The table is in the review.
- 49 mutants, in a scratch copy of the crate under `target/review-120-c1/mut/`, never in `crates/`. On that copy only `cargo test --manifest-path target/review-120-c1/mut/Cargo.toml --lib --offline -- --skip real::` ran, with a time limit of 30 seconds. 12 of the runs ended on that limit, because tests of a wrong sequence wait without an end; after each I waited 31 seconds and looked with `pgrep` before the next run, and nothing was left.
- One probe by X8, `target/review-120-c1/sigprobe/`: a program that starts itself as a child in a process group of its own, holds it, and sends that child one termination signal through `pero_platform::send_signal`. 40 rounds, each child ended by itself with the code 0. It measured when a listener of Tokio shows a signal (finding 1).
- No `kill`, `pkill` or `killall`, no signal by hand, no `rm`. No test of the unchanged tree failed, and none reached a watchdog.

### Leftovers

- No process: `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"` and `pgrep -fl "pero_wrapper-"` found nothing after the last run.
- `target/review-120-c1/`, under 1 MB: the outputs of the checks, of the mutant runs and of the probe, the driver `mutate.py`, and the sources of the scratch copy `mut/` and of the probe `sigprobe/`. The build output of both was removed with `cargo clean --manifest-path target/review-120-c1/mut/Cargo.toml`. The rest goes with a `cargo clean` of the worktree.

## Development, iteration 2

Closes `code-review-1.md`: the P1 (finding 1), and the P3 findings 2, 3 and 5; finding 4 in part. Only `crates/pero-wrapper/src/sequence.rs`, `src/tests/sequence.rs`, `src/tests/stopping.rs` and this file changed. The specification, the frozen acceptance tests, `crates/pero` and `Cargo.lock` are unchanged. The product still names the system sender in one place, `signals.rs` (`Sender::system`).

### Findings

| Finding | Level | What was done |
| --- | --- | --- |
| 1 | P1 | `sequence::run` begins with one turn of the runtime, `tokio::task::yield_now().await`, before its first look. The turn lets the runtime turn its driver, which is when a listener of Tokio learns of a signal that the process has received. So a request that arrived after the installation of the listeners and before the first look is found at the first look (R5, S1 (b)), and with a deadline that has passed it gives `requested` (R6, T4). The order "install the listeners, read `started_at`, start the shell, look" is unchanged; the turn is between the start of the shell and the first look. It is no wait: no timer, no sleep and no clock is involved, and the deadline is still `started_at` and the timeout. R5 is unchanged |
| 2 | P3 | New test: a shell that has ended and a grace that has passed at one look. Only the sweep is recorded, not the kill of S4 |
| 3 | P3 | The scripted shell notes when it is collected and keeps every signal the sequence asks for afterwards; `Scene::outcome` asserts for every scripted case that there is none |
| 4 | P3 | In part. `Scene::outcome` no longer awaits the task without an end: it lets the runtime turn (`settle`) and asserts that the task has finished, with the records in the message. `Scene::sleeps` replaces `wait_for_pending(1)` in the same way. A sequence that waits for an event that never comes is now a failed assertion. Left: a fault that makes the sequence spin without returning to the runtime (`>` for `>=` at the deadline or at the end of the grace: the sleep to a moment that has come is ready at once, and the loop never waits) still shows as tests that never end, because a task that does not return cannot be stopped from inside the test without a second thread and real time. The same holds for the lock of Q6 kept across the wait (F15 test): the request blocks the one thread. Tried on this tree, see below |
| 5 | P3 | Case 55 waits until each stand-in has ended by itself before the `StartedStep` goes (`ended_by_itself`: it reads `pero_platform::process_start` for the id of the held child until the system says "not running"; it sends nothing). The held state is asserted for the ended, uncollected stand-in, then the drop, and the unpolled `wait`, end it. Nothing of the test runs on when the folders are removed, and the test asserts that each stand-in wrote its last file. The "No such file or directory" lines are gone from the output (0 in the unit run and in `scripts/check.sh`) |

### New tests

All in `tests::sequence`:

- `a_request_shown_only_after_a_turn_of_the_runtime_is_found_at_the_first_look` (finding 1). Timeout `0s`, so the deadline has passed from the start. The request is fired by a task that waits until the code of the wrapper has begun to run and the runtime has turned after that, as the listener of the system shows a signal. Expects `stop` `requested`. No signal and no process.
- `a_timeout_of_zero_without_a_request_gives_timeout_at_the_first_look` (T4, the other side of the first).
- `a_shell_that_has_ended_when_the_grace_has_passed_is_not_killed` (finding 2).

Every kind U case keeps the test named in the table of iteration 1; case 55 keeps its name with the new body. 53 unit tests: 44 outside `real`, 9 in `real`.

### Faults tried against the new tests

Six deliberate faults in `sequence.rs`, one at a time, in the tree itself, each run only with `cargo test -p pero-wrapper --lib --offline -- --skip real::` (X7), each with a time limit of 120 s. The file was restored afterwards and compared with its saved copy.

| Fault | Result |
| --- | --- |
| The turn of the runtime removed | 1 failed: the new test of finding 1 |
| The clock asked before the shell in the grace (S14 of the review) | 1 failed: the new test of finding 2 |
| One more group kill asked for after the collection (S11) | 13 failed, on the new assertion of `outcome` |
| No kill of the shell itself (S08) | 6 failed on "the sequence did not end"; before, the tests never ended |
| `>` for `>=` at the deadline (S02) | never ended: the sequence spins |
| `>` for `>=` at the end of the grace (S15) | never ended: the sequence spins |

### Leftover processes: two, mine, not signalled

The last two faults left two test processes behind. The time limit ended `cargo`, and the test binary it had started went on. Both are unit test binaries of the recorder tests (`--skip real::`): the product code in them holds a recorder, never the system sender, and the only ids in them are those of X11, so they can signal nothing. They spin and use processor time (about 6 and 4 cores when looked at) until a person ends them:

- `28393 …/.worktrees/120-wrapper-run/target/debug/build/pero-wrapper/fa5dc923ad544586/out/pero_wrapper-fa5dc923ad544586 --skip real::`
- `29634 …` the same command line

I did not signal them, as X9 says. This was my mistake: the review says of S02 and S15 that their tests never end, and I ran them with a time limit that ends only `cargo`. The runs below were made while the two were running; all were green all the same.

### What was run

On macOS, output in `target/dev-120-i2/`, each with a time limit and into a file. The machine was under heavy load from other sessions and from the two processes above.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-wrapper --lib --locked -- --skip real::` on the finished change | 44 passed, 9 filtered out |
| 2 | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | green |
| 3 | `cargo test -p pero-wrapper --lib --locked -- real::` | 9 passed |
| 4 | `cargo test -p pero-acceptance --locked --test wrapper_run`, three times | 22 passed each time (3.78 s, 2.09 s, 3.32 s) |
| 5 | `cargo test -p pero-acceptance --locked --test skeleton` | 43 passed |
| 6 | `scripts/check.sh` | green, "all checks passed", 1001 tests passed, 0 failed |
| 7 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | green |
| 8 | `git diff --exit-code 0f7ab0f HEAD -- tests/acceptance/` | no output |
| 9 | `pgrep -fl "pero wrapper"`, `"pero daemon"`, `"pero_wrapper-"`, 30 s after the last run | no wrapper and no daemon; the two processes named above |

No test of the finished tree failed and none reached a watchdog. No `kill`, `pkill`, `killall`, no signal by hand, no `rm`, no probe.

### Unverified

- **Everything on Linux.** What in this change could behave differently there:
  - The turn of the runtime. The fix rests on Tokio turning its driver when the one task yields, and on the driver showing a signal that the process has received at that turn. On both systems the handler writes into a pipe that the driver reads at its turn (kqueue here, epoll there), so one turn should be enough on Linux too, but it was not measured there. If one turn were not enough, the result would be the one of the review again (a request before the first look found one look late); nothing else would change.
  - Case 55 now rests on `process_start` saying "not running" for a child that has ended and is not collected. On Linux that is the state `Z` in `/proc/<pid>/stat`, read by `pero-platform`; the stop sequence of the product rests on the same. If it did not hold, the test would not end.
- **Finding 1 end to end in the product.** The unit test models the listener of the system; the reviewer's probe measured that listener, with `yield_now` as the turn that shows the signal. No test sends a real request before the first look of a real wrapper with a timeout of `0s`: no acceptance case does, and a unit test must not.
- A child that is dropped after it has ended (case 55) stays uncollected in the test process until Tokio collects its orphans or the test binary ends. Nothing is left afterwards.

### Leftovers

- The two processes named above.
- `target/dev-120-i2/`: the outputs of the runs, of the six faults, and `sequence.rs.good`, the saved copy. It goes with `cargo clean`.

## Code review, iteration 2

The result is `code-review-2.md`: approved. Reviewed at ef27867. No P0, P1 or P2 is open. Finding 1 of review 1 (P1) is closed, and so are its findings 2, 3 and 5; finding 4 is open in part. Four P3 are left for the backlog:

- Finding 4 of review 1, the rest: a fault that makes the sequence spin (S02, S12, S15) or that keeps the lock of Q6 across the wait (L04) still shows as a test binary that never ends.
- Finding 6: the first look finds the request because of what Tokio 1.55.1 does at `yield_now`, which its documentation does not promise, and no test would notice another behaviour. For whoever raises the version of Tokio.
- Finding 7: the wait of case 55 (`ended_by_itself`) has no bound. It cannot hang as the code stands.
- Finding 8: the test of a timeout of `0s` without a request checks “no sleep on the clock” after the sequence has ended, when the check says nothing.

### What was run

All on macOS; the outputs are in `target/review-120-c2/`.

- On the unchanged tree: the recorder tests (44 passed; 30 more runs, all green), `real::` (9 passed; 5 more runs), `wrapper_run` (22 passed; 3 more runs), `scripts/check.sh` (green, 1001 tests), the linter for the Linux target, the freeze of the acceptance tests against 0f7ab0f, `crates/pero/` against main. The table is in the review.
- Ten mutants in a scratch copy of the crate under `target/review-120-c2/mut/`, never in `crates/`: the baseline, M1 and M2 (the turn removed, the turn behind the first look), S01, S14, S11, S08, S05, S06, S19. For each the test binary was built with `--no-run` and started itself with `--skip real::` under an alarm of 60 seconds that stays with the binary. Every run ended by itself in under a second. S02, S12, S15 and L04 were not run.
- Two probes by X8. `sigprobe/`: a child of the probe that installs the listeners of Tokio and gets one termination signal from the probe, through `pero_platform::send_signal`; with one `yield_now` before the look the request was shown in 40 of 40 rounds, without it in 0 of 40. `e2e/`: the real `pero wrapper` of the unchanged tree, started through the public `Launcher` with a timeout of `0s` and the command `exec /bin/sleep 3`, and asked once to stop through the `Stopper` of the held `StartedStep`, at a swept moment; 735 rounds, 8 of them with `stop` `requested`, which only a request found at the first look can give. Every wrapper ended by itself.
- No `kill`, `pkill` or `killall`, no signal by hand, no `rm`. No test of the unchanged tree failed and none reached a watchdog. One run of mine failed by my own command: `real::` started from the test binary outside cargo fails one test on its precondition that `CARGO_PKG_NAME` is set; through cargo all 9 pass.

### Leftovers

- No process of mine: `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `sigprobe` and `e2eprobe` found nothing after the last run.
- The two processes of development iteration 2 (pid 28393 and pid 29634) were there when the review began and were gone at 23:10 local time. I did not signal them, and no run of mine rebuilt their binary.
- `target/review-120-c2/`, 5.6 MB: the outputs, the driver `mutate2.py`, the sources of the scratch copy `mut/` and of the probes `sigprobe/` and `e2e/`, and the 735 small folders of the second probe under `e2e-work/`. The build output of the three was removed with `cargo clean --manifest-path`. The rest goes with a `cargo clean` of the worktree.

## Publish

Attempt 1, on macOS, on the committed tree at 2b87bf2 (X7: no change to code or tests). The outputs are in `target/publish-120/`.

- Merge: none. After `git fetch origin`, `origin/main` was still 657cad7, which the branch already holds.
- `scripts/check.sh`: green, 1001 tests passed, 0 failed, 0 ignored. No test reached a watchdog.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green.
- `cargo build --workspace --locked`: green.
- Freeze: `git diff --exit-code 0f7ab0f HEAD -- tests/acceptance/` is empty. Against `origin/main` the branch changes only `tests/acceptance/Cargo.toml`, `tests/acceptance/src/lib.rs`, `tests/acceptance/src/wrapper.rs` and the seven files of `tests/acceptance/tests/wrapper_run/`.
- Leftovers (X9): `pgrep -fl` for `pero wrapper`, `pero daemon` and `pero_wrapper-` found nothing before and after the runs. No `kill`, `pkill`, `killall` and no `rm`. `target/publish-120/` goes with `cargo clean`.
