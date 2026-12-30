Verdict: approved

# Code review 4 of 122-wrapper-grace-group

Reviewed: the branch `task/122-wrapper-grace-group` at `4f55cbe` (development 4), as `git diff b2ea6ba 4f55cbe` on top of what reviews 1 to 3 read: `crates/pero-wrapper/src/tests/sequence.rs` (+172, appended at its end, no line removed) and the section “Development 4” of `notes.md`. Everything was run on macOS; nothing was run on Linux.

In short. F8 of review 3 is closed, as the developer reports, and the first item of F11 with it. No finding of the levels P0, P1 or P2 is open. The product code is byte for byte that of `42e2069`, which reviews 1 to 3 read in full and found without a finding. This round did what review 3 said it would do and nothing else: the 65 stored faults again, the two new tests against the reference model and the specification, the check. No new fault was seeded.

This file is written so that the integration step needs only it and the specification: the backlog and the section for the integration tester are repeated here in their final form.

## The findings of the four reviews

| Finding | Level | State |
| --- | --- | --- |
| F1 (review 1), the log lines of GE4 and the reads of the clock seen by no test | P2 | Closed in review 2 |
| F3 (review 1), a spinning fault | P3 | Closed in review 2 |
| F5 (review 2), the wait after the kill of GW6 seen only through the signals | P2 | Closed in review 3 |
| F7 (review 2), the one logger of the test binary | P3 | Closed in review 3 |
| F8 (review 3), the two lines of “cannot tell” counted apart by no test | P2 | Closed in this review. Point 1 below |
| F2, F4 (review 1), F6 (review 2), F9, F10, F11 (review 3) | P3 | Open, backlog. The list is below |

## Findings

None in this round. Nothing of the levels P0, P1 or P2 is open.

## What this round checked

### 1. F8 is closed

The developer added two unit tests, one for each scene of review 3, and a helper for the first moment of a stop. Seeded alone, with my stored diffs, each fault fails exactly the test the developer names, of 111 unit tests without `real::`:

| Fault | Tests that fail |
| --- | --- |
| q03, no line of the group in a stop that logged the line of the shell | `the_line_of_the_group_is_written_in_a_stop_that_logged_the_line_of_the_shell`, at the look of T0 + 61 s, where the line of the group is missing |
| q04, no line of the shell in a stop that logged the line of the group | `the_line_of_the_shell_is_written_in_a_stop_that_logged_the_line_of_the_group`, at the look of T0 + 62 s, where the line of the shell is missing |
| q01, a second read of the clock and a second look at the shell when the group cannot be told | Both. The developer did not seed it; the tests read whole traces, so it is caught all the same |

The expected values against the model and the specification. I ran my reference model, written from the specification alone, on the two scenes again; its output is the same as in review 3 (`target/cr4-122/model-scenes.txt`), and the two tests expect it event for event:

- The shell first (`crates/pero-wrapper/src/tests/sequence.rs` 2120): `EndsOn::Terminate`, `Look::FailsBefore(T0 + 61 s)`, `Group::CannotTell(unsettled)`. The stop begins with the read of the clock and the termination signal (GW1). The first look is the look at the shell, its line, the clock, a sleep to T0 + 61 s: a shell that cannot be described is polled and its group is not asked (GW2, GW4, GW12). At T0 + 61 s the shell is seen as ended, the group is asked, cannot be told, and its line is written although the line of the shell was written before: this is the clause of GW12 that had no test. At T0 + 62 s the same look writes no line (GE4: at most once in a stop). At T0 + 70 s the grace has passed for an ended shell: the kill of the group, then the line of the grace, the collection, the read of the clock for `ended_at` (GW6, GW8, GE2; send, then log, as design review 1 ruled). Two records, `exit` signaled 15, `ended_at` T0 + 70 s.
- The group first (2195): `Look::FailsFrom(T0 + 62 s)`, the same group. The first look writes the line of the group; the look of T0 + 61 s writes nothing; at T0 + 62 s the shell cannot be described, its line is written although the line of the group was written before, and the group is not asked. At T0 + 70 s the shell counts as not ended: the kill of the group, the kill of the shell, the line of the grace, the look at once after the kill, the collection, the read of the clock (GW6, GW7, GW10 list 3). Three records, `exit` signaled 15, `ended_at` T0 + 70 s.

