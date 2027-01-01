Verdict: approved

# Code review 1 of 205-engine-result-check

Reviewed: the local diff `origin/main...HEAD` at the head `cfb3e3b`. The code is the one commit `860b55d` on top of the merge of main `41a0955`; `860b55d..cfb3e3b` changes only `notes.md`. Code changed only in `crates/pero-engine`, with the two names in the entry of `pero-engine` in `Cargo.lock`.

No P0, P1 or P2 finding is open. Nine P3 findings follow for the backlog. Three of them are about the designer's files, and none asks the developer for a change before the merge.

## Findings

### P0, P1, P2

None.

### P3

1. **P3, for the designer.** `tasks/205-engine-result-check/test-cases.md:491`, command case 63 (DC6, CK3). The case expects that its search finds nothing. It finds `use std::process::ExitStatus;` at `crates/pero-engine/src/run.rs:23` and `crates/pero-engine/src/launch.rs:5`, and `tokio::task::spawn_blocking` at `crates/pero-engine/src/run.rs:845`. All three are on main, from 200 and 203, and none is of this task. Section 7 below.
2. **P3, for the designer.** `tasks/205-engine-result-check/spec.md:557` (DC2) and `tasks/205-engine-result-check/test-cases.md:473` (reading case 52) say that the engine awaits two kinds of sleep. Since 203 is merged it awaits three: `crates/pero-engine/src/run.rs:472`, `crates/pero-engine/src/watch.rs:222` and `crates/pero-engine/src/checker.rs:153`. The code and the text of the crate (`crates/pero-engine/src/lib.rs:50`) are right; the two statements are outdated.
3. **P3, for the designer and for 214.** `crates/pero-engine/src/check.rs:301` (`path_of`), CR3 against the last clause of CR4. With an empty folder the path is a `/` and the rest, so `check_result("", "", …)` opens a path directly below the root of the file system, where CR4 says that a folder which does not start with `/` is `WalkError::NotAbsolute`. A probe in the scratch copy confirmed it; a relative folder that is not empty does answer `NotAbsolute`. The code follows CR3 to the letter, and the engine never passes an empty folder (CK2), so nothing of the product reaches it. Unit case 43 has no such row.
4. **P3.** `crates/pero-engine/src/tests/retries.rs:580`, unit case 44, second test (CK1). `case_44_an_attempt_that_failed_anyway_is_not_checked` cannot tell an attempt that was not checked from one whose answer was thrown away: its engine has `NoChecker`, which counts nothing, and the seeded fault “an attempt that exited with another code than 0 is checked” leaves it green. The frozen case 4 catches that fault, so nothing is uncovered; the name of the test says more than the test shows.
5. **P3.** `crates/pero-engine/src/check.rs:333`, CR5 (“at most the bound plus 1 bytes are read”). Without the `.take(…)` every test of both levels and the linter pass: a test would need a file that grows between `OpenedFile::size()` and the read. The bound on the read itself is held by reading only. A test needs a seam in `document`, and this task does not owe one.
6. **P3.** `crates/pero-engine/src/check.rs:228`, NW1. Without `.with_retriever(Refusing)` every test of both levels passes, because the library has no feature on and its own retriever refuses too. Only the linter step of `scripts/check.sh` refuses such a tree: `Refusing` and `NoOtherDocument` are then never constructed. So NW1 is held by the linter and by reading case 53, which is what section 6.7 of the specification says of it. No test is owed.
7. **P3, at the acceptance level.** RS1 (`spec.md`, section 7). No frozen case drives an attempt that a later daemon finds with its result: the seeded fault “an attempt that a watch ended is not checked” passes the whole frozen target, and only two unit tests catch it (`crates/pero-engine/src/tests/checks.rs:285` and `:387`). `test-cases.md` names no case for RS1, because it was written before 203 was merged. A case with a real wrapper and a real check process belongs to the target of 213.
8. **P3.** The unit tests of `pero-engine` have no watchdog (TC9 of `test-cases.md`). Four of the seeded faults make a unit test wait for good, and the run ends only at the outer time limit; for one of them (`NoChecker` passes every check) the hang is the only sign at the unit level. The tests of the crate are so since 200. A watchdog like `within` of the acceptance kit is backlog for the crate.
9. **P3.** `crates/pero-engine/src/checker.rs:127`, `CLAUDE.md`, “Errors” (error enums are named `…Error`). The private enum `NotAsked` derives `thiserror::Error` and is not named so. It never leaves the crate and is only formatted.

