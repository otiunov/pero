Verdict: approved

# 140-access: code review 2

Reviewed: the commits eaef293 (“Add unit tests for the refusals of admit and bound the held lookup of the unit tests”) and e4c71e0 (the notes) on top of code review 1 (caea138), as `git diff caea138 HEAD`, and the branch as `git diff origin/main...HEAD`. Main is 3423232 and the branch holds it.

Both P2 findings of code review 1 are closed, each confirmed by applying its faults again. No finding of level P0, P1 or P2 is open. Two new findings of level P3, both on the unit tests of `local.rs`, for the backlog; F3, F4 and F6 of code review 1 stay where they were.

## The findings of code review 1

| Finding | Level | State |
| --- | --- | --- |
| F1 | P2 | Closed: four unit tests in `command.rs`; each of the four mutants fails by a unit test now |
| F2 | P2 | Closed: the held lookup of the unit tests has the watchdog; with each of the three faults the unit test binary ends red by itself in about 60 s |
| F3 | P3 | Open, left as it is by the developer; N10 allows it. Backlog |
| F4 | P3 | With the person, as a question on the board. Iteration 2 adds the second `recv_timeout(WATCHDOG)` that F2 asked for, in the same test module; nothing new shows, and it is not raised again |
| F5 | P3 | Closed: `local::tests::a_user_id_below_the_one_of_the_daemon_is_no_owner`; the mutant `L17` fails it (11 passed, 1 failed) |
| F6 | P3 | Open: a note for 300 or for the proposed 141, not the developer's |
| F7 | P3 | Closed: `local::tests::an_answer_that_ran_out_during_a_lookup_is_dropped_when_that_lookup_is_kept`; the mutant `L42` fails it (11 passed, 1 failed) |

### F1, closed

The four tests hold every row of the table of F1, with the map SAMPLE of the test cases, `Identity::new("alice", ["eng"])` and `run_start` for the workflow `nightly`; the expected values agree with D2 to D5, Z1 and Z2 and with section 7 of the specification. The mutants were applied again with the text of code review 1 (`target/cr1-140/mutate.py`), one at a time, the unit tests were built, and the built test binary was run under an alarm:

| Mutant | Unit tests | Tests that fail |
| --- | --- | --- |
| `C19` | 9 passed, 3 failed | `the_needed_level_in_another_space_does_not_show_a_space` (its message shows `alice` admitted in `system` with the scope of `alice-dev` and `team`, each with `member`), `an_owner_is_refused_a_space_that_does_not_exist`, `a_refusal_of_the_check_is_passed_on_after_one_call` (two recorded calls, not one) |
| `C21` | 10 passed, 2 failed | `the_needed_level_in_another_space_does_not_raise_a_level`, `a_refusal_of_the_check_is_passed_on_after_one_call` |
| `C20` | 11 passed, 1 failed | `an_owner_is_refused_a_space_that_does_not_exist` |
| `C22` | 11 passed, 1 failed | `an_owner_is_refused_a_space_that_does_not_exist` |

The numbers are those the developer reported. Three more changes of `admit`, written for this review, show that the fourth test is not empty: the space of `NotVisible` taken from the request and not from the check (`C26`), the needed level of `Forbidden` taken from the command and not from the check (`C27`), and a second call of the check, without a space, before the real one (`C28`). Each fails `a_refusal_of_the_check_is_passed_on_after_one_call` and no other test (11 passed, 1 failed).

### F2, closed

`Everybody::user_by_uid` waits for its release with `recv_timeout(WATCHDOG)`, 60 seconds, goes on for a message and for a sending end that is gone, and panics when the time runs out. The three faults were applied again with the text of code review 1; the built unit test binary was started directly under an alarm of 300 s, and no run reached it:

| Fault | Ended by itself after | Result | Left behind |
| --- | --- | --- | --- |
| `L24`, the lookup on the thread that called `authenticate` | 60.5 s | Exit code 101; 8 passed, 4 failed: the four tests that hold a lookup, each on its own thread with “the held lookup of the user id … was not let through in 60s” | Nothing |
| `L36`, two lookups for one call | 60.4 s | Exit code 101; 7 passed, 5 failed: the four, and `case_56_the_number_of_kept_answers` at once (24 lookups, not 12) | Nothing |
| `L45`, a second lookup after 5 seconds of the clock, awaited without a limit | 60.5 s | Exit code 101; 8 passed, 4 failed: the F17 test at once, on `pending_sleeps()` (1, not 0), and the three other tests that hold a lookup through the watchdog | Nothing |

After each run `pgrep -fl 'pero_access-'`, narrowed to this worktree, found no process, and the file was put back with `git checkout --`.

The watchdog itself:

- **A passing test never waits for it.** In every test a held lookup is let through by a message, or by the sending end that the body drops, before the body ends; the second lookup of `case_56_an_answer_that_is_old_when_it_is_kept_is_kept_and_not_used` meets a sending end that is gone. The built unit test binary of the committed source was run 40 times in a row: 40 of 40 with 12 passed, the longest run 0.020 s.
- **No result of the right code depends on it.** It is read only when a lookup is neither let through nor left behind, which the right code never does.
- **A test that fails while it holds a lookup does not wait for it.** `release` is a local of each test body, declared after the runtime exists, so the unwinding drops it before the runtime waits for its blocking threads. In the run with `L45` the F17 test fails while its lookup is held, and its `FAILED` line comes before the test runner reports any test as running for over 60 seconds.
- **A panic of the watchdog on the lookup thread fails its test.** Tokio turns it into the join error, `look_up` into `LookupStopped`, and the tests fail on “the user id 1001 has no identity: the lookup of the user id 1001 did not finish”; for the owner, N8 turns it into `uid:501`, and `an_owner_waits_for_its_lookup_too` fails on the comparison with `user501`. The message of the watchdog stands in the output of the failing test, from the thread `tokio-rt-worker`. With `L24` the panic is on the thread of the test itself. One case in which it is swallowed is F8 below.

## Findings

### P3, for the backlog

**F8. `an_owner_waits_for_its_lookup_too` passes after a full watchdog when the code makes a second lookup and throws its answer away.**
`crates/pero-access/src/local.rs`, lines 373 to 401 (the test), and the comments at lines 175 to 178 and 227 to 233; `CLAUDE.md`, “Tests and time” (“with a watchdog that only ends a failing test”); specification N2 (“A call of `authenticate` makes at most one lookup”).
It is the one test with a held lookup that does not count the lookups. Tried with a fault of this review, `L46`: `authenticate` makes a second lookup after the first and drops its result (`let _ = self.look_up(uid).await;`). The second lookup waits at the gate for 60 seconds and panics, the changed code swallows the panic, and the test passes: run alone it ends with “has been running for over 60 seconds”, then `ok`, exit code 0, after 60.4 s. So the sentence of the comment, “Such a lookup panics, so the call that waits for it gets no answer of the user database and its test fails”, does not hold for this test, and here a passing test waits for the watchdog. The whole binary is still red for `L46`, in 60.5 s, through the four other tests that count their lookups (8 passed, 4 failed), so nothing gets through; and the right code never waits. One line closes it: `assert_eq!(users.calls.load(Ordering::SeqCst), 1);` at the end of the test, as the F17 test has it.

**F9. The held lookup of the unit tests keeps the lock of the gate while it waits, and its panic poisons it.**
`crates/pero-access/src/local.rs`, lines 222 to 240; `test-cases.md`, “Conventions for the tests” (“While a lookup waits at the gate or panics, it holds no lock that another lookup or the test needs”), a rule that is written for the support of the frozen tests and that the unit tests do not follow; specification N14 and section 9.
`Users` of the frozen tests copies the gate out of its lock; `Everybody` waits and panics inside `if let Ok(gate) = self.gate.lock()`. Two probes, appended to the test module and taken back:
- Two calls, for the user ids 1001 and 1002, with the gate closed: two lookups are counted, one start is reported, the second is not reported within 2 seconds and comes only after the first lookup was let through. So `Everybody` cannot hold two lookups at once, and the watchdog of a second lookup starts only when the first is through: the two waits add up.
- A lookup that the watchdog ended: `users.gate.is_poisoned()` is true, and the next call of the same test returns `user1002` through the closed gate, not held and not reported.

No result of today depends on it: a test whose lookup the watchdog ended fails on that lookup (but see F8), and the two faults that have two lookups in flight, `L45` and `L47` (a second lookup that nobody waits for, started before the one of the call), end red in 60.5 s. By reading, and not seen in a run: for `L47` the owner test of F8 fails only when the lookup that nobody waits for reaches the gate first. A later unit test with two lookups in flight would meet both effects; cloning the two ends out of the lock before the wait, as `Users` does, removes them.

### Carried over, P3

F3 (an older lookup that returns late takes the place of a newer kept answer), F4 (with the person) and F6 (the failed lookup of an owner leaves no trace) are unchanged; see `code-review-1.md`.

## What was checked