The helper `assert_first_looks` (2106) holds the first look exactly, with its line, and every further look of the same moment exactly, without a line; it does not hold how many looks that moment takes. That is how review 3 wrote the scenes, and it is how `assert_looks` of development 2 reads a first moment. The number of looks at the first moment is not left open by it: a wrapper that spins fails on the bound of the scripted shell (F3).

Nothing in the two tests was fitted to the code: the values are those of the specification, and the developer reports that the code gave them at the first run.

The tests keep the rules: the scripted shell over the id 2147483647 (XG3), the manual clock, no real process, no real time, the trace of development 2. Both pass alone and with the others (point 4).

### 2. The 65 stored faults

All 65 faults of the three reviews, seeded again one at a time with `git apply` of the stored diff (`target/cr3-122/faults/<name>/fault.diff`); the applied diff was compared with the stored one each time and was the same. Each tree was built into the scratch build folder only and run only as the unit test binary without `real::`, under an alarm of 120 seconds; no run reached its limit. Outputs are under `target/cr4-122/faults/<name>/`.

- 60 are caught, 5 are not.
- Caught now and not in review 3: q01, q03, q04.
- Not caught: f21 (the answer of the real look inverted: by design, since XG4 keeps the real look out of the unit tests; that acceptance cases 1 and 2 fail with it is reasoning, because no acceptance target runs on a tree with a fault), n18 and n23 (F6), m01 (F9), s04 (F10). All five are by design or in the backlog; none is new.
- Nothing that was caught passes now. For every fault I compared the names of the failing tests with those of review 3 on `b675f35`: no test that failed then passes now.

The numbers are the unit tests that fail, of 109 in review 3 and of 111 now.