## The whole check

`scripts/check.sh` on the worktree at `cfb3e3b`, on macOS (arm64), under a time limit, after `cargo test -p pero-acceptance --test ops_wire_prune case_67` had passed alone (1 passed, 46 filtered out): green, `all checks passed`, 99 test programs, 4 850 tests passed, none failed, none ignored. The lines `did not run` are the ones main has on macOS (a name that is not UTF-8; the two cases of `platform_walk` that need a prepared folder). The worktree was clean after the run.

## 1. The change against the specification

| Statements | Where | Result |
| --- | --- | --- |
| 5.2: `check_result`, `check_detail`, `CheckError` with its eleven variants and texts, `CheckField`, `JsonFault`, the three constants | `src/check.rs:21` to `:270` | As written. Unit case 45 compares every text for both fields; no variant that `check_result` cannot return |
| 5.3: `CHECK_TIME_LIMIT`, the two `detail` constants, `CheckRequest` (`#[non_exhaustive]`, `new`), `CheckFailure` (`of`, `detail`, no other constructor), `CheckVerdict` with its `From`, `ResultChecker`, `NoChecker`, `NoCheckerError` | `src/checker.rs:19` to `:123` | As written |
| 5.4: `Engine<S, P, L, G = Unlimited, H = NoHistory, C = NoChecker>`, `Engine::new` with its six arguments, `with_checker` | `src/engine.rs:141`, `:182`, `:279` | As written. Every `impl` block of `Engine` and of the run task is over the six parameters |
| 5.5: nothing else of 200 to 202 changes | `src/lib.rs:78` to `:98` | Holds. The only new exports are those of 5.2 and 5.3 |
| CK1, when a check is due | `src/run.rs:974`, `:1051` to `:1058` | Holds: a result that was read, exit 0, no `stop`, the last attempt, a step with a `check`. An entry of a close never reaches the method (`src/run/close.rs:284`) |
| CK2, the request | `src/run.rs:1060` to `:1069` | Holds. The engine judges no text and builds no path |
| CK3, the call and the limit | `src/checker.rs:148` to `:165` | Holds. The sleep is `Clock::sleep(CHECK_TIME_LIMIT)` of the engine's clock, the check is polled first, no task, thread or blocking task |
| CK4, the four answers | `src/run.rs:1070` to `:1084`, `:1090` | Holds, with the cut of CR13 over the whole line of the third row |
| CK5, CK6, CK11 | `src/run.rs:979` to `:1006`, `src/attempt.rs:62` | Holds. One write, with the answer in it; `ended_at` is the wrapper's; the permit is dropped after the write |
| CK7, CK8, CK9, CK10 | `src/run.rs:974` (awaited in place in `end_attempt`) | Holds. No code was added to the loop of the run task |
| CK12, CK13, CK14 | `src/run.rs:1044`, `src/checker.rs:116` | Holds. Outside tests `check_result` has no caller; the future of a check is a local of `ask` |
| The place between E2 and E3 of 200 | `src/run.rs:940` (the read), `:974` (the check), `:980` (`record_end`) | Holds, also after the second read of a wait that failed |
| CR1 to CR11 | `src/check.rs:214` to `:353` | Holds. The order of CR1 is the order of the code; `open_walked` and nothing else opens a file; only `classify()`, `line()`, `column()` and the kind of a build error are read |
| CR12 to CR15 | `src/check.rs:254`, `:260`, `src/checker.rs:59`, `:81`, `:116` | Holds |
| BD1, BD2, BD3, BD4, BD6, BD8 | `src/check.rs:22` to `:28`, `:326` to `:342`, `src/checker.rs:19` | Holds. BD5, BD7 and BD10 are 214's |
| FR1 to FR3 | `src/attempt.rs:63` (the one write of `check_failed`), `src/retry.rs:36` | Holds |
| SC1 to SC5 | `src/checker.rs:53`, `src/run.rs:1073`, `:1096` | Holds. No `detail` reaches a log line (`src/run.rs:1187`, `src/run/close.rs:291` name the reason only) |
| LC1 to LC4 | `src/run.rs:1076`, `:1097` | Holds. Both lines at `warn`, with the run, the key and the number of the attempt |
| NW1 to NW5 | `src/check.rs:196` to `:229`; root `Cargo.toml:38` | Holds. `cargo tree --workspace -e features -i jsonschema --locked --offline` shows the plain line `jsonschema v0.67.0` with the users `pero-engine` and `pero-acceptance` and no feature line; the lock file holds no package named `reqwest`, `rustls`, `native-tls`, `openssl`, `aws-lc-rs`, `ureq`, `hyper-tls` or `hyper-rustls` |
| DC1, DC3 to DC7 | The crate | Holds. `jsonschema` is named only in `src/check.rs` and its test file; no `static`, `OnceLock`, `std::fs` or thread in the new code |
| DC2 | `src/lib.rs:50` | The code is right and the statement is outdated: finding 2 |
| Section 11 | `crates/pero-engine/Cargo.toml` | Holds: `jsonschema` and `pero-platform`, both `workspace = true`, no feature of `tokio` added; the lock file gained the two names only |

