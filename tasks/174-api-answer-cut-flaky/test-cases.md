# 174-api-answer-cut-flaky: test cases

28 cases: 2 A, 10 C, 6 S, 4 N, 6 R. The statements are those of `spec.md`, section 7. `<case 51>` is `time_limits::case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time` of the target `api_server`, and `<case 41>` is `time_limits::case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time` of the target `dashboard_ui`.

**Kinds.**

- **A**: an acceptance test. There are two, and both exist on main: this task changes their text and adds none. The new text is in `frozen-change.diff`; the acceptance test author applies the diff and does not write the cases anew. They are frozen with their files.
- **C**: a command, with what it must show. Who runs it is named in the case.
- **S**: a seeded fault. The code reviewer makes it in a scratch copy of the branch under `target/` (a `git archive` of the branch unpacked there, with a build folder of its own), never in the tree of the worktree, and takes nothing of it into the tree. It shows that a changed case can fail.
- **N**: a number of repeated runs, made by the integration tester.
- **R**: a point that is read in review.

**Which are acceptance tests, and which are left to unit tests.** The cases 1 and 2 are the acceptance tests. The task has no developer and no product code, so no case is left to a developer’s unit tests, and no unit test is added anywhere.

**No case starts the `pero` binary by hand.** The two targets run their servers inside the test process. Case 3 comes first on every tree (W2).

## A: the two acceptance tests

| # | Kind | Starting state | Action | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 1 | A | The server of the target `api_server` on a Unix socket in a sandbox, with the script of the target, a `ManualClock` at `t0()` and `Limits { max_connections: 1, answer_timeout: secs(20), ..Limits::default() }` | A raw client `x` connects and sends the request of `daemon_status` with the body `big`, and reads nothing. The case waits until `clock.next_deadline()` is `Some(t(20))` and reads `script.finished()`. It calls `clock.advance(secs(20))`. It makes the request `get(&sb, b"{}")` and takes its answer, `g`. Only then it reads `x` to its end | The count of finished calls, read before the move, is 1. `g` is 200 with the body `{}`. `x` gave fewer than `BIG_BYTES` (4 194 304) bytes. The test is `<case 51>`, in `tests/acceptance/tests/api_server/time_limits.rs`; its text is that of the specification, section 6.1 | O1, O3, O4, H1 |
| 2 | A | `pero ui` of the target `dashboard_ui` on its loopback port, with a daemon of the target behind it and its script, a `ManualClock` at `t0()` and `UiLimits { max_connections: 1, answer_timeout: secs(20), ..UiLimits::default() }` | A raw client `x` connects and sends the `POST` of `daemon_status` with the body `big16`, and reads nothing. The case waits until `ui.clock.next_deadline()` is `Some(t(20))`. It calls `ui.clock.advance(secs(20))`. It makes the request `ui.get(&ui.at(""))` and takes its answer, `g`. Only then it reads `x` to its end | `g` has the status 200. `x` gave fewer than `BIG16_BYTES` (16 777 216) bytes. `script.finished()` is 1. The test is `<case 41>`, in `tests/acceptance/tests/dashboard_ui/time_limits.rs`; its text is that of the specification, section 6.2 | O2, O3, O4, H1 |

## C: commands

Each is run in the worktree of the task, as a user that is not root, with a time limit, and its output goes to a file under `target/`.

