Verdict: approved

# 174-api-answer-cut-flaky: integration 1

Integration, iteration 1, of the head `548c9a5` of the task branch (main `80a1c1c` is an ancestor). The task has no product code: the branch changes case 51 of `api_server` and case 41 of `dashboard_ui` as `frozen-change.diff` has it. The runs are those that the specification, section 9.2, gives the integration tester: rows 1, 3, 4 and 5, which are the test cases 3, 5, 6, 10 and 19 to 22.

No finding. No run failed in case 51 or in case 41, on macOS or on Linux. Row 4 showed the old failure on the scratch copy of main: 7 failures of case 51, each `4194399 bytes`, in 1 600 runs. The branch had none in its 1 600 runs with the same recipe. Two other failures came up, and neither counts against this task: case 03 of `api_server` (the known flaky test of task 176) failed once in 1 600 runs and passed on its rerun, and case 19 of `dashboard_ui` failed in 40 runs because of how I set up the build folder, not because of the product or the tests (see "Failures that are not findings").

## Preconditions

- `git diff --exit-code c77f7b2 HEAD -- tests/acceptance/tests/api_server/time_limits.rs tests/acceptance/tests/dashboard_ui/time_limits.rs` ended with 0: the two frozen files are as the freeze recorded them.
- `git diff --stat main...HEAD` names only the two files under `tests/acceptance/`, at 20 and 17 changed lines (17 and 3, 12 and 5), plus `docs/open-questions.md` and the files of the task folder. Nothing under `crates/` or `scripts/`, no `Cargo.toml` and not `Cargo.lock`. The acceptance files are the two that `notes.md` lists.
- `ls -d ~/.pero` at the start and at the end: no such folder. No `pero` binary was started by hand and `pero prune` was never started.

## Row 1, macOS, in the worktree

| Log (`target/it1-174/logs/`) | Test case | Command | Result |
| --- | --- | --- | --- |
| `01-case67.log` | 3 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 46 filtered out |
| `04-api-alone-seq.log` | 5 | `cargo test -p pero-acceptance --test api_server --locked` | 48 passed, 0 failed; case 51 among them |
| `05-ui-alone-seq.log` | 6 | `cargo test -p pero-acceptance --test dashboard_ui --locked` | 49 passed, 0 failed; case 41 among them |
| `06-check.log` | 10 | `scripts/check.sh` | Ended with 0; the last line is `==> all checks passed`. 113 lines `test result: ok.`, none that is not ok, and no line with `FAILED` or `panicked` (`06-check-results.txt`). The targets with 48 and 49 tests passed |

The first time, the two targets ran at the same time (`02-api-alone.log`, `03-ui-alone.log`, 48 and 49 passed), because I sent both commands in one batch. They were then run again one after the other, which is the table above.

Free space before the check: 47 GB.

## Row 3, macOS, in the worktree (test case 19)

- `cargo test -p pero-acceptance --test dashboard_ui --locked`: 24 runs in six rounds of four, each as its own background command (`10-ui-x4-01.log` to `-24.log`). All 24 gave 49 passed and 0 failed, with case 41 `ok` in each.
- `cargo test -p pero-acceptance --test api_server --locked`: 12 runs in three rounds of four (`11-api-x4-01.log` to `-12.log`). All 12 gave 48 passed and 0 failed, with case 51 `ok` in each.

That is no failure of case 41 or case 51, and no failure of any other case. The 24 runs of `dashboard_ui` took a few minutes, far below 100 runs a minute. The result lines are collected in `12-row3-results.txt`.

## Rows 4 and 5, Linux in a container (test cases 20 to 22)