Departures of the code from the specification: none found. Behaviour that the specification does not ask for: none found.

The reading cases, which are the reviewer's:

| Case | Result |
| --- | --- |
| 52 | Holds but for its first sentence (finding 2): the sleeps are the three named there, the check is polled first by a poll function, both futures are dropped when `ask` returns, nothing of `tokio::time` is named, a close awaits no sleep |
| 53 | Holds: the `check` of a step is read at `src/run.rs:1058` only; a validator is built at `src/check.rs:227` only and asked through `is_valid` only; `check_failed` is written at `src/attempt.rs:63` only |
| 54 | Holds: no text of either library reaches an error or the log; nothing is kept between two calls |
| 55 | Holds: one new type parameter and nothing else of 200 to 202; no new bound, method, variant or `tokio` feature |
| 56 | Holds: the file is opened by `open_walked`; no test makes a pipe |
| 57 | Holds: the branch without an invocation returns before the request is built; the future of a check is owned by `ask` alone; no `unwrap`, `expect`, `panic!` or `unreachable!` outside tests in what the task added |
| 58 | Holds: `under_draft_7_the_library_asserts_the_keyword_format_by_default` says in its comment that it pins a default of the library and no statement |

## 2. The readings of the developer

The numbers are those of `notes.md`, “Where the specification was read one way of two”.

| # | Reading | Result |
| --- | --- | --- |
| 1 | The sleep is created before the checker is called | Agrees with CK3 (“creates one sleep, …, calls … once”) and with the diagram of section 4. The frozen cases that count sleeps fail when the sleep is created later (fault F23) |
| 2 | A usable result is one that `record_end` would record | Agrees with 200 E3: `Ok(Some(result))` of the store, and the guard on the number of the last attempt is the guard of `record_end`. The guard cannot be reached by a test (fault F36 below) |
| 3 | A state without an invocation: the third row of CK4 through a private error, with the line of LC1, no sleep and no call | Agrees with CK2 and with the last sentence of 5.2 (`CheckError` has no variant for it). Unit case 50 holds it |
| 4 | Both futures are dropped when `ask` returns, the check first | Agrees with CK4 and DC3, and does a little more than they ask: in every row both are gone before the log line, `record_end` and the write |
| 5 | Three kinds of sleep | Agrees with the merged code of 203 (`WATCH_POLL`). The statement DC2 is outdated: finding 2 |
| 6 | A watched attempt: the watch reads the result, the end sequence reads it once more, the checker is called once | Agrees with 203, which ends a watched attempt through the end sequence (section 9 of the specification, “203”). “Read once” of CK7 is held for an attempt that this run task started (unit case 46); the one call is held by the unit test of RS1 (`asked() == 1`) and by the faults F37 and F40 |
| 7 | `with_checker` gives the new engine an empty list of held runs | Agrees with 203 RG6, which says it of `with_gate` and `with_history`; the comment of `with_checker` says the same words. 5.4 should get the sentence when the specification is next touched |
| 8 | A file that grows after the open: `size()` first, then at most the bound plus one byte | Agrees with CR5 |
| 9 | `jsonschema` is named in `check.rs` and in its test file | Agrees with DC4: the test file is the module's own |