| # | Kind | Who | Command | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 3 | C | Everybody, as the first command of the acceptance crate on a tree | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone | 1 passed | W2 |
| 4 | C | Author before the change; code reviewer after it | Before: `git apply --check tasks/174-api-answer-cut-flaky/frozen-change.diff`, then the same without `--check`. After: `git apply --check --reverse tasks/174-api-answer-cut-flaky/frozen-change.diff`, and `git diff --numstat main...HEAD -- tests/acceptance` | Every command ends with 0. The last one prints two lines and no other: `17 3 tests/acceptance/tests/api_server/time_limits.rs` and `12 5 tests/acceptance/tests/dashboard_ui/time_limits.rs` | K1, W1 |
| 5 | C | Author, code reviewer, integration tester | `cargo test -p pero-acceptance --test api_server --locked` | 48 passed, 0 failed. `<case 51>` is among them | K2, H1 |
| 6 | C | Author, code reviewer, integration tester | `cargo test -p pero-acceptance --test dashboard_ui --locked` | 49 passed, 0 failed. `<case 41>` is among them | K2, H1 |
| 7 | C | Author | Before the diff is applied and after it: `cargo test -p pero-acceptance --test api_server --locked -- --list`, and the same for `dashboard_ui`, each into a file | For each target the two lists are the same: 48 tests and 49 tests | K2 |
| 8 | C | Author | `cargo fmt --all -- --check`, and `cargo clippy -p pero-acceptance --all-targets --locked -- -D warnings` | Both end with 0. The second also shows that the cases call no method that `clippy.toml` forbids: no sleep and no time of the system | K5, O4 |
| 9 | C | Code reviewer | `git diff --name-only main...HEAD` | The two files of case 4, files of the folder `tasks/174-api-answer-cut-flaky/`, and `docs/open-questions.md`. No file under `crates/` or `scripts/`, no `Cargo.toml`, not `Cargo.lock`, no file under `tests/acceptance/src/`, no `support.rs` | K1, K3, K4 |
| 10 | C | Author, code reviewer, integration tester, publish session | `scripts/check.sh`, after case 3 | Green | K5 |
| 11 | C | Main session, before the merge | `git diff --exit-code <commit> HEAD -- tests/acceptance/tests/api_server/time_limits.rs tests/acceptance/tests/dashboard_ui/time_limits.rs`, with the commit recorded after step 2a, and `git diff --name-only main...HEAD -- tests/acceptance` | The first ends with 0. The second names the two files and no other | K1; specification, section 10 |
| 12 | C | Publish session | The check of the pull request on GitHub, `check (ubuntu-latest)` | Green. Its log shows the target `api_server` with 48 passed and the target `dashboard_ui` with 49 passed. This is the first run of the two changed cases on Linux on x86-64 | H1; specification, 9.2, row 5 |

## S: seeded faults

The code reviewer makes each in a scratch copy. Case 3 is run first on the scratch copy too. For the cases 13 to 16 the reviewer runs the changed case by its name: `cargo test -p pero-acceptance --test api_server --locked --offline -- <case 51> --exact`, and the same with `dashboard_ui` and `<case 41>`; a case that fails at the watchdog takes 60 seconds. The cases 17 and 18 are one test each, which the reviewer writes into the scratch copy.

| # | Kind | The fault | Expected | Statement |
| --- | --- | --- | --- | --- |
| 13 | S | F1 of the specification, 9.3: in `crates/pero-api/src/server/connection.rs` a sleep of the answer that has completed does not end the task of the connection | `<case 51>` fails after 60 seconds with a panic in `tests/acceptance/src/http.rs`: `the request POST /v1/daemon_status on the socket … failed: cannot read the header of the answer: …`. The design saw this on macOS and on Linux | H2 |
| 14 | S | F2: the same in `crates/pero-dashboard/src/connection.rs` | `<case 41>` fails after 60 seconds with a panic in `tests/acceptance/src/ui.rs`: `the connection of GET /<S>/ on 127.0.0.1:<port> was kept open after 0 bytes: …`. The design saw this on macOS and on Linux | H2 |
| 15 | S | F5: the deadline of the sleep of the answer is one second later than `r + limits.answer_timeout`, in each of the two files of the cases 13 and 14 | Each case fails after 60 seconds at its first wait, with a panic in `tests/acceptance/src/wait.rs`: `the watchdog of 60 seconds has passed while waiting for the sleep of the answer, until T(20)`. The design did not run this one; the wait is that of main | H3 |
| 16 | S | F4: a body that the system takes whole. In the copy of `tests/acceptance/tests/api_server/support.rs`, `BIG_BYTES` is 4 096; in the copy of `tests/acceptance/tests/dashboard_ui/support.rs`, `BIG16_BYTES` is 65 536. The servers are unchanged | Each case fails: at its first wait, with the message of case 15, or at its assertion on the bytes of `x`. It does not pass. The design saw both fail at the first wait on macOS | H4 |
| 17 | S | F3, on macOS: a test in the scratch copy of the target `dashboard_ui` that runs the body of case 41 with the order of main, `x.rest()` in the statement after `ui.clock.advance`, 500 times, each round with a `pero ui` and a daemon of its own, beside 24 threads that spin, and counts the rounds in which `x` gave `BIG16_BYTES` bytes or more. `notes.md`, “The probes”, has the form of the loop | Whole answers, each of 16 777 585 bytes. The design counted 144 of 500. If no round is whole, the reviewer repeats once and reports both numbers; that is no finding against this task, and the numbers of the design stand | H5 |
| 18 | S | The control of case 17: the same loop, with the same rounds and threads, and the body of case 41 as the branch has it | No round is whole | H1 |

## N: numbers

The integration tester makes them. On Linux they run in a container, as an ordinary user, by the rules for a container that the main session gives, with `curl` installed (case 37 of `api_server` needs it) and a script that repeats a command a counted number of times. No run of the branch may fail in `<case 51>` or in `<case 41>`. A failure of another case is reported by its name and is not counted against this task: the specification, 8.4, names seven cases that the design saw fail when copies of a target ran at once on Linux. For that reason `dashboard_ui` is not run with copies at once on Linux; its case 41 is compared by the cases 17 and 18.

