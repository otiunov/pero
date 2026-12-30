Verdict: approved

# 021-contracts-run-list-next: integration tests, iteration 1

Run in the task worktree on the local branch `task/021-contracts-run-list-next` at 5ce3ff0 (code review 1 approved). The branch holds main 5fd30e1 (`git merge-base main HEAD` is 5fd30e1, which is the head of main). The tree was clean. The main session ran `cargo clean` before this step, and `target/` did not exist when I started. All output is under `target/it1-021/`.

No finding. Nothing failed, nothing was flaky, and nothing was ended by an alarm.

## 1. `scripts/check.sh` from an empty build folder

- Exit code 0. The output ends with “==> all checks passed” (`check.out`, `check-exit.txt`). It took 77 s, from 23:31:18 to 23:32:35 UTC.
- The build really was from empty. There are 178 `Compiling` lines: every dependency (`serde`, `tokio`, `hyper`, `schemars` and the rest) and every workspace crate. No `RUSTC_WRAPPER`, sccache or shared target folder is set.
- Tests: 2 602 passed, 0 failed, 0 ignored, in 59 test results. That is the number on main, as the task expects (it adds and removes no test).
- There is no `warning` or `error` line. Three lines say that a test did not try a file name that is not UTF-8 on macOS: `config_sources` case 26, a unit test of the scan of `pero-config`, and case 53. They come from tests that pass and are not of this task, as code review 1 foretold.

## 2. Linter for Linux, build, documentation

| Command | Result |
| --- | --- |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0, no warning. 138 crates were checked anew for that target (`clippy-linux.out`) |
| `cargo build --workspace --locked` | Exit code 0. Nothing was compiled anew, because the check had just built the same tree from empty (`build.out`) |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-contracts --no-deps --locked` | Exit code 0, no warning. 17 crates were compiled and documented anew (`doc.out`) |

Also run: `cargo test -p pero-contracts --locked`. 161 unit tests passed, 0 failed, 0 ignored, and 0 doc tests (`unit-contracts.out`).

## 3. The kind C cases of `test-cases.md`

These are the commands of the fenced block, character for character (`cases-28-33.out`).

| Case | Expected | Found |
| --- | --- | --- |
| 28 | Only the two source files, `docs/open-questions.md`, `tasks/013-contracts-api/spec.md` and files of the task folder | Ten lines: `crates/pero-contracts/src/api/log.rs`, `crates/pero-contracts/src/api/requests.rs`, `docs/open-questions.md`, `tasks/013-contracts-api/spec.md`, and six files of `tasks/021-contracts-run-list-next/` (`code-review-1.md`, `design-review-1.md`, `design-review-2.md`, `notes.md`, `spec.md`, `test-cases.md`). As expected |
| 29 | No output and exit code 0 | No output, exit code 0. As expected |
| 30 | First command prints nothing; second prints `6 2 …/log.rs` and `7 2 …/requests.rs` | First command printed nothing (exit code 1 of `grep`). Second printed `6 2 crates/pero-contracts/src/api/log.rs` and `7 2 crates/pero-contracts/src/api/requests.rs`. As expected |
| 31 | First command prints nothing; second prints 2 for each file | First command printed nothing (exit code 1). Second printed `requests.rs:2` and `spec.md:2`. As expected |
| 32 | First command prints nothing; second prints 2 for each file | First command printed nothing (exit code 1). Second printed `log.rs:2` and `spec.md:2`. As expected |
| 33 | One line, `at most 1 002 files` | `at most 1 002 files`. As expected |
| 35 | “all checks passed” and exit code 0 | As in point 1. The frozen schema cases of 013 and 016 ran in it and passed |

Case 34 does not apply, because no half was dropped.

## 4. The freeze, and the list of changed files

- `git diff --exit-code main...HEAD -- tests/acceptance` printed nothing and ended with 0. This is the one freeze command of this task, by the ruling of design review 2.
- `git diff --name-status main...HEAD` shows the following:
  - `M` for the two source files, `docs/open-questions.md` and `tasks/013-contracts-api/spec.md`.
  - `A` for the six files of the task folder.
  - Nothing else. No file under `tests/`, no manifest, no `Cargo.lock` and no other crate. `notes.md` lists no acceptance file, and none is changed.

## 5. The crates that read the contracts, end to end

The acceptance targets that name `RunListRequest`, `RunListResponse` or `RunLogResponse` are `access`, `contracts_api`, `contracts_api_workflows_daemon`, `state_history` and `state_logs` (found with `grep -rlE` under `tests/acceptance/tests/`). With them I ran `api_stub` and `skeleton`. Each ran alone, with `cargo test -p pero-acceptance --locked --test <name>` under an alarm of 900 s (`acc-<name>.out`):

| Target | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| `contracts_api` | 85 | 0 | 0 |
| `contracts_api_workflows_daemon` | 64 | 0 | 0 |
| `state_history` | 62 | 0 | 0 |
| `state_logs` | 67 | 0 | 0 |
| `access` | 56 | 0 | 0 |
| `api_stub` | 59 | 0 | 0 |
| `skeleton` | 43 | 0 | 0 |

Every run ended with exit code 0.

**The probe with real processes was skipped.** The merged binary does not serve `run_list` or `run_log` yet. Both are in `not_served!` in `crates/pero/src/backend.rs`, which answers `unavailable`, and in `crates/pero-api/src/stub.rs`. No daemon was started.

Why the wire is the same as on main:

- Frozen case 53 of `contracts_api` (`case_53_the_views_and_the_answers_are_written_as_the_examples`, `views.rs`) passed on this branch. It writes and reads `RunListResponse` byte for byte against the examples Ex8 (empty, and full with `next`) and `RunLogResponse` against Ex10.
- The task changes only `///` lines (case 30). Those lines become `#[doc]` attributes, which `serde` does not read.

