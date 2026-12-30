Verdict: changes requested

# Code review 3 of 122-wrapper-grace-group

Reviewed: the branch `task/122-wrapper-grace-group` at `b675f35` (development 3), as `git diff 24d2ed3 b675f35` on top of what reviews 1 and 2 read: `crates/pero-wrapper/src/tests/sequence.rs` (+96), `src/tests/trace.rs` (+5, a comment) and the section “Development 3” of `notes.md`. Everything was run on macOS; nothing was run on Linux.

In short. F5 of review 2 is closed, exactly as the developer reports. The product code is still byte for byte that of `42e2069` and still has no finding. I then did what point 2 asks: one table of every statement with what holds it, and a fault seeded wherever the table showed a clause that no fault had tried yet. Twenty more faults, fifteen caught. One clause of this specification is left without a test: GW12 counts the two lines of “cannot tell” apart, one for the shell and one for the group, and a fault that lets the first of them silence the other passes every test. By the rule that made F1 and F5 it is P2. One unit test with two scenes closes it; both scenes are below, with the traces of my reference model. This is the whole list: the section “What closes the task” says what review 4 will seed and what it will not look for any more.

## The findings of the earlier reviews

| Finding | State |
| --- | --- |
| F1 (P2, review 1), the log lines of GE4 and the reads of the clock | Closed in review 2 |
| F3 (P3, review 1), a spinning fault | Closed in review 2 |
| F5 (P2, review 2), the wait after the kill of GW6 | Closed. Point 1 below |
| F7 (P3, review 2), the one logger | Closed: `trace::start` now says that its logger must stay the only one of the test binary |
| F2, F4 (P3, review 1), F6 (P3, review 2) | Open, backlog. Point 5 below |

## Findings

### F8 (P2). The two lines of “cannot tell” are counted apart by the specification and by no test

Where: `crates/pero-wrapper/src/tests/sequence.rs`: `a_group_that_cannot_be_told_is_logged_once_in_a_stop` (1888), `a_shell_that_cannot_be_described_is_logged_once_in_a_stop` (1948) and `a_shell_that_cannot_be_described_only_after_the_kill_is_logged_then_and_once` (2049) each have one of the two questions fail, never both in one stop. The lines of the product that are therefore held by reading only: `crates/pero-wrapper/src/sequence.rs` 140 and 156, the two conditions of “already logged”.

References: GW12 (“The first error of (a) in one stop is logged … ; so is the first error of (b). Later errors of the same question in the same stop are not logged”), GE4 (three lines, each at most once in one stop), GW2 (“each at most once”); `CLAUDE.md`, “Findings and limits”; the rule of the main session for seeded faults.

What is wrong: each of these faults leaves all 109 unit tests green.

- (a) Fault q03: `if self.group || self.shell` in the place of `if self.group` (line 156). In a stop that has logged the line of the shell, the first error of the look at the group is not logged.
- (b) Fault q04: the same the other way round (line 140). In a stop that has logged the line of the group, the first error of the look at the shell is not logged.
- (c) Fault q01: at a look whose group cannot be told, a second read of the clock and a second look at the shell (line 222). No look of that kind has an exact trace: the test of line 1888 reads the lines only.

On the level. (a) and (b) change what the wrapper logs, the clause is one of this specification (“of the same question”), and the code is new in this task: that is the rule by which F1 and F5 were P2, and I keep it. Both need one cause that makes the two looks fail at different moments of one stop, such as a system that runs out of file descriptors for a while; the loss is one `warn` line. (c) alone is P3, as (c) of F5 was: a value that is read and dropped. It is listed here because the same test closes it.

What closes it: one unit test with two scenes, with what exists (`Look::FailsBefore`, `Look::FailsFrom`, `Group::CannotTell(unsettled)`, the trace, `SHELL_LINE`, `GRACE_LINE`). The traces are those of my reference model, written from the specification alone (`target/cr3-122/model-scenes.txt`). At T0 + 60 s the look can be made twice, because the notification of the shell’s end is waiting; the line stands in the first only.