| # | Kind | Where | Runs | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 19 | N | macOS | `cargo test -p pero-acceptance --test dashboard_ui --locked`, 24 runs, four at once. Then the same for `api_server`, 12 runs, four at once | No run fails in `<case 41>` or `<case 51>` | H1, W4 |
| 20 | N | Linux, before case 21 | For a scratch copy of main `bffecbd`: the whole target, `cargo test -p pero-acceptance --test api_server --locked --offline`, 400 rounds of four at once (1 600 runs) | At least one run fails in `<case 51>`, at `time_limits.rs:95:5` with `4194399 bytes`. The design counted 7 of 1 600, and 3 of 160 in an earlier run. If none fails, the report says so and goes on: that is no finding, and the numbers of the design stand | H5, W4 |
| 21 | N | Linux | For the branch: the command of case 20, 400 rounds of four at once (1 600 runs) | No run fails in `<case 51>`. The design counted 0 of 1 800 | H1, W4 |
| 22 | N | Linux | For the branch: the whole target `api_server`, 40 runs one at a time; then the whole target `dashboard_ui`, 40 runs one at a time | No run fails in `<case 51>` or `<case 41>`. The design saw 48 passed and 49 passed in every such run, 250 and 80 of them | H1, K2, W4 |

## R: reading

| # | Kind | Who | What is read | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 23 | R | Design reviewer on the diff; code reviewer on the branch | The two cases, against the specification, sections 6.1 and 6.2 | The text is that of section 6, character for character. The steps are those of O1 and O2, in that order. Between the move of the clock and the statement that takes `g`, no statement names `x` | O1, O2, O3 |
| 24 | R | Code reviewer | The two cases and what they call | No sleep, no time of the system, no wait but `wait_for` and the reads of the harness with their watchdog. The connections are the Unix socket of the sandbox (case 51) and the loopback port of the `pero ui` of the case (case 41), as on main | O4 |
| 25 | R | Design reviewer, code reviewer | The assertions of the two cases | No number of the specification, section 4, stands in an assertion. The only bound on the bytes of `x` is the size of the body | H6 |
| 26 | R | Design reviewer, code reviewer | The comments of the two cases | Each names the fact P of the system, says that the case fails where it does not hold, and points to section 4. Each says why nothing is read of `x` before `g`, and points to section 3. The sentence of case 41 about Linux being unverified is gone | D5 |
| 27 | R | Design reviewer | Every use of the helper `logged` in the target `dashboard_ui` (`time_limits.rs`, `stop_and_log.rs`, `added.rs`), and the support file of `api_server` | No case forbids or counts the record `the limit of 1 open connections is reached, further connections wait`, which case 41 now adds to the log of the test process: each use looks for one record by its whole text, and case 42 for the record of the limit of 2. `api_server` installs no logger in the test process. No case shares a server with case 41 or case 51 | Specification, 6.3; K2 |
| 28 | R | Design reviewer | The specification, sections 8 and 12 | The verdicts of section 8 hold for the cases that the reviewer samples. No text of section 12 has the character that divides the cells of a row, or a straight quotation mark | Specification, sections 8 and 12 |

## Coverage

| Statement | Cases |
| --- | --- |
| O1 | 1, 23 |
| O2 | 2, 23 |
| O3 | 1, 2, 23 |
| O4 | 1, 2, 8, 24 |
| H1 | 1, 2, 5, 6, 12, 18, 19, 21, 22 |
| H2 | 13, 14 |
| H3 | 15 |
| H4 | 16 |
| H5 | 17, 20 |
| H6 | 25 |
| K1 | 4, 9, 11 |
| K2 | 5, 6, 7, 22, 27 |
| K3 | 9 |
| K4 | 9 |
| K5 | 8, 10 |
| W1 | 4 |
| W2 | 3 |
| W3 | 13 to 18, by their form |
| W4 | 19 to 22 |

## Notes for the acceptance test author

- Apply the diff with `git apply tasks/174-api-answer-cut-flaky/frozen-change.diff`. Do not retype the cases: the comments are part of the frozen text.
- Write no other line under `tests/acceptance/`. No test is added and none is renamed, so the two targets keep their 48 and 49 tests.
- Run case 3 before any other command of the acceptance crate.
- The cases 4 (its first half), 5, 6, 7, 8 and 10 are yours. List the two tests and the results in `notes.md`.
- If the diff does not apply, because main has moved in one of the two files, stop and say so in `notes.md`: the new text then needs a ruling of the design reviewer, as the specification, section 10, says. No task in work changes either file.