None of the nine needed an entry in `docs/open-questions.md`: each follows a statement of the specification or the merged code of 203.

## 3. The two owed unit tests, and F9 of the design review

- **The keyword `format`** (ruling B2). `check::tests::the_keyword_format_asserts_nothing_in_a_schema_without_a_draft` is real: with the validator told to assert formats (fault F39) it fails, and the whole frozen target stays green, which is why the ruling asked for it at the unit level.
- **CK8, a retry that came due** (ruling B5). `tests::checks::no_retry_that_came_due_is_started_while_a_check_is_under_way` is real: a run task that starts a retry which came due while the check is held (fault F38) fails it, and the whole frozen target stays green. The test moves the clock past the `retry_at` and not past the limit, asserts that nothing was launched and nothing written, and then the order after the answer.
- **F9.** The commit `41a0955` holds both old tests of case 33 of 201 and no check; the commit `860b55d` holds the check, both tests of case 44 and neither old test. No commit holds the check with one of the old tests. `case_33_an_entry_without_a_timeout_does_not_start` in `src/tests/closing.rs` is a test of 202 and stays. The first test of case 44 is real: the faults F21, F26, F27 and F29 fail it or make it hang. The second is finding 4.

## 4. The merged code of 203 and of 202

- **A failed check and the close.** The step is `failed` (or `waiting_for_retry`) in the one write, before anything of the close. The close reads the status of the steps and never the reason (`src/notify.rs:160`, `failed_step`). The reason of an attempt is read only by the retry decision (`src/retry.rs:36`, where `check_failed` is a retried reason), by the code of 203 that looks for a lost attempt, and by two log lines that name it. The frozen case 25 holds the hook with `PERO_RUN_STATUS=failed` and `PERO_FAILED_STEP=a`. A probe in the scratch copy, with a workflow that has a `check`, `on_failure` and `notify`, an engine without a checker and a history that knows no run, gave the launches `a`, `on_failure.0`, `notify_failed.0` and one look-back: the notification fires as for every failed run.
- **An adopted attempt.** The watch ends it through `end_watched` and `end_attempt`, so the check is at the same place (`src/run.rs:974`) and is made once, by the checker of the adopting engine, with the request from the state of the step and the workflow of the run. After the write the attempt has `ended_at` and is never ended again. The unit test of RS1 asserts one call and the request; the fault F40 fails it. Finding 7 says what the acceptance level lacks.
- **The held list.** `with_checker` gives an empty list, like the two other builders (reading 7).
- **An entry of a close** is ended by `end_entry` and never checked (CK1, CK12); the frozen case 25 counts one request and one sleep.

## 5. Errors

Typed and with `thiserror`: `CheckError`, `NoCheckerError`, the private `NotAsked` and `NoOtherDocument`. No `anyhow`, no boxed error and no `String` as an error in a public signature; `ResultChecker::Error` is an associated type. No enum is `#[non_exhaustive]`; `CheckRequest`, which is a struct, is, as 5.3 writes it. Every message starts in lower case, has no full stop, and names the text of the workflow or the path; none holds a byte of either file (CR9; the unit test with a planted token and the frozen cases 9 and 36). `NoOtherDocument` does not name the address that was asked, which is content of the schema, and its text reaches nobody: only the kind of the build error is read. The log lines of LC1 and LC2 hold the run, the key, the number and the line of the checker's error or the limit; a `detail` of a failed check reaches no line (fault F33).

## 6. Seeded faults