| Fault | What it does | Review 3 | Now | Result |
| --- | --- | --- | --- | --- |
| f01 | clock read first | 3 | 5 | Caught |
| f02 | group look before shell look | 19 | 21 | Caught |
| f03 | no poll | 25 | 27 | Caught |
| f04 | poll of two seconds | 25 | 27 | Caught |
| f05 | poll not capped by the grace | 1 | 1 | Caught |
| f06 | no last kill for an empty group | 17 | 17 | Caught |
| f07 | no kill of the shell itself | 15 | 16 | Caught |
| f08 | cannot tell taken as empty | 3 | 5 | Caught |
| f09 | cannot tell waits without the clock | 3 | 5 | Caught |
| f10 | log before the send | 1 | 3 | Caught |
| f11 | second request restarts the grace | 2 | 2 | Caught |
| f12 | grace tried before the empty group | 1 | 1 | Caught |
| f13 | grace end not enough | 26 | 28 | Caught |
| f14 | ended shell killed as a running one | 9 | 10 | Caught |
| f15 | no poll for a shell that cannot be described | 9 | 11 | Caught |
| f16 | group asked after the kill | 9 | 9 | Caught |
| f17 | every error of a look logged | 3 | 5 | Caught |
| f18 | shell without an id not collected in the wait | 1 | 1 | Caught |
| f19 | no collection after the kill when the shell cannot be described | 8 | 9 | Caught |
| f20 | group asked outside a stop | 51 | 53 | Caught |
| f21 | answer of the real look inverted | 0 | 0 | Not caught |
| m01 | a grace that overflows ends at once | 0 | 0 | Not caught |
| m02 | the wait does not hear the end of a child | 7 | 7 | Caught |
| m05 | a shell that cannot be described taken for ended at the end of the grace | 7 | 8 | Caught |
| m12 | a kill asked after the collection of a shell that cannot be described | 7 | 8 | Caught |
| m17 | no look at once after the kill | 1 | 2 | Caught |
| n01 | second line of the grace after the kill of a running shell | 2 | 2 | Caught |
| n02 | line of the grace for an empty group | 2 | 2 | Caught |
| n03 | clock read between the look and the last kill | 1 | 1 | Caught |
| n04 | clock read between the last kill and the collection | 3 | 4 | Caught |
| n05 | clock read after the kill while the shell runs | 1 | 1 | Caught |
| n06 | clock read after the kill when the shell cannot be described | 1 | 2 | Caught |
| n07 | no line of the grace for an ended shell | 2 | 3 | Caught |
| n08 | no line of the grace for a running shell | 3 | 4 | Caught |
| n09 | group line without the source of the error | 1 | 1 | Caught |
| n10 | clock read after the termination signal | 1 | 3 | Caught |
| n11 | line before the two kills of a running shell | 1 | 2 | Caught |
| n12 | line before the last kill of an ended shell | 1 | 2 | Caught |
| n13 | every error of the look at the shell logged | 2 | 4 | Caught |
| n14 | every error of the look at the group logged | 1 | 3 | Caught |
| n15 | clock read twice at a look | 2 | 4 | Caught |
| n16 | look at the shell between the last kill and the collection | 3 | 4 | Caught |
| n17 | line of the grace at the level info | 4 | 6 | Caught |
| n18 | no line for a signal that was not sent | 0 | 0 | Not caught |
| n19 | poll on the clock after the kill | 7 | 7 | Caught |
| n20 | wait after the kill given up by the clock | 1 | 1 | Caught |
| n21 | shell without an id polled every second | 1 | 1 | Caught |
| n22 | first error of the shell look after the kill not logged | 1 | 1 | Caught |
| n23 | shell without an id not logged | 0 | 0 | Not caught |
| n24 | last kill sent again at every try of the collection | 2 | 2 | Caught |
| q01 | a second read of the clock and a second look at the shell when the group cannot be told | 0 | 2 | Caught now |
| q03 | no line of the group in a stop that logged the line of the shell | 0 | 1 | Caught now |
| q04 | no line of the shell in a stop that logged the line of the group | 0 | 1 | Caught now |
| r01 | group asked for a shell that cannot be described | 10 | 12 | Caught |
| r02 | a member taken for an empty group | 15 | 15 | Caught |
| r03 | no line for a group that cannot be told | 1 | 3 | Caught |
| r04 | no line for a shell that cannot be described before the kill | 1 | 3 | Caught |
| r08 | no kill of the group at the end of the grace of a running shell | 15 | 16 | Caught |
| r12 | poll while the shell runs | 15 | 15 | Caught |
| r14 | first look only after a wait | 25 | 27 | Caught |
| r15 | a stop request causes a look | 1 | 1 | Caught |
| s01 | a running shell taken for ended after the kill | 3 | 3 | Caught |
| s02 | error of the collection after the kill swallowed | 1 | 1 | Caught |
| s03 | error of the collection after the last kill swallowed | 2 | 2 | Caught |
| s04 | error of the collection of a shell without an id swallowed | 0 | 0 | Not caught |

No fault was seeded into an id, a target of a send, `signals.rs` or the gate, and none into a test. A fault was never in `target/debug`. Each was put back with `git checkout -- <file>`, and the tree was clean after each.

### 3. The product is that of `42e2069`

By my own diffs at `4f55cbe`:

- `git diff --stat 42e2069 HEAD -- crates ':!crates/pero-wrapper/src/tests'` is empty: no product line has changed since development 1. So the rulings of review 1 stand as written, signal safety first: every send goes to the step’s own group or shell while the shell is held uncollected, and nothing is sent or asked after the collection.
- The same diff is empty for the manifests, the lock file, `tests`, `scripts`, `docs`, `clippy.toml`, `rust-toolchain.toml`, `.github`, `.claude` and `CLAUDE.md`.
- The freeze holds: `git diff --exit-code 8a0b196eb6f1b3e646e70e53dbb267241f962fdc HEAD -- tests/acceptance/` exits 0, and against main the branch touches only the six files of `tests/acceptance/tests/wrapper_grace_group/`.
- `git diff b2ea6ba 4f55cbe -- crates` removes no line.

The model was not run again over its 6 192 148 scripts: it compares the product files, and they are unchanged.

