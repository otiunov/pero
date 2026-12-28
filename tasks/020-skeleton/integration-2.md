Verdict: approved

# 020-skeleton: integration tests, iteration 2

Run in the task worktree on the local branch `task/020-skeleton` at 63cf125 (based on main 7e5a6b6, which is an ancestor of the branch: nothing to merge), on macOS (aarch64). Each command had a time limit of 10 minutes (`timeout 600`). The outputs are under `target/integration-020-2/`.

Nothing failed. F1 of `integration-1.md` is fixed: a refused space or workflow name now prints the `Usage` line that M3 and section 7 ask for. No other behaviour moved.

## Findings

None. F1 of `integration-1.md` (P1, spec section 6, M3 and section 7) is closed; the evidence is under point 5.

## What was run

### 1. `scripts/check.sh`

Exit 0, "all checks passed" (`check.log`). Its steps ran in order: dashboard install, dashboard linter, types, tests and build, Rust formatting, linter, build and tests. Test counts in `cargo test --workspace --locked`:

- pero: 19 passed (17 in iteration 1, plus the two new unit tests of development iteration 2)
- pero-acceptance: lib 3, contracts_api 85, contracts_foundation 92, contracts_state 50, contracts_step_log 57, contracts_workflow 74, platform 64, skeleton 43
- pero-api: 13
- pero-contracts: 143
- pero-platform: 31
- pero-workflow: 1
- pero-wrapper: 6
- every other crate: 0, and every doc-test target: 0

None failed. Every count except `pero` equals iteration 1.

### 2. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`

Exit 0, no warning (`clippy-linux.log`).

### 3. `cargo build --workspace --locked`

Exit 0, no warning (`build.log`).

### 4. `cargo test -p pero-acceptance --locked --lib --test skeleton`, five times

The target names are those of `tests/acceptance/Cargo.toml` and `notes.md`. Times are the ones the two test binaries reported.

| Run | Conditions | Exit | lib | skeleton |
| --- | --- | --- | --- | --- |
| 1 | alone | 0 | 3 passed, 0.30 s | 43 passed, 0.59 s |
| 2 | alone | 0 | 3 passed, 0.28 s | 43 passed, 0.55 s |
| 3 | alone | 0 | 3 passed, 0.30 s | 43 passed, 0.61 s |
| 4 | side by side with run 5 | 0 | 3 passed, 0.28 s | 43 passed, 0.80 s |
| 5 | side by side with run 4 | 0 | 3 passed, 0.30 s | 43 passed, 0.78 s |

All five passed, 0 failed. The outputs are in `skeleton-run-<n>.log`.

### Flaky

None.

### 5. The three inputs of F1, by hand

With `target/debug/pero` as built by points 1 and 3 (17:19). The outputs are under `target/integration-020-2/f1/`.

```text
$ pero run Demo hello            # exit 2, standard output 0 bytes
error: invalid value 'Demo' for '<SPACE>': the space name "Demo" has the character 'D' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

Usage: pero run <SPACE> <WORKFLOW>

For more information, try '--help'.

$ pero run demo Hello            # exit 2, standard output 0 bytes
error: invalid value 'Hello' for '<WORKFLOW>': the workflow name "Hello" has the character 'H' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

Usage: pero run <SPACE> <WORKFLOW>

For more information, try '--help'.

$ pero run demo "Hello World"    # exit 2, standard output 0 bytes
error: invalid value 'Hello World' for '<WORKFLOW>': the workflow name "Hello World" has the character 'H' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

Usage: pero run <SPACE> <WORKFLOW>

For more information, try '--help'.
```

Each is what M3 and section 7 ask for: exit code 2, empty standard output, the refused value in standard error, and `Usage: pero run <SPACE> <WORKFLOW>` after the error, as in the example of section 7.

Note on the method: my first loop in zsh passed `Demo hello` and `demo Hello` as one argument each, because zsh does not split words. Those two outputs were thrown away and the three inputs were run again with explicit arguments; the outputs above are from that second run. The first run did show the same `Usage` line for a single refused argument.

The other wrong usages that iteration 1 checked still exit with 2 and print `Usage` once: no command, `frob`, `run demo`, `run a b c`, `daemon x`, `wrapper x`.

### 6. Pass by hand through the binary

Folder: `/tmp/pj.Lhah`, from `mktemp -d /tmp/pj.XXXX`.

