Verdict: changes requested

# 020-skeleton: integration tests, iteration 1

Run in the task worktree on the local branch `task/020-skeleton` at 6787327 (based on main 7e5a6b6), on macOS (aarch64). Each command had a time limit of 10 minutes (`timeout 600`). The outputs are under `target/integration-020-1/`.

Every test passed, on every run. The verdict comes from one finding of the pass by hand: a refused name prints no `Usage` line, which contradicts M3.

## Findings

### F1. P1: a wrong usage with a refused name writes no `Usage` to standard error

Reference: spec section 6, M3 ("A wrong usage exits with 2, writes nothing to standard output and a message that contains `Usage` to standard error. These are wrong usages: … `run` with a space or a workflow that `SpaceName` or `WorkflowName` refuses, and standard error then contains the refused value"). The example in spec section 7 shows the same thing, with `Usage: pero run <SPACE> <WORKFLOW>` after the error.

The binary at 6787327 does this:

```text
$ pero run Demo hello            # exit 2, standard output empty
error: invalid value 'Demo' for '<SPACE>': the space name "Demo" has the character 'D' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

For more information, try '--help'.

$ pero run demo Hello            # exit 2, standard output empty
error: invalid value 'Hello' for '<WORKFLOW>': the workflow name "Hello" has the character 'H' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

For more information, try '--help'.

$ pero run demo "Hello World"    # exit 2, standard output empty
error: invalid value 'Hello World' for '<WORKFLOW>': the workflow name "Hello World" has the character 'H' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

For more information, try '--help'.
```

The exit code, the empty standard output and the refused value in standard error are correct. Only the `Usage` line is missing. When `clap` reports an invalid value it prints no usage, but M3 asks for one. Every other wrong usage prints `Usage` as M3 asks: no command, `frob`, `run demo`, `run a b c`, `daemon x`, `wrapper x`.

The frozen tests do not catch this. Case 5 (`binary::case_05_a_name_that_is_refused_is_a_wrong_usage_that_shows_the_value`) checks the code, the empty standard output and the refused value, but not `Usage`. Cases 3 and 4 check `Usage`, but they cover only the other wrong usages. A test can only be added through specification review. The fix belongs in `crates/pero/src/main.rs`.

No other finding.

## What was run

### 1. `scripts/check.sh`

Exit 0, "all checks passed" (`check.log`). Test counts in `cargo test --workspace --locked`:

- pero: 17 passed
- pero-acceptance: lib 3, contracts_api 85, contracts_foundation 92, contracts_state 50, contracts_step_log 57, contracts_workflow 74, platform 64, skeleton 43
- pero-api: 13
- pero-contracts: 143
- pero-platform: 31
- pero-workflow: 1
- pero-wrapper: 6
- every other crate: 0, and every doc-test target: 0

None failed.

### 2. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`

Exit 0, no warning (`clippy-linux.log`).

### 3. `cargo build --workspace --locked`

Exit 0, no warning (`build.log`).

### 4. `cargo test -p pero-acceptance --locked --lib --test skeleton`, repeated

Each run: lib 3 passed, skeleton 43 passed, 0 failed. Times are wall time for the whole command, then the time the two test binaries reported.

| Run | Conditions | Exit | Wall | lib / skeleton |
| --- | --- | --- | --- | --- |
| 1 | idle | 0 | 1.24 s | 0.29 s / 0.55 s |
| 2 | idle | 0 | 1.22 s | 0.28 s / 0.63 s |
| 3 | idle | 0 | 1.09 s | 0.27 s / 0.54 s |
| 4 | idle | 0 | 1.28 s | 0.28 s / 0.59 s |
| 5 | idle | 0 | 1.14 s | 0.27 s / 0.55 s |
| 6 | idle | 0 | 1.38 s | 0.37 s / 0.70 s |
| 7 | during a cold `cargo build --workspace --locked` into `target/integration-020-1/load-target`, load average 18 | 0 | 1.41 s | 0.31 s / 0.66 s |
| 8 | same, load average 20 | 0 | 1.27 s | 0.29 s / 0.59 s |
| 9 | side by side with run 10, right after that build | 0 | 1.56 s | 0.29 s / 0.90 s |
| 10 | side by side with run 9 | 0 | 1.62 s | 0.27 s / 0.92 s |
| 11 | four runs side by side, during a cold `cargo build --release --workspace --locked` into `target/integration-020-1/load-target-release`, load average 31 to 36 | 0 | 7.53 s | 1.50 s / 4.99 s |
| 12 | same | 0 | 7.56 s | 1.38 s / 4.88 s |
| 13 | same | 0 | 4.92 s | 1.58 s / 2.29 s |
| 14 | same | 0 | 4.81 s | 1.39 s / 2.07 s |

All 14 runs passed (10 asked for, 4 more under heavier load). Seven ran with the machine busy: runs 7, 8, 11, 12, 13 and 14 during a cold build, and runs 9 and 10 side by side. The outputs are in `skeleton-run-<n>.log`.

