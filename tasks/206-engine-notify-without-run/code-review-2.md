Verdict: approved

# 206-engine-notify-without-run: code review 2

Reviewed: what changed since code review 1 (`git diff b5211bd HEAD`), and the result against main (`origin/main...HEAD`), at the head `422f426`: the merge of main at `1133b0d` with task 205 (`6fa3b6c`), the adaptation (`6f1b1c4`) and the notes (`422f426`).

Code review 1 left no P0, P1 or P2 finding open. This round finds none. `scripts/check.sh` is green. One new P3 finding; the four P3 findings of review 1 stay on the backlog, untouched.

## Findings

**R5. P3. The text at the head of `notice.rs` does not name the checker.** `crates/pero-engine/src/notice.rs:5`: “The gate and the run history are not asked.” Reference: specification, section 7 (“205 merged first”), XN1. The crate text (`crates/pero-engine/src/lib.rs:39`) and the comment above the task (`notice.rs:254`) were brought up to date with “no checker”; this sentence was not. It is true as far as it goes and misleads nobody; one word for the backlog.

## 1. The conflict in `lib.rs`

Resolved without loss.

- **Nothing of 205 is lost or changed in meaning.** Against main the file differs in four places only: the paragraph of the notice is added; the last paragraph has two clauses more, “a notice without a run awaits none” and “the output folder of a command *of a run*”; the line `mod notice;`; the export of the eight items. The paragraph of 205 about the result check, its “What this crate does not do yet”, its `mod` lines and its exports are as main has them. The two clauses narrow nothing of 205: a command of a notice has no output folder and awaits no sleep.
- **Nothing of 206 is lost.** The paragraph of the notice stands, with “no gate, no history and no checker is asked”. The old sentence of 206 that the result check is not built was dropped, rightly: main made it untrue.
- **The text is true for the merged crate:** three kinds of sleep, none for a notice; three places of the file system, of which a notice uses the lookup alone (XD1); `notify_failed` on an engine whose store is a `CommandStore`, whatever its gate, history and checker.

The paragraph of the notice now stands between the text about a run and the paragraph about the result check. Both read by themselves; I raise no finding.

`tests/mod.rs` and `docs/open-questions.md` merged by themselves and differ from main by the lines of 206 only. No manifest and no lock file differs from main.

## 2. The adaptation

It is what section 7 (“205 merged first”), section 4.2, part D of the ruling and the note for 205 in `code-review-1.md` ask, and nothing more.

- `impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>` with exactly the three bounds and none on `C` (`notice.rs:192`). So the method exists for every checker.
- The pattern names all ten members of `Engine` and has no `..`; the checker is `checker: _` (`notice.rs:208`).
- Nothing else in `notice.rs` changed but one comment. `Call` holds no checker.

**`NoCheck` in the hand-built engine is a sound reading.** It continues case 36, which asks for a gate that is no `Gate` and a history that is no `HistoryStore`: a checker that is no `ResultChecker` is what catches a bound on `C`. Shown by a probe: with `C: ResultChecker + 'static` added to the block, the unit tests do not compile, `E0599` at the twelve calls on an engine with `NoCheck`, and case 33 alone would not have seen it.

**`OtherChecker` in case 33 pins what case 33 is for:** that the method is there on an engine whose checker is not the default. Shown by a probe: with the block written back to five parameters (and the pattern left whole), the unit tests do not compile, `E0599` at `crates/pero-engine/src/tests/notice.rs:458` for the engine with `OtherChecker` and at the twelve calls with `NoCheck`; the in-process target `engine_notice` compiles against that block without an error. So the unit tests are the only guard of the first line of the block, as section 7 says.

Two limits of case 33, neither a finding:

- What `with_checker` keeps is not pinned by it and need not be. That is unit case 51 of 205 (`crates/pero-engine/src/tests/checks.rs:421`), which is on main. Case 33 shows of it only that the spaces came along: the space `demo` is known.
- The `panic!` in `OtherChecker::check` is never reached in case 33, whose list is empty, and no notice could reach it: without a bound on `C` the body cannot call a method of the checker. The panic states the intent and costs nothing.

A third probe: the pattern without `checker: _` is `E0027` in the crate itself (`pattern does not mention field checker`), which is the state of the merge commit `6fa3b6c` and what the pattern is there for.

## 3. Interplay with 205

A notice cannot reach the result check or its sleep, and that is a matter of types, not of a test:

- The check is `Driver::check` in `crates/pero-engine/src/run.rs`, called from the end of an attempt of a step, and its sleep is made in `checker::ask`; both ask for `C: ResultChecker`. The notice has no `Driver`, its `Call<S, P, L>` holds no checker, and its block has no bound on `C`.
- A command of a notice is a `Hook`, which has no `check`.

Nothing of the end sequence of 205 changes for a command of a notice. 205 added `record_check_failure` to `attempt.rs` and changed none of the helpers that the notice uses: `open`, `record_result`, `record_lost`, `record_start_failure` are as they were, and `environment.rs`, `error.rs` and `launch.rs` are untouched, so `StepLaunch` has no new member. A command that exits with 0 ends without a reason, as before: the 56 tests of `engine_notice` and the 11 unit tests pass on the merged code.

## 4. Faults

No fault run of review 1 has to be repeated for the changed lines: a type parameter, one `_` in a pattern and a comment have no behaviour at run time. What pins them is the compiler, and the three probes of section 2 show it.