- **No product code changed in iteration 2.** `git diff --stat caea138 HEAD` names `crates/pero-access/src/command.rs`, `crates/pero-access/src/local.rs` and `tasks/140-access/notes.md` only. `command.rs` at HEAD begins with the whole file of caea138 and adds one `#[cfg(test)]` module behind it; in `local.rs` the text before `#[cfg(test)]` is the same at both commits; the five other source files are the same byte for byte. `Cargo.lock`, `crates/pero-access/Cargo.toml`, `docs/` and `tests/` are untouched since caea138. The seven source files were read once more, and nothing new was found in the product code.
- **The four tests of `command.rs` against the specification.** `sample()` is SAMPLE of `test-cases.md`, grant for grant. `alice` in `system`, `empty` and `nowhere`: `NotVisible` with the space of the request (D3, Z1). `alice` in `prod`: `Forbidden` with `run_start`, `prod`, `reader`, `member` (D4, Z2). An owner in `nowhere`: `NotVisible` (section 7, “A space that does not exist”). The recording authorizer: the refusal of the check is passed on with its own space and levels, which differ from those of the request, and the one recorded call is `(alice, Some(team), member)` (D2, D5). No expectation contradicts the specification, and every test fails for at least one of the mutants above.
- **The two new tests of `local.rs`.** F7: an answer of T0, a lookup of another user id that starts at T0 + 30 s and is held until T0 + 60 s; at that time the first answer is 60 s old and not usable (N9), so one answer is kept (N12). F5: with the daemon’s user id 501, the user ids 1, 500 and 502 are no owners and 0 and 501 are (N1, N3, N4); `Identity` compares the owner mark (I2), and the test reads `is_owner()` as well.
- **Real time and the machine.** The new tests move a `ManualClock`, read no time, sleep nowhere, open no file and no socket, and look no user up in the system. The only waits on real time are the two `recv_timeout(WATCHDOG)`.
- **The rules of `CLAUDE.md` in the new code.** `#[tokio::test(flavor = "local")]`; `panic!` and no `unwrap`, `expect`, `todo!` or `unreachable!`; no printing; English. The search of test case 61 over `crates/pero-access/src` prints no line.
- **The freeze.** `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/` prints nothing and ends with 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists 14 files: `M tests/acceptance/Cargo.toml` and the thirteen added files of `tests/acceptance/tests/access/`. The branch touches only paths of section 13 of the specification; `Cargo.lock` differs from main by the line `"pero-access",` and the list of the four dependencies.

## The runs

All on macOS, each under a time limit, the output in `target/cr2-140/`.

- `scripts/check.sh`, twice. On the tree as it came: exit code 0, “all checks passed”, 45 result lines, 1 557 tests passed, none failed, none ignored; this run took 11 s and was answered from the cache of the developer’s build. After the last mutant, with every file back: the same result, and the log has `Checking pero-access` and `Checking pero-acceptance` in the linter step and `Compiling pero-access` and `Compiling pero-acceptance` in the build and the tests, so the change itself was compiled, linted and run.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, twice: exit code 0 both times; the second run prints `Checking pero-access` and `Checking pero-acceptance`.
- `cargo test -p pero-access --locked`: 12 passed. `cargo test -p pero-acceptance --test access --locked`: 56 passed.
- The built unit test binary of the committed source, 40 times: 40 of 40 with 12 passed, the longest run 0.020 s.
- 14 mutants and the baseline, unit tests only, each built and then run as the built binary under an alarm of 300 s: `C19`, `C20`, `C21`, `C22`, `L17`, `L24`, `L36`, `L42`, `L45` of code review 1, and `C26`, `C27`, `C28`, `L46`, `L47` of this review. The baseline: 12 of 12. Every mutant ends red by itself; the five that hold a lookup end after 60.4 to 60.5 s. `L46` once more with the owner test alone: F8.
- Two probe tests of the gate: F9.

Not run: the acceptance target under the mutants (code review 1 has those results, and neither the frozen tests nor the product code changed); a new full mutation pass; the twenty runs of test case 63; anything on Linux, where the check of the pull request is the first run, as code review 1 says.

## Left behind

- The tree is clean apart from this commit: `git status --porcelain` and `git diff --stat` print nothing. Every source file that a mutant or a probe changed was put back with `git checkout --`.
- No process is left: `pgrep -fl 'pero_access-'`, narrowed to this worktree, finds nothing. No run reached its alarm. No signal was sent, `rm` was not run, nothing was deleted in another way, nothing was pushed.
- `target/debug/` holds the build of the committed source.
- Scratch, all under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr2-140/`, which git ignores and `cargo clean` at the root of the worktree removes with the build output:
  - `mutate2.py`, `probe-one.py`, `probe-gate.py` and `__pycache__/`: the scripts of the mutants and of the probes. They overwrite one tracked file of `crates/pero-access/src/` and put it back; they delete nothing and send no signal.
  - `mutants.tsv`, `mutate-fast.out`, `mutate-slow.out`, `probe-gate.out`, and `mutants/` with the diff, the build log and the test log of every mutant and probe.
  - `check.log`, `check-final.log` with their `.start`, `.end` and `.exit` files, `clippy-linux.log`, `clippy-linux-2.log`, `unit.log`, `access.log`, `repeat-40.log`, `iter2-src.diff`.
- The scratch folders of the earlier steps, `target/cr1-140/` and `target/dev2-140/`, were read and not changed.