### 4. What I ran

All on macOS, on the committed source unless a fault is named.

| What | Result |
| --- | --- |
| `scripts/check.sh`, once, under an alarm of 30 minutes | Green, exit 0, 25 s: 2420 tests passed, 0 failed, 0 ignored |
| Inside the check | `wrapper_grace_group` 5, `wrapper_run` 22, `wrapper_logs` 25, unit tests of `pero-wrapper` 122 (111 without `real::`): all passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Green, exit 0, twice. The first run found every crate already checked on this source; the second, after the faults had been put back, checked `pero-wrapper`, `pero-acceptance` and `pero` anew: no warning |
| `wrapper_grace_group`, the built binary under an alarm of 600 s, 5 times (4 with default threads, 1 with one thread) | 5 passed each time, 0.62 to 1.13 s |
| `wrapper_run`, 3 times | 22 passed each time, 1.48 to 1.69 s |
| `wrapper_logs`, 3 times | 25 passed each time, 2.25 to 2.44 s |
| The unit test binary for flakiness, with `CARGO_PKG_NAME` set, each run under an alarm | 29 runs, all green: all 122 tests 10 times with default threads, 5 times with one thread, 5 times with 64 threads; the 55 tests of `sequence::` 3 times in one thread; each of the two new tests alone 3 times |
| The unit tests without `real::` on 65 trees with one fault each | 60 caught, 5 not (point 2) |
| The reference model on the two scenes of F8 | The output of review 3 again; the tests expect it |

No test failed and then passed: nothing is flaky.

The lines of GE4 of real wrappers, read in the output of the acceptance runs, not asserted by a test: in the run of `wrapper_grace_group` with one thread the line of the grace stands once under each of cases 1, 3 and 4 and not under cases 2 and 5; every run has it three times. In `wrapper_run` it stands five times in each run and in `wrapper_logs` once, and it is the only `warn` line of a wrapper there. No line “cannot see whether …” and no line “… was not sent …” appears in any of the eleven runs.

Leftovers. After the acceptance runs the six looks of XG8 found nothing. Right after `wrapper_logs` three pairs of `/bin/sh -c echo before; (sleep 20; echo late) & echo done` and `sleep 20` were alive: the frozen command HOLDER of 121, which ends by itself. At the later looks and at the end nothing was left. I signalled nothing: no `kill`, `pkill` or `killall`, and no `rm`.

At the end: `git status --porcelain` and `git diff HEAD --stat` are empty before this file was added. After the last fault the scratch build folder was rebuilt from the committed source (111 passed without `real::`), and `cargo build --workspace --locked` and `cargo test --workspace --locked --no-run` rebuilt `target/debug`; the full unit binary then passed 122 of 122 in each of its 20 full runs.

## The backlog in its final form

Every open P3 of the four reviews. None blocks. The first item of F11, the look whose group cannot be told, closed with F8 and is not in the list any more.

| Finding | What | Whose |
| --- | --- | --- |
| F2 (review 1) | The text of GE4 says “before it sends”; the ruling of design review 1 and the test `the_line_of_the_grace_follows_the_signals_and_is_written_once` say “send, then log”. The code follows the ruling | The designer |
| F4 (review 1) | For a shell without a usable id the line of the grace says that the group is killed, and nothing was sent (`crates/pero-wrapper/src/sequence.rs` 255 to 257; GW13, GE4). As specified; the wording is untrue in this one case | The designer, with F2 |
| F6 (review 2) | Two `warn` lines that 120 brought are read by no test: “… was not sent …” (`crates/pero-wrapper/src/shell.rs` 256; fault n18; GW14, 120 S11) and the line for a shell without a usable id in a stop (`sequence.rs` 203; fault n23; 120 K3) | A task on the tests of the wrapper |
| F9 (review 3) | No test stops a step with the longest grace (`sequence.rs` 188, a line unchanged from main; fault m01; GW1, 120 S2) | The same task |
| F10 (review 3) | No test fails the collection of a shell without a usable id during a stop (`sequence.rs` 204, a line that came with 120; fault s04; GW13, 120 E6) | The same task |
| F11 (review 3) | No exact trace for the look of a shell without a usable id (`crates/pero-wrapper/src/tests/sequence.rs` 1057) and for the tries of a collection that is not ready (878, 1416): a read of the clock or a look whose answer is dropped passes there (GW2, GW13) | The same task |