## 6. The generated schemas, as a reader of the MCP tool list sees them

The probe is under `target/it1-021/probe/`. It is a crate with a workspace of its own and a path dependency on `crates/pero-contracts`, built offline into `target/it1-021/probe-target/` and run under an alarm (exit code 0). It prints `request_schema` and `response_schema` of `run_list` and `run_log` from `COMMANDS` (`schemas.out`). The four new descriptions:

- `run_list` request, `after` (245 bytes, three lines): “Only the runs that follow this address in the list: send the `next` of the answer before to read on, until an answer has no `next`. An answer with a `next` can hold fewer runs than `limit`, also none: only an answer without `next` ends the list.”
- `run_list` answer, `next` (325 bytes, four lines): “The address at which this answer stopped: send it as `after` to read on. Without it the answer holds the list to its end; with it, nothing says that a run follows. It is the last run of `runs`, unless the daemon ended the answer early: then it can be another address, and `runs` can hold fewer runs than the limit, also none.”
- `run_log` answer, `next` (166 bytes, two lines): “The position to send as `after` in order to read on: the end of the log, as it was read, when `more` is false, and otherwise the position at which the answer stopped.”
- `run_log` answer, `more` (315 bytes, four lines): “True when the answer stopped before the daemon had read the log to its end: read on with `next` as `after`. Either a limit of the request refused the entry at `next`, or the daemon had read as much of the log as one answer may read; the answer can then hold few entries or none, and an entry need not follow `next`.”

Each is made of whole sentences that a client can act on alone. Each names only members of the same request or answer (`next`, `after`, `limit`, `runs`, `more`). None holds a rule number, a task number, a specification or a bound's number. The byte counts and line counts are those of section 9 of the specification. The other descriptions of the four schemas are the texts on main. So there is no P3.

## Flaky

None. Every command ran once and passed.

## Not run

- Nothing on Linux except the linter for the Linux target. The check on Linux runs in GitHub Actions when the task is published.
- The probe with a real daemon (point 5), because the merged binary does not serve the two commands.
- The kind R cases. They were the code reviewer's.

## Processes and leftovers

- After all runs, `pgrep -fl 'pero daemon'` and `pgrep -fl 'pero wrapper'` found nothing (exit code 1 for both). I started no daemon, signalled nothing, and no run hit its alarm.
- Under `target/`, 4.6 GB, ignored by git:
  - `debug/`, `tmp/` and `x86_64-unknown-linux-gnu/`: the build output of the check and of the Linux linter.
  - `doc/`: the documentation output.
  - `it1-021/`: the probe (`probe/`, `probe-target/`) and the output files `check.out`, `check-exit.txt`, `check-start.txt`, `clippy-linux.out`, `build.out`, `doc.out`, `unit-contracts.out`, `cases-28-33.out`, `acc-*.out`, `probe-build.out` and `schemas.out`.
- Nothing was deleted. No tracked file but this report was changed. `cargo clean` in the worktree removes all of it.