1. The shell first, then the group. `ends_on: EndsOn::Terminate`, `look: Look::FailsBefore(after(61))`, `group: Group::CannotTell(unsettled)`.
   - T0 + 60 s: sleeps, next T0 + 61 s. The stop begins `[now, send Terminate to Group]`; the first look is `[shell?, the line of the shell, now, sleep T0 + 61 s]`.
   - T0 + 61 s: sleeps, next T0 + 62 s; the trace is exactly `[shell?, group?, the line of the group, now, sleep T0 + 62 s]`.
   - T0 + 62 s: sleeps, next T0 + 63 s; exactly `[shell?, group?, now, sleep T0 + 63 s]`.
   - T0 + 70 s: ends; exactly `[shell?, group?, now, send Kill to Group, the line of the grace, collect, now]`; records `[T→G, K→G]`; `exit` signaled 15; `ended_at` T0 + 70 s.
   - The lines of the whole stop: the shell, the group, the grace. This fails with q03 and with q01.
2. The group first, then the shell. `ends_on: EndsOn::Terminate`, `look: Look::FailsFrom(after(62))`, `group: Group::CannotTell(unsettled)`.
   - T0 + 60 s: sleeps, next T0 + 61 s; the first look is `[shell?, group?, the line of the group, now, sleep T0 + 61 s]`.
   - T0 + 61 s: exactly `[shell?, group?, now, sleep T0 + 62 s]`.
   - T0 + 62 s: exactly `[shell?, the line of the shell, now, sleep T0 + 63 s]`.
   - T0 + 70 s: ends; exactly `[shell?, now, send Kill to Group, send Kill to Process, the line of the grace, shell?, collect, now]`; the three records; `exit` signaled 15; `ended_at` T0 + 70 s.
   - The lines of the whole stop: the group, the shell, the grace. This fails with q04 and with q01.

### F9 (P3). No test stops a step with the longest grace

Where: `crates/pero-wrapper/src/sequence.rs` 188, `begun.saturating_add(grace)`, a line that is the same on main (120).

Reference: GW1 (“120 S2, unchanged”: `grace_end = t.saturating_add(grace)`).

Fault m01, a grace that overflows ends at once, passes all 109 unit tests. `the_longest_timeout_does_not_overflow` holds the same for the timeout and never begins a stop. The line and the gap are those of 120, so this is not against this branch. For the backlog.

### F10 (P3). No test fails the collection of a shell without a usable id during a stop

Where: `crates/pero-wrapper/src/sequence.rs` 204.

Reference: GW13 (“120 K3, unchanged”), 120 E6.

Fault s04, the error of that collection swallowed, passes all 109 unit tests: the wrapper then waits to the end of the grace and returns the error there, if the collection still fails. The line came with 120 and so did the gap, and two things must go wrong at once, the first of which 120 K3 says no system does. For the backlog.

### F11 (P3). Three kinds of look have no exact trace

Where: `crates/pero-wrapper/src/tests/sequence.rs`: the look whose group cannot be told (closed with F8 if its scenes assert the whole trace), the look of a shell without a usable id (`nothing_is_sent_for_a_shell_without_a_usable_id`, 1057), and the tries of a collection that is not ready (878, 1416).

Reference: GW2 (“each at most once”), GW13; no statement for the third.

At these three a read of the clock or a look at the shell whose answer is dropped passes the tests. It changes nothing that a caller, a file or a signal can show. For the backlog.

No other finding. Nothing of the levels P0 or P1.

## What closes the task

- Needed for an approval: a test that fails with q03 and one that fails with q04 (F8 (a) and (b)).
- Not needed: q01 and everything in point 5. If development 4 closes q03 and q04 with the lines alone and leaves q01, I approve.
- What review 4 does: it seeds the 65 stored faults again (`target/cr3-122/faults/`, one folder for each with its `fault.diff` and its output on `b675f35`), compares the new test with the model, and runs the check. It seeds nothing new in lines that development 4 does not change. The sweep of this round took every line of the stop sequence (`sequence.rs` 137 to 297) and tried each change of one line that alters what is sent, what is waited for or what is logged; the table of point 2 and the list of point 3 show them. What is left is named in F8 to F11 and in point 5.

## The five points

### 1. Is F5 closed?

Yes.

The four faults, seeded again with my own diffs of review 2 (the unit tests without `real::`, 109 tests). Each fails exactly one test, the one the developer names:

| Fault | Test that fails |
| --- | --- |
| n05, a read of the clock after the kill while the shell runs | `after_the_kill_a_shell_that_runs_is_waited_for_without_the_clock` |
| n20, the wait after the kill given up by the clock | `after_the_kill_a_shell_that_runs_is_waited_for_without_the_clock` |
| n06, a read of the clock after the kill when the shell cannot be described | `a_shell_that_cannot_be_described_only_after_the_kill_is_logged_then_and_once` |
| n22, the first error of the look at the shell after the kill not logged | `a_shell_that_cannot_be_described_only_after_the_kill_is_logged_then_and_once` |