One scene would close F6, for n18 and for n23, and the first item of F11 together: a stop of a shell without a usable id that reads the whole trace with its lines.

## What I could not check

- Linux, in every respect. Nothing of this task has run there: not the look at the group over `/proc`, not the stop of a real step, not the unit tests, not the acceptance target. Only the lint for the Linux target was run. The first run is the GitHub check when the task is published.
- The acceptance targets against the seeded faults (XG6). That cases 1 and 2 hold fault 21 is reasoning.
- The failure path of `checked` with a real wrapper (TR2): no case has failed in any run of the four reviews.
- “Cannot tell” from a real system, for the shell or for the group: I know no way to stage it here without root.
- A wrapper on the system clock with a member that outlives its shell: every test uses the file clock.
- The lines of GE4 of a real wrapper are read by me in the output of the test binaries and asserted by no acceptance test.

## For the integration tester

### What you get

- The branch at the commit of this review; its code is that of `4f55cbe`. On macOS the check is green with 2420 tests: `wrapper_grace_group` 5, `wrapper_run` 22, `wrapper_logs` 25, the unit tests of `pero-wrapper` 122. The lint for the Linux target is green.
- The built test binaries lie under `target/debug/build/<package>/<hash>/out/`; `cargo test --workspace --locked --no-run` prints their paths. A direct start of the unit test binary of `pero-wrapper` needs `CARGO_PKG_NAME=pero-wrapper` in its environment, because one test of 120 asserts it.
- Cases 70 to 76 of `test-cases.md` are the plan. What follows is what the acceptance tables do not cover.

### The safety rules

They are section 6 of the specification (XG1 to XG11) and section 6 of 120 (X1 to X11). In short:

1. Send no signal yourself, from a shell or from code: no `kill`, `pkill` or `killall`, not `kill -0` either. Look only with `pgrep` and `ps -p`. A probe asks the product to stop a step that the probe started itself, through the timeout or through `Stopper::request_stop`, and signals nothing else (XG2).
2. Start every test binary and every probe under a limit of ten minutes or more, and never interrupt a running binary of `wrapper_grace_group`, `wrapper_run` or `wrapper_logs` (XG7): a wrapper under a test clock that stands never ends by itself, and the watchdogs of the tests end a failing test long before the limit.
3. Output goes to files, not through a pipe (XG9). Scratch goes under `target/`, never into the source tree. No `rm`.
4. After every run, and again 30 seconds later, the six looks of XG8: `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_grace_group-`, `wrapper_run-` and `wrapper_logs-`. A process that is left is recorded with its id and its command line and is not signalled, and no run is repeated before its cause is written down. A `pero wrapper` whose path is not in this worktree belongs to another session. After `wrapper_logs` the `sleep 20` of its command HOLDER lives for up to 20 seconds; that is no leftover.
5. Nothing with real processes on a tree that holds a fault or unfinished code (XG6). On such a tree only `cargo test -p pero-wrapper --lib -- --skip real::` and `--test wrapper_logs_pure` may run.
6. The command of a probe step ends by itself within 30 seconds whatever the wrapper does, has no loop without a bound and contains no `kill` (XG5).
7. A probe under the test clock that fails must move the clock on its way out, as `checked` does (TR1 to TR4), or its wrapper never ends (XG7). It moves the clock and never signals.
8. A probe looks at the processes of its step only by reading: `pero_platform::process_start` and `process_is_alive` for ids that its own command wrote into its own folder (XG10).
9. No command as root. The machine is shared and under load: read a slow run as slow, not as hung.

### What to probe with real processes