For the merged code as a whole I ran a few all the same, in a scratch copy with its own build folder, against the eleven unit tests of the notice and `engine_notice` only, never against the real target. The copy without a fault passes everything (11 unit tests, 56 of 56).

**Seeded 9: 6 at run time and 3 that must not compile. Caught 9. No survivor.**

| Fault | Caught by |
| --- | --- |
| Keys counted from 1 (the known fault of review 1) | 8 unit tests, 38 of `engine_notice` |
| An id not counted after an error that is not `IdTaken` (ruling B.4) | unit case 32, first form, at `tests/notice.rs:392` |
| A secret value in the detail of an attempt (ruling B.1) | unit case 35 at `tests/notice.rs:600`, “a secret value: …”; acceptance 1, 14 |
| A command that exited with 0 gets `check_failed`, as a step with a failed check | 7 unit tests, 18 of `engine_notice` |
| A sleep of `CHECK_TIME_LIMIT` before the wait for the wrapper | 36 of `engine_notice` on its watchdog; 7 unit tests never end |
| A sleep of `CHECK_TIME_LIMIT` after the result of a command that ended well | 31 of `engine_notice` on its watchdog; 7 unit tests never end |
| Five parameters on the block | the unit tests do not compile (`E0599`) |
| A bound `ResultChecker` on `C` | the unit tests do not compile (`E0599`) |
| The pattern without `checker` | the crate does not compile (`E0027`) |

The two sleep faults end the unit tests only on my time limit, because the unit tests of the crate have no watchdog; that is the matter of R4 of review 1 and older than this task.

## 5. The four P3 findings of review 1

None is touched by the change; none is closed. Their lines moved:

- R1, case 35 compares only the lines that name its spaces: now `crates/pero-engine/src/tests/notice.rs:544`, `:566`, `:599`.
- R2, case 31 cannot tell whether the line of XI4 names the id: now `tests/notice.rs:357`.
- R3, no test for the order of the second and third check of XA2: now `crates/pero-engine/src/notice.rs:375` to `:390`.
- R4, case 29 catches a missing timeout check only by never ending: now `tests/notice.rs:202`.

## Notes for later tasks

- A task that gives `Engine` one more member names it in the pattern of `notify_failed`, in the struct literal of `bare` in `crates/pero-engine/src/tests/notice.rs`, and, when it is a type parameter, in the first line of the block, the alias `Bare`, and case 33 with its `with_…` method.
- 300: the engine of the daemon, built with `with_checker` and the checker of 214, has `notify_failed`; nothing more is asked of the checker.
- Publishing: the merge commit `6fa3b6c` does not compile by itself, by design of the pattern; a pull request that is merged as one commit, as that of 205 was, brings nothing of it to main. The whole workspace has still not run on Linux for this task; the check of GitHub Actions is its first run there.

## What was run

All on the Mac of the loop (macOS, arm64), every run under a time limit, the outputs under `target/cr2-206/`. The order of TN9 was kept in this session:

1. In the worktree, first and alone: `cargo test --locked -p pero-acceptance --test ops_wire_prune case_67`: 1 passed.
2. `cargo test --locked -p pero-engine --lib`: 124 passed.
3. `cargo test --locked -p pero-acceptance --test engine_notice`: 56 passed.
4. Only then `scripts/check.sh` under `timeout 3000`: exit code 0, `all checks passed`, 101 test programs with `test result: ok`, none failed; in it `engine_check` 48, `engine_notice` 56, `engine_notice_real` 2, the unit tests of the engine 124. Not interrupted; `pgrep -fl "pero wrapper"` found nothing before and after; the worktree stayed clean.
5. In the scratch copy, `--locked --offline`: `case_67` first and alone (1 passed), the build of the unit tests and of `engine_notice`, the faults of section 4, and five `cargo check` runs for the three probes.

The freeze: `git diff --exit-code 7b59430 HEAD -- tests/acceptance/tests/engine_notice tests/acceptance/tests/engine_notice_real` shows nothing, and the branch differs from main under `tests/acceptance/` in those eleven files alone.

## What was not run

- Nothing on Linux and no container. The developer ran there the format check, the lint, the unit tests of the engine and three rounds of `engine_notice`, `engine_check` and `engine_notice_real` on the same commit.
- No fault against `engine_notice_real`, and no run of it but the one inside the check.
- The faults did not run against the other 113 unit tests of the crate or against `engine_check`.
- The `pero` binary was never started by hand.

## Left on disk

Nothing of these can be removed without `rm`, so it stays, under `target/cr2-206/` in the worktree, ignored by git: `tree/` (the scratch copy of the tracked tree, in which `crates/pero-engine/src/notice.rs` holds the seeded faults; its first line says so), `run/`, `logs/` and `faults/`. `target/cr1-206/` of review 1 is still there. The scratch build folder was removed with `cargo clean` (2.1 GiB); the build output of the worktree's own `target` was not cleaned. `~/.pero` does not exist, at the start and at the end.

## Rules and slips

- Nothing was pushed, no pull request, no `rm`, no `kill`. No command was refused by the permission check. No tracked file other than this review was written.
- The three probes were compiled into the scratch build folder while the fault run used the test programs that were built before; `cargo check` writes no test program, and the run without a fault was green.
- One `grep` printed far more than I needed.