The expected values against the model and the specification. The two tests are the two scenes of review 2, and their traces are those the model gave then (`target/cr2-122/model-scenes-2.txt`, scenes 7 and 8), event for event:

- A described shell that runs after the kill: with the clock an hour on, a notification gives exactly `[shell?]` and the three records stay (GW7: “not ended” waits for the next notification, no clock, no limit); the end of the shell gives `[shell?, send Kill to Group, collect, now]` and the four records (GW8, GW10 list 2; GE2 for the last read); the group was asked zero times (GW7).
- A shell that cannot be described only after the kill: at T0 + 70 s the look tells, so the three records and the line of the grace alone (GW6, GE4); then `[shell?, the line of the shell, collect]` (GW7: `try_wait` at this look; GW12 and GE4: the first error of (a), logged then); then `[shell?, collect]` (no second line); then `[shell?, collect, now]` with the three records (GW10 list 3: nothing more is sent).

The values are those of the specification. Nothing in the two tests was fitted to the code.

### 2. Is anything left of the kind that made F1 and F5?

One clause, F8. Apart from it, no branch and no statement of the new sequence is seen through the record of the signals only.

How the tests see each branch of the stop, after development 3:

| Branch | Seen through |
| --- | --- |
| The beginning (GW1) | Exact trace |
| A look: shell ended, a member | Exact trace |
| A look: shell ended, no member, and the end by the empty group | Exact trace |
| A look: shell ended, group cannot be told | Lines, records, sleeps, the result. No exact trace: F8 |
| A look: shell runs | Exact trace |
| A look: shell cannot be described | Exact trace |
| A look: shell without a usable id | Records, sleeps, the number of looks at the group, the result. No exact trace, no lines: F11, F6 |
| The grace has passed, shell ended | Exact trace |
| The grace has passed, shell runs or cannot be described; the two kills and the line | Exact trace |
| After the kill: ended, not ended, cannot tell with each answer of the collection | Exact trace; the error of the collection through the error of the wrapper |
| The last kill and the first collection | Exact trace |
| A collection that is not ready, and one that fails | Records, sleeps, the result or the error. No exact trace: F11 |

The statements, one by one. “Fault” names a seeded fault that fails the test; f is of review 1, n of review 2, m, q, r and s of this review. A case with a number is an acceptance case of `wrapper_grace_group`.