49 faults were seeded, one at a time, in a scratch copy of the worktree under `target/cr1-205/`, built into a folder of its own. Against each ran the unit tests of the crate (`cargo test -p pero-engine --lib`, time limit 150 s) and the frozen target (`cargo test -p pero-acceptance --test engine_check`, time limit 600 s). First the committed code: 113 and 48 tests passed. Then a known fault, F13, which the frozen target caught with 14 failed tests.

**46 of the 49 were caught by a test, and 3 survived the tests.** 19 were caught at both levels, 19 by the frozen target only and 8 by the unit tests only.

The numbers in brackets are cases of `test-cases.md`.

| Fault | Statement | What was seeded | Unit tests | Frozen target |
| --- | --- | --- | --- | --- |
| F01 | CR2 | The rule on an absolute path stands before the rule on a control character | Red (the test of CR2) | Red (27) |
| F02 | CR2 | Only ASCII control characters are refused | Red (the test of CR2) | Red (27) |
| F03 | CR2 | A part that holds two dots, such as `a..b`, is refused | Red (the test of CR2) | Red (39) |
| F04 | CR5 | A file of exactly the bound is refused | Green | Red (30) |
| F05 | CR5 | The read itself is not bounded | Green | **Green** |
| F06 | BD1, BD2 | The two bounds are exchanged | Green | Red (3, 28, 30, 40) |
| F07 | CR1 | The schema file is read before the result file | Green | Red (28) |
| F07b | CR1 | The text of `check.schema` is judged before that of `check.file` | Green | Red (28) |
| F07c | CR1 | The result file is opened before the text of `check.schema` is judged | Green | Red (27, 28) |
| F08 | CR6 | A text that ends too early is reported as a syntax error | Green | Red (3, 31, 36) |
| F09 | CR6 | The line and the column are exchanged | Green | Red (3, 31, 36) |
| F10 | CR7 | A reference that the file does not hold is `NotSchema` | Green | Red (3, 28, 33, 36) |
| F11 | NW1 | The validator is built without the retriever | Green | **Green** |
| F11b | NW1, NW4 | The retriever answers every request with the document `true` | Red (49) | Red (3, 9, 28, 33, 36) |
| F13 | CR8 | `Mismatch` names the two paths the wrong way round | Green | Red (14 tests) |
| F14 | CR3 | A part that is `.` is kept in the path | Red (43) | Red (8, 39) |
| F15 | 5.2 | The text of `TooLarge` has another wording | Red (45) | Red (3, 30, 37) |
| F16 | CR13 | The cut keeps one character less | Red (the test of the cut) | Red (24, 37) |
| F17 | CR13 | The cut counts bytes and not characters | Red (the test of the cut) | Red (24, 37) |
| F18 | CR12 | `check_detail` leaves out the causes and keeps control characters | Green | Red (3, 11, 37) |
| F19 | CK3 | The sleep is polled before the check | Green | Red (17) |
| F20 | CK3, BD4 | The engine waits 20 s | Red (46), and 47 hangs | Red (16, 18, 19, 21) |
| F20b | CK3 | The limit counts from the end of the attempt and not from the call | Green | Red (19) |
| F21 | CK13 | `NoChecker` passes every check | 44 hangs | Red (14, 41) |
| F22 | CR15 | `NoChecker` answers at its second poll | Green | Red (41) |
| F23 | CK3 | The sleep is created only when the check did not answer at its first poll | Green | Red (7 tests) |
| F24a | CK1 | An attempt that the wrapper stopped is checked | Green | Red (4) |
| F24b | CK1 | An attempt that exited with another code than 0 is checked | Green | Red (4, 6, 22) |
| F25 | 5.3 | `DETAIL_CHECK_TIMED_OUT` has another text | Red (48) | Red (40) |
| F26 | CK4 | A failed check leaves the step `success` | Red (3 tests), and 44 hangs | Red (17 tests) |
| F27 | FR1 | A failed check is written with the reason `exit_code` | Red (3 tests) | Red (14 tests) |
| F28 | CK4 | A check that gave no answer in time passes | Red (46) | Red (16, 18, 21) |
| F29 | CK4 | The `detail` of a check that could not be made lacks its beginning | Red (44, 50) | Red (14, 15, 24) |
| F30 | CK4, BD6 | That `detail` is not cut | Green | Red (24) |
| F31 | LC1 | No line of the log for a check that could not be made | Red (47) | Green |
| F32 | LC2 | No line of the log for a check that gave no answer in time | Red (47) | Green |
| F33 | LC3, SC4 | A check that failed logs its `detail` | Red (47) | Green |
| F34 | CK2 | Without an invocation the checker is asked, with an empty working directory | Red (50) | Green |
| F34b | CK2 | Without an invocation no check is made and the step succeeds | Red (50) | Green |
| F35a | CK2 | The result is looked up under the working directory | Red (2 tests) | Red (16 tests) |
| F35b | CK2 | The schema is looked up under the apps root | Green | Red (8) |
| F36 | CK1 | The guard on the number of the last attempt is gone | Green | **Green** |
| F37 | CK7 | The checker is asked twice for one attempt | Red (4 tests), and the test of CK8 hangs | Red (18 tests) |
| F38 | CK8 | A retry that came due is started while a check is under way | Red (the owed test) | Green |
| F39 | CR7, K11 | The validator is told to assert the keyword `format` | Red (the owed test) | Green |
| F40 | RS1 | An attempt that a watch ended is not checked | Red (50, the test of RS1) | Green |
| F41 | CK1, CK12 | A sleep is created for every attempt that has a result | Red (the test of CK8) | Red (12 tests) |
| F48 | CK5 | The attempt of a failed check ends at the moment of the clock | Red (50, the test of RS1) | Red (16, 18) |
| F54 | CK9 | No check in a run that needs attention or is broken | Green | Red (12, 13) |