The container was `pero-linux-it1-174`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit`, aarch64, 12 processors, rustc 1.101.0. It ran with `--rm --init`, the volumes `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt`, a tmpfs at `/t`, and the worktree mounted read-only. Only the packages were installed as root (`build-essential curl ca-certificates procps tzdata`). Every cargo command ran as the user 1001 with `--locked --offline`, in the build folder `/tgt/u174i`. The kernel settings were read and not changed: `wmem_default` 212 992, `wmem_max` 4 194 304, `tcp_wmem` 4 096 16 384 4 194 304, `tcp_rmem` 4 096 131 072 33 554 432. Each tree was a `git archive` tar made on the Mac and unpacked inside the container: M is main at `bffecbd`, B is the head `548c9a5`. On each tree, case 67 of `ops_wire_prune` passed alone before any other command of the acceptance crate. Free space before the first container run was 43 GB, and 41 GB before the second.

**Container run 1** (`target/it1-174/linux/`, scripts `root.sh` and `user.sh`, log `run.log`, summary `failures.summary.log`):

| Row | Series | Runs | Failed runs | Case 51 | Case 41 | Other failures |
| --- | --- | --- | --- | --- | --- | --- |
| 4 | M, whole `api_server`, 400 rounds of four at once | 1 600 | 7 | **7**, each at `tests/acceptance/tests/api_server/time_limits.rs:95:5` with `4194399 bytes` (runs 108.2, 154.4, 181.4, 193.3, 242.1, 322.2, 332.3) | – | none |
| 5 | B, whole `api_server`, 400 rounds of four at once | 1 600 | 1 | 0 | – | 1 of `socket_file::case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts` (run 220.4), see "Flaky" |
| 5 | B, whole `api_server`, one at a time | 40 | 0 | 0 | – | none; 48 passed in each |
| 5 | B, whole `dashboard_ui`, one at a time | 40 | 40 | – | 0 (40 `ok`) | 40 of `pages::case_19_the_table_of_the_pages_is_what_the_folder_of_the_pages_holds`, a fault of my setup; not counted, and the series was run again in container run 2 |

The 1 600 runs of M took 1 minute 44 seconds and those of B took 1 minute 50 seconds. The test binary of B (`api_server-892eb8876126ef97`) is not the one of M (`api_server-797d516dd4ddf0c2`): B compiled `pero-api`, `pero-dashboard` and `pero-acceptance` from its own tree.

**Container run 2** (`target/it1-174/linux2/`): only B, in the build folder that `cargo clean` of run 1 had emptied (it was empty at the start, `kernel.log`), with the built pages in place before the first build:

| Row | Series | Runs | Failed runs | Case 41 | Other failures |
| --- | --- | --- | --- | --- | --- |
| 5 | B, whole `dashboard_ui`, one at a time | 40 | 0 | 0 (40 `ok`) | none; 49 passed in each |
| – | B, case 03 of `api_server` by its exact name, once: the rerun of run 220.4 | 1 | 0 | – | passed |

The 40 runs of `dashboard_ui` took 5 to 6 seconds in each container run, with about two minutes between the two series: far below 100 a minute.

**So for row 5:** no failure of case 51 in the 1 600 runs four at once, and no failure of case 51 or case 41 in the runs one at a time (40 of `api_server` with 48 passed, 40 of `dashboard_ui` with 49 passed). **For row 4:** the old failure came, 7 in 1 600, the same count the design had with this recipe (7 of 1 600).

## Flaky

- `socket_file::case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts` of `api_server`, on B, in run 220.4 of the 1 600 runs four at once, 1 time in 1 600. It panicked at `tests/acceptance/src/daemon.rs:67:17`: `the daemon has ended before it answered a request, with the exit code 1; its standard error:` … `pero: cannot listen on the socket /t/tmp/.tmpvFmFuW/pero.sock: another process is listening on it` (`linux/FAILED-b-api-x4-220.4.log`). The rerun by its exact name passed (`linux2/b-case03-rerun.log`, `1 passed`). This is the known flaky test of task 176 and the fourth way in the specification, 8.4. It does not touch case 51 or case 41 and is not counted against this task. It did not fail on M in the 1 600 runs there, and never one at a time.

## Failures that are not findings

- **Case 19 of `dashboard_ui` in container run 1, 40 of 40 runs**: `tests/acceptance/tests/dashboard_ui/pages.rs:91:5`, ``assertion `left == right` failed: `pages_built()` and whether /t/b/src/tests/acceptance/../../crates/pero-dashboard/pages/dist/index.html is a file``, `left: false`, `right: true`. The cause is how I set up the runs. A `git archive` tree has no built pages, because they are build output that git ignores, so the script copied `crates/pero-dashboard/pages/dist` from the worktree into B, where `scripts/check.sh` had just built it from the branch's own ui. The copy happened when the container started. M and B shared one build folder, and Cargo gives the crates of the workspace the same place there for both trees. The build script of `pero-dashboard` had last run for M, after the copy. It watches `pages` by the dates of its files, and those dates were older than that run, so Cargo did not run it again for B. B then embedded the page "not built" while `dist` was on disk. Case 41 passed in all 40 of those runs. In container run 2, B was built alone in an empty folder with `dist` in place before the first build, and all 40 runs passed, case 19 included. This is not a fault of the product or of the tests.

## What I did not run or could not verify

- Rows 2 and 6, and the seeded faults, are not the integration tester's (section 10).
- Nothing ran on Linux on x86-64; row 6, the check of the pull request, is the first run there.
- The result lines of the whole check were picked out with `grep` into `06-check-results.txt` and read there. The whole log of 6 609 lines was not read line by line. No line matched `FAILED` or `panicked`; the 27 matched lines that are not result lines are test names that begin with `result` and end in `ok`. The exit code 0 of a script that runs `cargo test --no-fail-fast` under `set -e` backs that.
- No case of the test cases was tried by hand with the built binary. Both cases run their servers inside the test process, and the test cases say that no case starts the `pero` binary by hand.

## Leftovers

Nothing of this run can be removed without `rm`, so it stays:

- `target/it1-174/` in the worktree, which git ignores: `logs/` (the macOS logs), `linux/` and `linux2/` (scripts, logs, `FAILED-*.log` files), and the tars `main-bffecbd.tar` and `branch-548c9a5.tar`.
- In the Docker volume `pero-linux-target-137`, what `cargo clean` left of `/tgt/u174i`. Each container run ended with `cargo clean` of that folder (3.0 GiB and 2.3 GiB removed).

No container is left: both were started with `--rm` and ended by themselves. The build output of the worktree was not touched. Free space at the end: 41 GB.

## Refused commands

None.

## Slips and deviations

- The first two runs of row 1 went at the same time, as said above. They were repeated one after the other.
- I read the end of `01-case67.log` once with `tail`, and picked result lines out of logs with `grep` into files under `target/it1-174/`, which I then read with the Read tool.
- `tzdata` was installed in the container beside the packages the brief names, as the design's containers did.
- B was a `git archive` of the head, not a copy of the worktree, plus the built pages copied from the worktree (the setup fault above). In run 2, B was built alone.
- Rows 4 and 5 ran in two container runs, not one. The second repeated only the 40 runs of `dashboard_ui` and the rerun of case 03.
- The outer limit was `timeout 3600` around `docker run` on the Mac and `timeout 3300` around the script inside the container. Each single cargo run had `timeout 300`.