| Statement | What holds it |
| --- | --- |
| GW1, the read of the clock, then the termination signal; `grace_end` | `at_a_look_the_clock_is_read_after_the_shell_and_its_group` (the beginning; n10), `the_grace_counts_from_the_termination_signal`, `the_poll_counts_from_the_look_and_never_passes_the_end_of_the_grace`. The longest grace: no test (F9) |
| GW2, the look: (a), (b) only for an ended shell, (c), each once | `at_a_look_…` (f01, f02, n15, r01); zero looks at the group in the tests of case 19 and of a shell that cannot be described. That (a) does not collect: `a_collection_that_fails_is_met_only_after_the_last_kill`. The answers of the real look at the group: cases 1 and 2 (f21, by reasoning). Once, at a look whose group cannot be told: F8 (c) |
| GW3, the two ends and their order | `an_empty_group_ends_the_wait_before_the_clock_is_read` (f06, f12, r02), `a_clock_that_jumps_to_the_end_of_the_grace_ends_the_wait_for_the_group` (f13); cases 1 and 2 |
| GW4, the wait and `wake` | `a_member_that_outlives_the_shell_is_polled_until_the_group_is_empty`, `a_member_that_never_ends_is_polled_every_second_and_killed_when_the_grace_has_passed`, `the_poll_counts_from_the_look_…`, `a_shell_that_ends_within_the_grace_turns_the_wait_into_a_poll_of_its_group`, `a_shell_that_can_be_described_again_and_runs_is_waited_for_until_the_grace_ends` (f03, f04, f05, f15, m02, r12); cases 1 and 2 |
| GW5, when a look is made | The first look at once: `at_a_look_…` and 24 others (r14). No look by a request: `a_second_request_during_the_wait_for_the_group_causes_no_look` (r15). None by a read of a pipe: `capture::reads_of_a_pipe_cause_no_look`. None by the deadline: `the_deadline_is_not_looked_at_once_a_stop_has_begun` |
| GW6, the grace has passed | `the_line_of_the_grace_follows_the_signals_and_is_written_once`, `a_shell_that_has_ended_when_the_grace_has_passed_is_not_killed`, `a_shell_that_cannot_be_described_at_the_end_of_the_grace_is_killed` (f07, f14, m05, r08); cases 1, 3, 4 |
| GW7, after the kill | The two tests of development 3 and the three of design review F2, `after_the_kill_…` (f16, f19, n05, n06, n19, n20, n22, m12, s01, s02). The look at once after the kill: `a_shell_that_cannot_be_described_is_waited_for_until_the_grace_has_passed` (m17) |
| GW8, the last kill | `an_empty_group_…`, `the_line_of_the_grace_…`, `the_last_kill_is_sent_once_when_the_collection_is_not_ready` (f06, n03, n04, n16, n24); cases 1 and 2 |
| GW9, collecting | `a_collection_that_is_not_ready_waits_for_the_next_notification`, `a_collection_that_fails_is_met_only_after_the_last_kill`, `a_collection_that_fails_after_the_last_kill_sends_nothing_more` (n24, s03). Nothing looked at and nothing asked to be sent after the collection: the two assertions that the support makes after every stop (m12) |
| GW10, the three lists | The records of every test of a stop (f06, f07, f14, r08); case 1 for list 1 |
| GW11, a grace of `0s` | `a_grace_of_zero_kills_without_a_wait`, `a_grace_of_zero_kills_the_group_of_an_ended_shell_without_a_wait` (f13) |
| GW12, cannot tell | Asked again, never “empty”: `a_group_that_cannot_be_told_once_is_asked_again_at_the_next_look`, `a_group_that_can_never_be_told_is_waited_for_until_the_grace_has_passed`, `a_shell_that_cannot_be_described_once_is_asked_again_at_the_next_look`, `a_shell_that_cannot_be_described_is_waited_for_until_the_grace_has_passed` (f08, f09, f15). Each first error logged, and once: the three tests of the lines (f17, n13, n14, n22, r03, r04). The two lines counted apart: **no test, F8** |
| GW13, a shell without a usable id | `nothing_is_sent_for_a_shell_without_a_usable_id` (f18, f19, n19, n21, m12). Its line and a collection that fails: F6, F10 |
| GW14, outcomes of signals | `signals_that_the_system_refuses_do_not_change_the_wait_for_the_group`, `no_such_process_does_not_end_the_wait`, `a_signal_that_the_system_refuses_does_not_end_the_sequence`. The `warn` line: F6 |
| GW15, only `clock.sleep_until` | By reading: the two sleeps of `sequence.rs` are lines 99 and 243, both on the clock; no thread, task or timer outside the tests (searched); the lint of the check forbids every other time |
| GE1, `stop` and `exit` | The result in every test of a stop; cases 1 to 4 |
| GE2, `ended_at` | The traces that end with `collect, now` (n04); `the_poll_counts_from_the_look_…`, `the_times_of_the_result_are_the_times_of_the_clock`; cases 1 to 3 |
| GE3, the four rows | Rows 1 and 3: the tests of cases 10, 12 and 13; row 2: `a_shell_that_ends_within_the_grace_…`; row 4: `the_grace_passes_and_the_group_and_the_shell_are_killed`; cases 1 to 4 |
| GE4, the three lines | The six tests of development 2 and the second of development 3 (f10, f17, n01, n02, n07 to n09, n11 to n14, n17, n22, r03, r04). “None with the command or the environment”: by reading, the three texts take the step key and the error of the platform. The two lines of the looks counted apart: F8 |
| GE5, a stop while the command ends by itself | `a_shell_that_ends_within_the_grace_…`, `a_shell_that_has_ended_when_the_grace_has_passed_is_not_killed` |
| GR1, a request changes nothing | `a_second_request_during_the_wait_for_the_group_causes_no_look`, `a_second_request_changes_nothing` (f11, r15); case 3 |
| GR2, the daemon’s end | Case 3. The code is unchanged: `launcher.rs` has no difference to main |
| GR3, the deadline | `the_deadline_is_not_looked_at_once_a_stop_has_begun` |
| GR4, a normal end | `a_shell_that_exits_is_reported_and_nothing_is_sent`, `a_shell_that_a_signal_ended_is_reported_without_a_stop`, `a_shell_that_has_ended_at_the_look_ended_by_itself` (f20); frozen case 16 of 120, 67 and 68 of 121 |
| GC1, GC2, the capture through the wait | `capture::what_is_written_during_the_wait_for_the_group_is_captured`; case 4 |
| GC3, the capture makes no look | `capture::reads_of_a_pipe_cause_no_look` |
| GC4, `capture.rs` unchanged | By reading: `git diff main...HEAD -- crates/pero-wrapper/src/capture.rs` is empty, and so for `launcher.rs`, `adopted.rs`, `signals.rs`, `document.rs`, `encoder.rs`, `mask.rs`, `logfile.rs` |
| GC5, a look blocks the thread | By reading: the look is a plain call (GD13); nothing to assert |
| GN1, who asks | By reading: one line of the workspace outside `pero-platform` names `process_group_has_members`, `shell.rs` 226, and one line calls it through the interface, `sequence.rs` 217, in the stop (f20) |
| GN2, no look without a stop | The three tests of GR4: zero looks (f20) |
| GN3, no poll while the shell runs | `the_grace_passes_and_the_group_and_the_shell_are_killed`, `at_a_look_…` (f02, r12) |
| GN4, one look for each poll and each notification | `a_member_that_never_ends_is_polled_every_second_…`, the exact second look of `at_a_look_…` (f03, f04, f13 with the bound) |
| GN5, the cost of a look | By reading and by the measurement of review 1 (26 to 106 µs on macOS); Linux is not measured |
| GK1, one function names the call | By reading: `shell.rs` 221 to 227, with the `Pid` of the gate |
| GK2, the type refuses | `the_group_is_looked_at_only_for_a_held_shell_with_a_usable_id` |
| GK3, four abilities, every path scripted | By reading, and this table |
| GK4, no look at the group after a kill | The assertion of every stop in the support (f16) |
| GK5, no thread and no task | By reading (searched) |
| GK6, no “Interim” | By reading (searched: nothing) |
| GK7, the sentence in `lib.rs` | By reading: `lib.rs` 12 to 14 and 75 |
| 4.1, `GROUP_POLL` | Case 5: the constant is public and one second. That the wait uses one second is GW4 (f04) |
| GL1, K-L10 stays on macOS | By reading: a limit. What the code must not do, send after the collection, is GW9 |
| GL2, up to one poll after the last process | `a_member_that_outlives_the_shell_…`; case 2 |
| GL3, a system that cannot answer | `a_group_that_can_never_be_told_…`, `a_shell_that_cannot_be_described_is_waited_for_…` |
| GL4, a process that the termination signal missed | `a_member_that_never_ends_is_polled_every_second_…`; the race itself cannot be staged |
| GL5, GL6, GL7, GL9, GL10 | By reading: limits, nothing to hold |
| GL8, a wrapper under a clock that stands | By reading: a limit of tests; `checked` of the new target is its remedy, and its failure path has never run |