The three survivors:

- **F05, the read without its bound** (finding 5). Nothing outside `document` can see it: the size is asked first, and a file cannot be made to grow between the two calls. No test is owed at either level. The linter passes such a tree too.
- **F11, no retriever** (finding 6). The tests cannot see it while the library has no feature on; the linter step of `scripts/check.sh` refuses the tree, which was run and seen (`Refusing` and `NoOtherDocument` are never constructed). No test is owed.
- **F36, the guard on the number of the last attempt** (`src/run.rs:1055`). It is the guard of `record_end` (`src/run.rs:1332`): when the numbers differ, `record_end` answers `lost` and the answer of a check is thrown away, and the run task ends an attempt only under the number of the last attempt of its state. Without the guard the only difference is a call of the checker in a case that cannot happen. No test is owed.

What the faults say about the two levels:

- The eight faults that only the unit tests catch are the ones that section 10.3 of the specification gives to the developer (the lines of the log, the branch of CK2 without an invocation), the two tests of the ruling (F38, F39), and RS1 (F40, finding 7).
- The unit tests alone miss 22 of the 49 (the 19 that only the frozen target catches, and the three survivors); the frozen target carries the rules of `check_result` and of the end sequence, as the design meant it.
- No survivor and no one-level catch shows a gap that is a P2: every statement that a test can hold is held at one level at least.

## 7. Command case 63

It is a defect of the text of the test case, and not of the code: **P3**, finding 1. The search as the case writes it, over `crates/pero-engine/src` outside the tests, finds three lines: `use std::process::ExitStatus;` at `src/run.rs:23` and at `src/launch.rs:5`, and `tokio::task::spawn_blocking` at `src/run.rs:845`. The same three are on `origin/main` (`run.rs:23`, `run.rs:836`, `launch.rs:5`): the type of an exit status that 200 and 203 name, and the lookup of the working directory of 200 (W1). What the case is there to hold does hold: DC6 (the crate starts no process: `ExitStatus` is a type, and nothing of `std::process::Command` or `tokio::process` is named), CK3 (no blocking task for a check: the one `spawn_blocking` is in the start sequence), DC2, DC4 and NW5 (none of the other names is found at all). The integration tester should read the expectation as “nothing that this task added is found, and the three lines of 200 and 203 are named”. The text is the designer's to correct.

