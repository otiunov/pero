Verdict: approved

# 019-contracts-step-log-state: integration 1

Integration tester, step 5, iteration 1, in the task worktree on the local branch `task/019-contracts-step-log-state` at 4e51be2 (code review 1, approved), which stands on main 29ab853 (`main` and `origin/main` are the same commit). The tree was clean at the start. The branch was not merged with main. Everything ran on macOS 27.3.1, arm64, rustc 1.101.0, Bun 1.5.0. Output is under `target/it1-019/` in the worktree.

## Findings

None at P0, P1 or P2.

- **P3, flaky, in merged code (020, the acceptance harness; not this task).** One of 24 test processes started at once failed and passed on the rerun; see “Flaky”. It is caused by the harness when several test binaries run at the same time, not by this task, and it does not affect `scripts/check.sh` or CI, because `cargo test` runs the test binaries one after another. Per `CLAUDE.md`, “Tests”, a flaky test is recorded as a separate task; it is not a finding against 019.

## What ran

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` on the clean tree (`check.out`) | Exit 0, “all checks passed”. Dashboard (Bun install, Biome, tsc, Vite), formatting, linter and build all passed. 60 test results, **2 623 passed**, 0 failed, 0 ignored, the same total the developer and the reviewer saw. `contracts_step_log_state` 20, `contracts_state` 50, `skeleton` 43, `state_runs` 76; also `state_history` 62, `state_logs` 67, `wrapper_run` 22, `wrapper_logs` 25, `wrapper_logs_pure` 49 |
| 2a | The eight targets `contracts_step_log_state`, `skeleton`, `state_history`, `state_logs`, `state_runs`, `wrapper_logs`, `wrapper_logs_pure` and `wrapper_run`, each test binary run on its own under `perl -e 'alarm shift; exec @ARGV' 900`, three rounds one after another (`repeat.sh`, `rep/*-seq*.out`) | 24 of 24 passed, each with the counts of row 1 |
| 2b | Three copies of each of the eight binaries started at once, 24 processes (`rep/*-par*.out`) | 23 passed with the counts of row 1. One copy of `wrapper_run` failed 1 of 22: see “Flaky” |
| 2c | The same 24 at once, run once more without any change (`repeat-par.sh`, `rep2/*.out`) | 24 of 24 passed, each with the counts of row 1 |
| 3 | `cargo build --workspace --locked` (`build-locked.out`) | Exit 0 |
| 4 | `git diff --exit-code f044311 HEAD -- tests/acceptance` | Empty, exit 0 |
| 4 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | The eight added files of `tests/contracts_step_log_state/` (`examples.rs`, `main.rs`, `reading.rs`, `schemas.rs`, `skeleton.rs`, `support.rs`, `values.rs`, `writing.rs`), and changed `contracts_state/examples.rs`, `skeleton/harness.rs`, `state_runs/support.rs`. Nothing else. These are the files that `notes.md` lists under “Acceptance tests” |
| 4 | `git diff --numstat` of the three changed files; case 36 | 5/1, 1/0, 1/0. The lines are `-    ["stop"]`, `+    ["stop", "log_stop"]` and six `+        log_stop: None,`: one line changed and six added, as section 9.1 of the specification says |
| 5 | Case 35 | The filter prints nothing; the count is 4. `grep -rn "StepResult {" crates --include="*.rs"` outside `crates/pero-contracts/` finds the four complete literals (`command.rs:206`, `tests/real.rs:43`, `tests/listeners.rs:49`, `engine.rs:279`) and three function signatures, so main gained no fifth literal |
| 5 | Case 37 | 11 hunks; 29 added and 7 removed; `test-cases.md` of 012 unchanged (exit 0) |
| 5 | Case 38 | `git diff --stat main...HEAD` names 25 files: the files of section 11, `docs/open-questions.md` and the task folder. No manifest, lock file, `CLAUDE.md`, `docs/concept.md` or `docs/later.md` differs (exit 0) |
| 5 | Case 39 | `git cat-file -e main:tasks/300-assembly/spec.md`, and the same for `HEAD` and `origin/main`: each exits with 128, “fatal: path 'tasks/300-assembly/spec.md' does not exist in …”. So 300 is not merged and 019 falls inside the window that T2 gives S2 of 012 |
| 6 | An end-to-end run by hand, see below | Results written by the real wrapper have no `log_stop` and read back unchanged |

Case 33 is row 1 and case 34 is covered by rows 1 and 2.

## The end-to-end look (case 6 of the brief; M6, W1, R1)

A sandbox under `target/it1-019/e/` with the layout the harness uses: `spaces/demo/pero/hello.yaml` (HELLO of the skeleton, `echo hello > hello.txt`) and `fail.yaml` (one step, `sh -c 'echo out; exit 3'`), with empty `apps/` and `data/`, and a test clock file at `2026-12-25T03:00:00.000Z`. The environment, run with `env -i`, sets only `PERO_DAEMON_SPACES_ROOT`, `_APPS_ROOT`, `_DATA_ROOT`, `_SOCKET` (`e/s`, 100 bytes), `PERO_DAEMON_PATH=/usr/bin:/bin` and `PERO_TEST_CLOCK`. The built `target/debug/pero daemon` was started under a 120-second alarm, then `pero run demo hello` and `pero run demo fail` were run.

- Both commands exited with 0 and printed `2026-12-25T03-00-00Z_99s8` and `2026-12-25T03-00-00Z_24l2`. The daemon then wrote `success` and `failed` into `run.json` and `state.json`, so it read both result files.
- `steps/hello/result.json` and `steps/boom/result.json` have the eight members of 012 in their order, `exit` `{"kind": "exited", "code": 0}` and `code: 3`, and no `stop`. `grep -c log_stop` is 0 in both.
- A scratch binary (`target/it1-019/readback/`, outside the workspace, with its own target folder, depending on `pero-contracts` from this worktree by path) read both files with `StepResult::from_json`: `log_stop None`, and `to_json` gives the file back byte for byte.
- With the same tool, on hand-made copies of the hello result (`target/it1-019/hand/`): with `"log_stop": "write_failed"` last, it reads as `Some(WriteFailed)` and is written back byte for byte (W2, R3). With `"log_stop": null`, it reads as `None` and is written without the member (R2, W1). With `"log_stop": "disk_full"`, the error is “the step result is not valid” (R4). With format 2 and the member, the error is “the step result has a format that this version of Pero does not read” (R5).

No step in the first version writes a log yet, so there was no log file to look at. The wrapper never sets the member (M6), and section 13 of the specification leaves that to task 123.

## Flaky

`wrapper_run`, test `stop_request::case_17_a_request_through_the_stopper_stops_the_command`, in one of the three copies started at once in row 2b (`target/it1-019/rep/wrapper_run-par3.out`):

```
test stop_request::case_17_a_request_through_the_stopper_stops_the_command ... FAILED
thread 'stop_request::case_17_a_request_through_the_stopper_stops_the_command' (9832296) panicked at tests/acceptance/tests/wrapper_run/support.rs:217:27:
the launcher did not start the step: Spawn { executable: "/Users/otiun/Projects/20k_experiment/pero/.worktrees/019-contracts-step-log-state/target/debug/pero", source: Os { code: 2, kind: NotFound, message: "No such file or directory" } }
test result: FAILED. 21 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.33s
```

The rerun without any change (row 2c, `target/it1-019/rep2/wrapper_run-par{1,2,3}.out`) passed:

```
par3 wrapper_run exit 0 test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.89s
par2 wrapper_run exit 0 test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.06s
par1 wrapper_run exit 0 test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.13s
```

The cause, measured: every test binary runs `pero_exe()` (`tests/acceptance/src/exe.rs`, H3 of 020), which runs its own `cargo build --workspace --bin pero` once. Even when nothing needs building, cargo replaces `target/debug/pero` with a new link: the inode was 147439164 before a build with nothing to do and 147448096 after it (`fresh-build.out`, “Finished … in 0.12s”). While one process replaces the link, another process that spawns the path gets ENOENT. This only happens when several test binaries run at the same time. `cargo test` and `scripts/check.sh` run them one after another, and they passed in rows 1 and 2a. This is harness code of 020, already merged, and not part of this task's diff. It is the separate task that the flaky rule asks for (P3). A fix could build once and spawn the hashed file under `target/debug/deps/`, or retry a spawn that fails with ENOENT. That choice belongs to that task.

## Failure in merged code

None besides the flaky case above.

## What did not run

- Nothing ran on Linux. The Linux CI run at publish time is the first. This task changes no behaviour and no platform code. The test most at risk on Linux is `contracts_step_log_state` case 17 (`reading::case_17_reading_returns_for_cut_and_for_deep_input`). It reads 100 000 nested `[` on the default test-thread stack. It passes here only because the recursion limit of `serde_json` stops the reader first, and a thread stack has a different default size on Linux. Among the process targets, `skeleton` is next, since it holds the changed literal of case 38 in `harness.rs`. That case only writes and reads files, though; it starts no step.
- I did not run the cases of kind R; they are the reviewer's. I did not run a clippy build for the Linux target; the developer did (`notes.md`, “Development 1”).

## Processes and temporary files

- `pgrep -fl pero` before the work found nothing. After the runs it found only the daemon I started for the end-to-end look, pid 88801, `target/debug/pero daemon`, under its 120-second alarm. It ended on that alarm with exit status 142, which is SIGALRM. A later `pgrep -fl "019-contracts-step-log-state/target/debug/pero"` found nothing. No test run hit its alarm, and no wrapper was left over. Other `pero` processes on the machine belong to other worktrees; I left them alone. I sent no signal.
- `$TMPDIR` held 344 entries before and 344 after.

## Left under `target/`

Everything I wrote is under `target/it1-019/` in the worktree and ignored by git. I deleted nothing. `check.out`, `git-cases.out`, `bins.txt`, `repeat.sh`, `repeat-par.sh`, `rep/` and `rep2/` (the 48 run outputs and two summaries), `fresh-build.out`, `build-locked.out`, `tmpdir-before.txt`, `tmpdir-after.txt`, `pgrep-before.txt`; `e/` (the end-to-end sandbox with its data root, its socket file `e/s` and the daemon log), `hand/` (four hand-made result files), `readback/` (the scratch crate, its copy of `Cargo.lock`, and its own build output in `readback/target/`), and `readback-build.out`. The build output in `target/debug/` was already there. These folders go away with the worktree; removing them sooner needs `rm`, which no session runs.