In short: 52 statements. 33 are held by a unit test, 14 of them by an acceptance case as well; 2 by an acceptance case alone (GR2, 4.1); 17 by reading, of which 7 are limits and the others are properties of the text of the code (who calls what, which files are unchanged, no thread, the cost). Of the 33, one has a clause without a test (GW12: F8), and four have a clause for the backlog (GW1: F9; GW2: F8 (c) and F11; GW13: F6 and F10; GW14: F6).

The faults seeded for this table, where no fault had tried the clause yet (the unit tests without `real::`, 109 tests):

| Fault | Statement | Tests that fail |
| --- | --- | --- |
| m01, a grace that overflows ends at once | GW1 | None: F9 |
| m02, the wait does not hear the end of a child | GW4 | 7, among them `a_shell_that_ends_within_the_grace_…` |
| m05, a shell that cannot be described taken for ended at the end of the grace | GW6 | 7, among them `a_shell_that_cannot_be_described_at_the_end_of_the_grace_is_killed` |
| m12, a kill asked after the collection of a shell that cannot be described | GW7, GW9 | 7, by the assertion of the support |
| m17, no look at once after the kill | GW7 | `a_shell_that_cannot_be_described_is_waited_for_until_the_grace_has_passed` |
| q01, a second read of the clock and a second look at the shell when the group cannot be told | GW2 | None: F8 (c) |
| q03, no line of the group in a stop that logged the line of the shell | GW12 | None: F8 (a) |
| q04, no line of the shell in a stop that logged the line of the group | GW12 | None: F8 (b) |
| r01, the group asked for a shell that cannot be described | GW2 (b) | 10 |
| r02, a member taken for an empty group | GW3 | 15 |
| r03, no line for a group that cannot be told | GE4 | `a_group_that_cannot_be_told_is_logged_once_in_a_stop` |
| r04, no line for a shell that cannot be described before the kill | GE4 | `a_shell_that_cannot_be_described_is_logged_once_in_a_stop` |
| r08, no kill of the group at the end of the grace of a running shell | GW6 | 15 |
| r12, a poll while the shell runs | GW4, GN3 | 15 |
| r14, the first look only after a wait | GW5 | 25 |
| r15, a stop request causes a look | GR1, GW5 | `a_second_request_during_the_wait_for_the_group_causes_no_look` |
| s01, a running shell taken for ended after the kill | GW7 | 3, among them the first test of development 3 |
| s02, the error of the collection after the kill swallowed | GW7 | `after_the_kill_a_collection_that_fails_ends_the_sequence` |
| s03, the error of the collection after the last kill swallowed | GW9 | 2 |
| s04, the error of the collection of a shell without a usable id swallowed | GW13 | None: F10 |