### Flaky

None.

### 5. The acceptance targets of the merged tasks

`cargo test -p pero-acceptance --locked --test <target>`, once each, all with exit 0:

| Target | Passed | Failed |
| --- | --- | --- |
| contracts_foundation | 92 | 0 |
| contracts_workflow | 74 | 0 |
| contracts_state | 50 | 0 |
| contracts_step_log | 57 | 0 |
| contracts_api | 85 | 0 |
| platform | 64 | 0 |

### Failure in merged code

None.

### 6. Pass by hand through the binary

Folder: `/tmp/pi.axId`, from `mktemp -d /tmp/pi.XXXX`.

- **Setup.** `spaces/demo/pero/hello.yaml` holds the HELLO workflow of spec section 7 (`echo hello > hello.txt`, `timeout: 1m`), and `apps/` is empty.
- **Daemon.** I started `target/debug/pero daemon` in the background with the five `PERO_DAEMON_*` settings: `SPACES_ROOT=/tmp/pi.axId/spaces`, `APPS_ROOT=/tmp/pi.axId/apps`, `DATA_ROOT=/tmp/pi.axId/data`, `SOCKET=/tmp/pi.axId/pero.sock` and `PATH=/usr/bin:/bin`. `PERO_TEST_CLOCK` was not set. The process id was 71978. The socket file appeared with mode `srw-------` (0600, T1).
- **`pero run demo hello`.** Exit 0. Standard output was `2026-12-28T16-16-10Z_amyo` and a line feed, and standard error was empty (C1, C2).
- **Data root.** The daemon wrote exactly `runs/demo/hello/2026-12-28T16-16-10Z_amyo/` with `workflow.yaml`, `context.json`, `run.json`, `steps/hello/state.json` and `steps/hello/result.json`. These are the paths of section 5.7.
- **The files compared with "The run at its end" in section 7.**
  - `workflow.yaml` is byte for byte the same as the space file. Its SHA-256 `302c93da…4322` equals `workflow_hash` in `context.json`.
  - `context.json` has format 1, `workflow_version` 1, `trigger` manual, `started_by` user `otiun`, an interval from `started_at` to `started_at`, `run_attempt` 1, and empty `params`, `overridden` and `vars`. `overridden` is written `[]` because it is a `BTreeSet` in the contracts.
  - `run.json` has `status` `success`, `ended_at` set and empty `requests`.
  - `steps/hello/state.json` has `status` `success`. Its `invocation` has the command `echo hello > hello.txt`, `workdir` `/tmp/pi.axId/apps`, the host name as `machine`, and `env` with exactly `PATH=/usr/bin:/bin` and `PERO_RUN_ID=<run id>`. It has one attempt: number 1, `exit_code` 0, and `process` `{pid 71983, start "macos:…"}`.
  - `steps/hello/result.json` has format 1, `attempt` 1 and `exit` exited with code 0.
  - `apps/hello.txt` holds `hello` and a line feed.
  - Everything matches the specification. Real time was used, not a test clock, so the times differ from T0 but are in the expected order.
- **Spaces root.** Unchanged (D6).
- **`pero run demo nope`** (a workflow that does not exist). Exit 1, standard output empty, and standard error was the one line `pero: the workflow nope has no accepted version in the space demo` (C3, section 5.7).
- **`pero run nope hello`.** Exit 1, and standard error was `pero: no space nope is visible to the caller`, as in section 7.
- **`pero run Demo hello`.** Exit 2. See F1.
- **Stopping the daemon.** I ran `kill 71978` once with the default signal and waited for the process. The daemon exited with 0, and `/tmp/pi.axId/pero.sock` was gone ("No such file or directory"). The daemon's standard error held exactly `<time> INFO listening on the socket /tmp/pi.axId/pero.sock` and `<time> INFO stopping on the signal SIGTERM`. Its standard output was empty (D3, D5).
- **No daemon.** After the stop, `pero run demo hello` exited with 1 and printed `pero: cannot connect to the daemon on the socket /tmp/pi.axId/pero.sock: No such file or directory (os error 2)` (C4).

### Frozen acceptance tests

- `git diff --exit-code cf6f9ef HEAD -- tests/acceptance/` prints nothing.
- `git diff main...HEAD --stat` changes under `tests/acceptance/` only the 17 files listed in `notes.md` under "Files to freeze". No other file there is changed.

## Processes and leftovers

- **Processes.** After the last command, `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing. The only daemon I started was 71978, and it stopped on the one `kill`.
- **Temporary folder.** `/tmp/pi.axId` is the folder of point 6. It holds the spaces, apps and data roots and the captured outputs. It stays in place: no `rm` was run.
- **Scratch output.** `target/integration-020-1/` in the worktree holds the logs and the two scratch target folders for the load builds: `load-target`, about 524 MB, and `load-target-release`, about 183 MB. Both are under the ignored `target/` folder and go away with `cargo clean` or with the worktree.