- **Setup.** `spaces/demo/pero/hello.yaml` holds the HELLO workflow of section 7 (`echo hello > hello.txt`, `timeout: 1m`), and `apps/` is empty.
- **Daemon.** Before the start, `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing. I started `target/debug/pero daemon` in the background with `env -i`, `HOME` and the five settings: `PERO_DAEMON_SPACES_ROOT=/tmp/pj.Lhah/spaces`, `PERO_DAEMON_APPS_ROOT=/tmp/pj.Lhah/apps`, `PERO_DAEMON_DATA_ROOT=/tmp/pj.Lhah/data`, `PERO_DAEMON_SOCKET=/tmp/pj.Lhah/pero.sock` and `PERO_DAEMON_PATH=/usr/bin:/bin`. `PERO_TEST_CLOCK` was not set. The process id was 95948, and `ps` showed it as `target/debug/pero daemon`. The socket file appeared with mode `srw-------` (0600, T1).
- **`pero run demo hello`.** Exit 0. Standard output was `2026-12-28T16-33-03Z_gk4m` and a line feed, standard error was empty (C1, C2).
- **Data root.** The daemon wrote exactly `runs/demo/hello/2026-12-28T16-33-03Z_gk4m/` with `workflow.yaml`, `context.json`, `run.json`, `steps/hello/state.json` and `steps/hello/result.json`, the paths of section 5.7.
- **The files compared with "The same run at its end" of section 7.**
  - `workflow.yaml` is byte for byte the space file (`cmp`), and its SHA-256 `302c93da…4322` equals `workflow_hash` in `context.json`.
  - `context.json`: format 1, `workflow_version` 1, `trigger` manual, `started_by` user `otiun`, an interval from `started_at` to `started_at`, `run_attempt` 1, empty `params`, `overridden` (`[]`, a set) and `vars`.
  - `run.json`: `status` `success`, `ended_at` set, empty `requests`.
  - `steps/hello/state.json`: `status` `success`; `invocation` with the command `echo hello > hello.txt`, `workdir` `/tmp/pj.Lhah/apps`, the host name as `machine`, and `env` with exactly `PATH=/usr/bin:/bin` and `PERO_RUN_ID=<run id>`; one attempt, number 1, `exit_code` 0, `process` `{pid 95995, start "macos:…"}`.
  - `steps/hello/result.json`: format 1, `attempt` 1, `exit` exited with code 0.
  - `apps/hello.txt` holds `hello` and a line feed.
  - Everything matches. Real time was used, so the times differ from T0, and they are in the expected order (run start ≤ attempt start ≤ result start ≤ result end ≤ attempt end ≤ run end).
- **Spaces root.** Unchanged: it still holds only `demo/pero/hello.yaml` (D6).
- **`pero run demo nope`.** Exit 1, standard output empty, standard error `pero: the workflow nope has no accepted version in the space demo` (C3, section 5.7).
- **`pero run nope hello`.** Exit 1, standard output empty, standard error `pero: no space nope is visible to the caller`, as in section 7.
- **Stopping the daemon.** One `kill 95948` with the default signal. The process ended within the wait loop, and `/tmp/pj.Lhah/pero.sock` was gone (`No such file or directory`). The daemon's standard error held exactly `<time> INFO listening on the socket /tmp/pj.Lhah/pero.sock` and `<time> INFO stopping on the signal SIGTERM`, and its standard output was empty (D3, D5). Its exit code was not read: the shell that started it had ended, so the daemon was not a child of a shell I could wait in.
- **No daemon.** After the stop, `pero run demo hello` exited with 1 and printed `pero: cannot connect to the daemon on the socket /tmp/pj.Lhah/pero.sock: No such file or directory (os error 2)` (C4).

### Frozen acceptance tests

- `git diff --exit-code cf6f9ef HEAD -- tests/acceptance/` prints nothing.
- `git diff main...HEAD --stat -- tests/acceptance/` lists exactly the 17 files of "Files to freeze" in `notes.md`. No other file there is changed.

### Failure in merged code

None.

## Processes and leftovers

- **Processes.** The only process I started by hand that outlived its command was the daemon 95948, and it ended on the one `kill`. After it, `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing.
- **Temporary folder.** `/tmp/pj.Lhah`, about 44 KB: the spaces, apps and data roots of point 6, the daemon's pid and outputs, and the client outputs. It stays in place: no `rm` was run.
- **Scratch output.** `target/integration-020-2/` in the worktree, about 140 KB: the logs and the outputs of point 5. It goes away with `cargo clean` or with the worktree.