### 3. Anything the change broke

Nothing.

- The diff of development 3 adds two tests, one constant and a comment. It removes no line and changes no existing test.
- The earlier faults. I ran all 45 of reviews 1 and 2 again, not a part of them. 42 are caught: the sixteen and the four of review 1, the four of F5, and the eighteen neighbours of review 2. Not caught are fault 21 (the real look inverted, by design: XG4), n18 and n23 (F6). For every fault I compared the names of the failing tests with review 2: no test that failed then passes now. The numbers of failing tests, faults 1 to 20: 3, 19, 25, 25, 1, 17, 15, 3, 3, 1, 2, 1, 26, 9, 9, 9, 3, 1, 8, 51.
- Flakiness, the built unit test binary of the committed source, each run under an alarm, with `CARGO_PKG_NAME` set: all 120 tests 20 times with default threads, 10 times with one thread, 10 times with 64 threads; the 53 tests of `sequence::` 5 times in one thread; each of the two new tests alone 3 times. 51 runs, all green. No test failed and then passed.
- The product. `git diff --stat 42e2069 HEAD -- crates ':!crates/pero-wrapper/src/tests'` is empty, and so for the manifests, the lock file, `tests/acceptance`, `scripts`, `docs`, `clippy.toml`, `rust-toolchain.toml` and `.github`. The freeze holds: `git diff --exit-code 8a0b196eb6f1b3e646e70e53dbb267241f962fdc HEAD -- tests/acceptance/` exits 0. The ten points of review 1 stand as written, signal safety first.

### 4. What I ran

All on macOS, on the committed source unless a fault is named.

| What | Result |
| --- | --- |
| `scripts/check.sh`, once, under an alarm of 30 minutes | Green, exit 0, 40 s: 2418 tests passed, 0 failed, 0 ignored |
| Inside the check | `wrapper_grace_group` 5, `wrapper_run` 22, `wrapper_logs` 25, unit tests of `pero-wrapper` 120 (109 without `real::`): all passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Green, exit 0; `pero-wrapper` was checked again, no warning |
| `wrapper_grace_group`, the built binary under an alarm of 600 s, 5 times (4 with default threads, 1 with one thread) | 5 passed each time, 0.58 to 1.17 s |
| `wrapper_run`, 3 times | 22 passed each time, 1.42 to 1.44 s |
| `wrapper_logs`, 3 times | 25 passed each time, 2.22 to 2.31 s |
| The unit test binary for flakiness | 51 runs, all green (point 3) |
| The unit tests without `real::` on 65 trees with one fault each | 45 stored faults and 20 new ones: 57 caught, 8 not (fault 21 by design; q01, q03, q04 in F8; n18, n23 in F6; m01 in F9; s04 in F10) |
| The reference model on the two scenes of F5 and on the two scenes of F8 | Agreement with the tests of development 3; the traces of F8 |

The model was not run again over its 6 192 148 scripts: it compares the product files, and they are unchanged byte for byte since review 1.