## Notes for later tasks

- **214.** `CheckFailure` has one constructor, `of(&CheckError)`; statement 4 of section 9 needs a second one that stays private to the crate. `cut` (`src/check.rs`) and `one_line` (`src/environment.rs`) are already `pub(crate)` for it. `check_result` has no caller in the product yet (DC1). The deadline of the limit is fixed before the first poll of the checker, so the start of the child counts against the ten seconds. The future of a check is dropped inside `ask`, before the log line and the write: a child must be gone by the drop alone (statement 7). The line of LC1 carries the whole line of the checker's error, which is cut only in the `detail`: keep the texts of 214's errors short and free of what the child wrote. `CheckRequest` is `#[non_exhaustive]`, so a member can be added. `check_result` with an empty folder looks below the root of the file system (finding 3): the command should not accept a request with a folder that does not start with `/`. Command case 63 will find `tokio::process` once 214 names it.
- **213.** The `pero` binary links the schema library for the first time there, through `pero-engine`; the users that command case 62 expects change with it. An acceptance case for RS1 with a real wrapper is not in any frozen target (finding 7).
- **215.** The validator is built in one place, `src/check.rs:227`. The two unit tests on the keyword `format` pin defaults of `jsonschema` 0.67: the first is a statement of this task (no other option is set), the second says in its comment that it pins the library. An option that 215 adds changes the sentence of CR7 and must leave both green.
- **The platform row for the memory limit (040, if that is its number).** `pero-engine` now depends on `pero-platform`, for `open_walked` and `WalkError` only.
- **204.** Section 8 of the specification (CC1 to CC6). The check is awaited in place inside `end_attempt`: the run task takes up nothing, a cancel request included, until the one write of the attempt. A design that gives up a check at a cancel has to change that place.
- **206.** Nothing of 206 is on this tree: main had not moved when the code was written. This task puts the parameter `C` on every `impl` block of `Engine` and of the run task (`src/engine.rs`, `src/adopt.rs`, `src/run.rs`, `src/run/close.rs`) and changes the text and the exports of `src/lib.rs`. Whichever of the two is merged second carries the parameter into every `impl` block that the other adds.
- **300.** `with_checker` is called before the engine starts or adopts a run, like `with_gate` and `with_history`. Without it every step with a `check` fails with `this engine has no result checker`; the two end-to-end runs of section 9 are still owed.

## What was run, and what was not

All on macOS (arm64), as an ordinary user, every engine run under a time limit:

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `cargo test -p pero-acceptance --locked --offline --test ops_wire_prune case_67` alone, on the worktree and on the scratch copy: 1 passed each.
- `scripts/check.sh` on the worktree: green, as above.
- In a scratch copy under `target/cr1-205/`, built into a folder of its own: the unit tests of `pero-engine` (113 passed) and the frozen target `engine_check` (48 passed) on the committed code; then both against each seeded fault; two probes; the linter against two faults.
- `cargo tree` for the features of `jsonschema`, and the searches of the reading cases and of command case 63.

Not run: anything on Linux (the developer ran formatting, the linter, the unit tests, `engine_check` three times and the eight older engine targets in a Linux container on arm64, and only `pero-acceptance` depends on `pero-engine`); anything on x86-64; a release build; the hostile documents of section 2.1, which no test of this task runs; a fault that calls `validate` in the place of `is_valid`, because the documents that tell the two apart are those hostile ones.

## Left on disk, and rules

- `target/cr1-205/` of the worktree, which git ignores: the log of the whole check, the scratch copy `copy/` (sources only), the script `faults.py` and the logs in `faults/`. It goes with the worktree. The build folder of the scratch copy was cleared with `cargo clean` (2.5 GiB); the build folder of the worktree itself was not touched.
- No container and no volume was used.
- No command was refused. No `rm`, no push, no `kill`; the `pero` binary was never started by hand. The source files of the worktree stayed at their committed state.
- One slip: the summary file of the first fault batch was read twice while the batch was still running, where the rule is to wait for its notification. Nothing was started or stopped for it.