- **The lines of GE4 of a real wrapper.** Run `wrapper_grace_group` with `--test-threads=1` and the output in a file: the line “the grace of the step s has passed: its process group is killed” stands once under each of cases 1, 3 and 4 and under no other case, with the time of the test clock and the step key and without the command. Read `wrapper_run` and `wrapper_logs` the same way: the line appears only where a grace passes, and no line “cannot see whether …” or “… was not sent …” appears anywhere.
- **“Cannot tell”.** I know no safe way to produce it with real processes, for the shell or for the group: on macOS it needs a process of another user, on Linux a `/proc` that cannot be read, and an unsettled group needs a storm of processes that would endanger a machine that other sessions share. Do not force it. It is held by unit cases 16 to 18 and 23 to 26 and by the tests of the lines, the two of development 4 among them. If a Linux machine offers an unprivileged way that stays inside a namespace of its own, a probe is welcome; otherwise leave it and say “not run”.
- **A wrapper on the system clock**, with no `PERO_TEST_CLOCK`, stopping a step like FINISH: the result should come within about a second after the child has ended, with nothing moved by a test, and for a child that outlives the grace at the end of the grace. No test covers the poll on a real clock. This is a probe, not a test for the repository: it waits for the result as an event, under a watchdog, and asserts no duration.
- **The shape of 017 N6.** A step whose member starts a child and ends in the same moment, stopped at that moment, many times: after each stop nothing of the step may be left (look with `pgrep` for a marker in the command, after the 30 seconds of rule 6 at the latest). On macOS the look is exact (017 N5); on Linux the look can miss such a child, and the last kill reaches it. The window itself cannot be staged; the probe shows only that nothing survives.
- **The failure path of `checked` (TR2)**, only if all of this can be kept. The probe is a scratch target under `target/` that includes `support.rs` of `wrapper_grace_group` by path and changes no frozen file. It starts LINGER, lets the stop begin, and panics on purpose inside the checks while the child is still a member. It expects that `checked` lets the wrapper go and passes the panic on. It carries a second way out of its own: after `checked` has returned, it moves the clock of the sandbox by an hour at a time until `pero_platform::process_is_alive` of the wrapper says no, under a watchdog. Then the six looks. The commands of LINGER end by themselves after 23 seconds, so what can be left in the worst case is one idle `pero wrapper` on a clock that stands: recorded, not signalled. If one of these conditions cannot be kept, leave the path unrun and say so (GU3).
- **A stopped command whose shell has short-lived children.** No frozen case stops GATE, STEPS or PARTS (a loop of `sleep 0.1`). There the shell dies of the termination signal while a `sleep` may still be a member at the wrapper’s first look, and under a clock that stands the wrapper then needs one move of `GROUP_POLL` before it ends. Worth a probe, because the tests of the engine and of the assembly will stop such commands: note how often the result comes without a further move of the clock.
- **A grace of `0s` with a child that outlives the shell** (unit case 15 only): the kill of the group follows at once and the child is gone.
- **Cases 72, 73 and 76 of `test-cases.md`**: the three targets ten times each, and the run times by eye. Mine were 0.6, 1.5 and 2.3 seconds. A case that waits for a poll that never comes shows as a failure on its watchdog after 60 seconds, not as a slow pass.
- **Linux**, when a machine is at hand: everything above, and the time of one look at the group on a machine with many processes (design review F5; on macOS 017 measured 26 to 106 µs).

## For the person

- Nothing of this task has run on Linux. The first run there is the check on GitHub at the publish.
- F2 and F4 wait for the designer: the text of GE4 against the ruling of design review 1, and the wording of the line of the grace for a shell without a usable id. F6, F9, F10 and F11 are one small task on the tests of the wrapper.
- The scratch of the four reviews stays in the task worktree, ignored by git: `target/cr1-122/` (950 MB: the reference model and the outputs of review 1), `target/cr2-122/` (2.2 GB, nearly all of it the build folder `mut/` that every fault of reviews 2 to 4 was built into), `target/cr3-122/` (3 MB: the 65 fault diffs with their outputs on `b675f35`) and `target/cr4-122/` (3 MB: the outputs of this round). It all goes with the worktree, or with `cargo clean`. I deleted nothing.