A fault was never in `target/debug`: every tree with a fault was built into the scratch build folder `target/cr2-122/mut` only, which I used again so that no third build folder is left, and only the unit tests without `real::` ran on it (XG6). No acceptance target ran on a tree with a fault, and no fault touched an id, a target of a send, `signals.rs` or the gate. m12 asks for a send after the collection, which the gate refuses; it ran over the scripted shell only. Each fault was put back with `git checkout -- <file>`, and the tree was clean after each.

Leftovers. After the acceptance runs and at the end, `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_grace_group-`, `wrapper_run-` and `wrapper_logs-` found nothing. As in review 2, the `sleep 20` of the frozen command HOLDER of 121 lived for some seconds after `wrapper_logs` and ended by itself. I signalled nothing: no `kill`, `pkill` or `killall`, and no `rm`.

At the end: `git status --porcelain` and `git diff HEAD --stat` are empty before this file was added. After the last fault the scratch build folder was rebuilt from the committed source (109 passed), and `cargo build --workspace --locked` and `cargo test --workspace --locked --no-run` rebuilt `target/debug`; the full unit binary then passed 120 of 120.

### 5. The backlog in its final form

Every open P3 of the three reviews. None of them blocks.

| Finding | What | Whose |
| --- | --- | --- |
| F2 (review 1) | The text of GE4 says “before it sends”; the ruling of design review 1 and the test `the_line_of_the_grace_follows_the_signals_and_is_written_once` say “send, then log” | The designer |
| F4 (review 1) | For a shell without a usable id the line of the grace says that the group is killed, and nothing was sent (`sequence.rs` 255 to 257; GW13, GE4). As specified; the wording is untrue in this one case | The designer, with F2 |
| F6 (review 2) | Two `warn` lines that 120 brought are read by no test: “… was not sent …” (`shell.rs` 256; fault n18; GW14, 120 S11) and the line for a shell without a usable id in a stop (`sequence.rs` 203; fault n23; 120 K3) | A task on the tests of the wrapper |
| F9 (review 3) | No test stops a step with the longest grace (`sequence.rs` 188; fault m01; GW1, 120 S2) | The same task |
| F10 (review 3) | No test fails the collection of a shell without a usable id during a stop (`sequence.rs` 204; fault s04; GW13, 120 E6) | The same task |
| F11 (review 3) | No exact trace for the look of a shell without a usable id and for the tries of a collection that is not ready; and for the look whose group cannot be told, unless F8 is closed with whole traces (fault q01; GW2) | The same task |

One scene would close F6, F10’s neighbour and the second item of F11 together: a stop of a shell without a usable id that reads the whole trace. It is not asked of development 4.

## What I could not check

- Linux, in every respect. Nothing of this task has run there: not the look at the group over `/proc`, not the stop of a real step, not the unit tests, not the acceptance target. Only the lint for the Linux target was run. The first run is the GitHub check when the task is published.
- The acceptance targets against the seeded faults (XG6). That cases 1 and 2 hold fault 21 is reasoning.
- The failure path of `checked` with a real wrapper (TR2): no case failed.
- “Cannot tell” from a real system, for the shell or for the group: I know no way to stage it here without root.
- A wrapper on the system clock with a member that outlives its shell: every test uses the file clock.
- The lines of GE4 of a real wrapper are read by me in the output of the test binary, not asserted by a test: in the run of `wrapper_grace_group` with one thread the line of the grace stands once under each of cases 1, 3 and 4 and not under cases 2 and 5; every run with default threads has it three times; in `wrapper_run` and `wrapper_logs` it is the only `warn` line of a wrapper.

## For the integration tester

What the acceptance tables do not cover and real processes can show. The rules are those of section 6 of the specification (XG1 to XG11) and of section 6 of 120 (X1 to X11): send no signal yourself, not with `kill -0` either, and look only with `pgrep` or `ps -p`; a probe signals only through the product, and only a step that the probe started; start every test binary under a limit of ten minutes or more and never interrupt a running binary of `wrapper_grace_group`, `wrapper_run` or `wrapper_logs`; output to files, not through a pipe; after every run the six looks of XG8, and a process that is left is recorded with its id and its path and not signalled; a `pero wrapper` whose path is not in this worktree belongs to another session; nothing on a tree with a fault; no command as root. A probe under the test clock that fails must move the clock on its way out, as `checked` does (TR1 to TR4), or its wrapper never ends (XG7). The commands of a probe end by themselves within 30 seconds (XG5).

- The lines of GE4 of a real wrapper. Run `wrapper_grace_group` with `--test-threads=1` and the output in a file: the line of the grace stands once under cases 1, 3 and 4 and under no other case, with the time of the test clock and the step key and without the command. Read `wrapper_run` and `wrapper_logs` the same way: the line appears only where the grace passes, and no line “cannot see whether …” or “… was not sent …” appears anywhere.
- “Cannot tell”. I know no safe way to produce it with real processes, for the shell or for the group: on macOS it needs a process of another user, on Linux a `/proc` that cannot be read, and an unsettled group needs a storm of processes that would endanger a machine other sessions share. Do not force it. It is held by unit cases 16 to 18 and 23 to 26 and by the tests of the lines. If a Linux machine offers an unprivileged way that stays inside a namespace of its own, a probe is welcome; otherwise leave it and say so.
- A wrapper on the system clock, with no `PERO_TEST_CLOCK`, stopping a step like FINISH: the result should come within about a second after the child has ended, with nothing moved by a test, and for a child that outlives the grace at the end of the grace. No test covers the poll on a real clock. This is a probe, not a test for the repository: it waits for the result as an event, under a watchdog.
- The shape of 017 N6. A step whose member starts a child and ends in the same moment, stopped at that moment, many times: after each stop nothing of the step may be left (look with `pgrep` for a marker in the command, after the 30 seconds of XG5 at the latest). On macOS the look is exact (017 N5); on Linux the look can miss such a child and the last kill reaches it. The window itself cannot be staged; the probe shows only that nothing survives.
- The failure path of `checked` (TR2), only if all of this can be kept. The probe is a scratch target under `target/` that includes `support.rs` of `wrapper_grace_group` by path and changes no frozen file. It starts LINGER, lets the stop begin, and panics on purpose inside the checks while the child is still a member. It expects that `checked` lets the wrapper go and passes the panic on. It carries a second way out of its own: after `checked` has returned, it moves the clock of the sandbox by an hour at a time until `pero_platform::process_is_alive` of the wrapper says no, under a watchdog. Then the six looks of XG8. The commands of LINGER end by themselves after 23 seconds, so what can be left in the worst case is one idle `pero wrapper` on a clock that stands: recorded, not signalled. If one of these conditions cannot be kept, leave the path unrun and say so (GU3).
- A stopped command whose shell has short-lived children. No frozen case stops GATE, STEPS or PARTS (a loop of `sleep 0.1`). There the shell dies of the termination signal while a `sleep` may still be a member at the wrapper’s first look, and under a standing clock the wrapper then needs one move of `GROUP_POLL` before it ends. Worth a probe, because the tests of the engine and of the assembly will stop such commands: note how often the result comes without a further move of the clock.
- A grace of `0s` with a child that outlives the shell (unit case 15 only): the kill of the group follows at once and the child is gone.
- Cases 73 and 76 of `test-cases.md`: the three targets ten times each, and the run times by eye. Mine were 0.6, 1.4 and 2.2 seconds; a case that waits for a poll that never comes shows as a failure after 60 seconds, not as a slow pass. After `wrapper_logs` the `sleep 20` of HOLDER lives for up to 20 seconds; that is no leftover.
- On Linux, when a machine is at hand: everything above, and the time of one look on a machine with many processes (F5 of the design review).

## For the person

- Nothing of this task has run on Linux. The first run there is the check on GitHub at the publish.
- F2 and F4 wait for the designer: the text of GE4 against the ruling of design review 1, and the wording of the line of the grace for a shell without a usable id.
- This is the third round on tests alone; the product has not changed since development 1 and has no finding. F8 is a narrow gap, and by the limits of `CLAUDE.md` a P2 that is still open after round 5 becomes a task of its own. If you would rather take F8 to the backlog now, that is yours to decide, not mine.
- The scratch of the three reviews stays in the task worktree, ignored by git: `target/cr1-122/` (950 MB), `target/cr2-122/` (1.5 GB, nearly all of it the build folder `mut/`, which review 3 used again) and `target/cr3-122/` (3 MB: outputs, and under `faults/` the diff of every fault of this round with its output). In this review I added two tests to my scratch model, `target/cr1-122/model/src/model.rs`. It all goes with the worktree, or with `cargo clean`. I deleted nothing.
