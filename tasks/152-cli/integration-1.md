Verdict: approved

# Integration 1 of 152-cli

Tested: the local branch `task/152-cli` at `4249f8c`, in the task worktree. After `git fetch origin`, `origin/main` is `e354354`, and `git merge-base --is-ancestor origin/main HEAD` exits 0: the branch holds the current main, and nothing was merged.

Nothing failed, on macOS or on Linux. No test was rerun because of a failure, and no test was flaky. No finding blocks the task; one P3 is listed below.

## What ran on macOS

On the machine of the loop (macOS, arm64), in the worktree, with its own `target` as the build folder. Outputs are under `target/it1-152/`.

| Command | Result |
| --- | --- |
| `ls -d ~/.pero`, at the start and at the end | the folder does not exist, both times |
| `df -h /System/Volumes/Data` | 54 GB free before the check and before the container, 84 GB at the end |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed, 0 failed |
| `scripts/check.sh`, whole, once | exit 0, `==> all checks passed`. 90 test programs (`Running` and `Doc-tests` headers), 117 `test result` lines, 4376 passed, 0 failed, 0 ignored |
| the same run: target `cli` | `test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| the same run: unit tests of `pero-api` | `test result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| the same run: the swap cases of `platform_walk` | every case that names `Changed` has 0 of them (cases 23 and 24 as well) |
| `cargo test -p pero-acceptance --locked --test cli`, four more times | 54 passed each time |
| the same with `-- --test-threads=1`, once | 54 passed |
| `cargo test -p pero-acceptance --locked --test skeleton` (the end-to-end skeleton: daemon, one step, one command) | 42 passed, 0 failed |
| `git diff --exit-code 1f4546d HEAD -- tests/acceptance` | exit 0: the frozen acceptance tests are unchanged |
| case 63: `git diff --name-only main...HEAD` | the files of section 9 of the specification, the three markers of D18, and `Cargo.lock` (the one line that follows from the `clap` line of `tests/acceptance/Cargo.toml`, explained in `notes.md`, “Acceptance tests”, departure 1). Nothing under `crates/pero/`, `crates/pero-api/src/stub/`, `crates/pero-api/src/server/` or `tests/acceptance/src/` |
| case 64: the search of 027 over `tests/acceptance/tests/cli`, as `test-cases.md` gives it | no match (exit 1) |
| `git diff main...HEAD --stat` under `tests/acceptance/` | only `tests/acceptance/Cargo.toml` and the ten files of `tests/acceptance/tests/cli/`, exactly the files that `notes.md` lists |

The command of case 64, as it ran:

```
git grep -n -E 'pero_exe|get_program|get_envs|current_exe' -- tests/acceptance/tests/cli
```

## What ran on Linux

One container, `pero-linux-it1-152`, image `ubuntu:26.04` (aarch64, kernel 7.0.12-linuxkit, 12 processors), started with `docker run --rm` and `timeout 14400` inside. Mounts: the worktree read-only at `/src`, the volume `pero-linux-cargo` at `/cargo` (cargo and rustc 1.101.0), the volume `pero-linux-target-137` at `/tgt` with the build folder `/tgt/u152/t`, and a tmpfs at `/t`. `build-essential`, `curl`, `tzdata`, `python3`, `ca-certificates`, `unzip` and `procps` were installed with apt. As root the script only installed these and made the user `pero` (uid 1001) and its folders; everything else ran as that user through `runuser`. The sources were copied to `/t/u152/src` without `target`, `.git`, `node_modules` and the built pages. Bun 1.5.0, the version of `crates/pero-dashboard/ui/.bun-version`, was installed, and `bun install --frozen-lockfile` and `bun run check` built the dashboard pages first, as `scripts/check.sh` does. The scripts are `target/it1-152/linux/root.sh` and `target/it1-152/linux/user.sh`; the log is `target/it1-152/linux/run.log`, and the part of the workspace test is cut out into `target/it1-152/linux/ws.txt`. The container ended by itself with exit 0, and `--rm` removed it.

| Command | Result |
| --- | --- |
| `bun install --frozen-lockfile` and `bun run check` | passed; `crates/pero-dashboard/pages/dist/index.html` was written |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0, no warning |
| `cargo test --workspace --locked --no-fail-fast` | exit 0. 90 test programs, 117 `test result` lines, 4373 passed, 0 failed, 0 ignored |
| the same run: target `cli` | `test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| the same run: unit tests of `pero-api` | `test result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| the same run: target `skeleton` | 42 passed |
| the same run: swap cases of `platform_walk` | no case answered `Changed`. Cases 23 and 24 did not run, by their own rule: “the volume of the temporary folder tells case apart” and “no second path to the temporary folder” (the temporary folder is a tmpfs) |
| `cargo test -p pero-acceptance --locked --test cli`, three more times | 54 passed each time |
| `cargo clean` of `/tgt/u152/t` | `Removed 22294 files, 11.3GiB total` |

The difference of three tests between the two totals is in targets of other tasks that have cases for one system only; nothing of this task differs between the systems.

Observation, not a finding: at the end the script counted 327 lines of `ps -eo pid,stat,comm` with a state that begins with `Z`. The container had no init process (`--init` was not given), so the orphans that tests of the workspace leave on purpose (a step that outlives its daemon or wrapper) are not reaped. This task starts no process except `pero run` through `Sandbox::pero`, whose processes the test process waits for.

## What integration adds beyond the check

- **`pero run --json` through the binary.** The six cases 47 to 52 start the binary that the check built, through `Sandbox::pero`, against the stub (47 to 50) and against the canned dispatch (51). They passed in every run above, on both systems: nine times on macOS and four times on Linux.
- **The binary by hand, without a daemon.** Three runs of `target/debug/pero` with a cleared environment, `HOME` and `PERO_DAEMON_SOCKET` pointing to paths under `target/it1-152/` that do not exist. No daemon was started, `prune` was not run, and nothing was created (both paths still do not exist afterwards):
  - `pero run --help`: exit 0; the help names `--json` with “Print the answer of the daemon as one line of JSON, for a script”. See P3-1.
  - `pero run demo hello --json`: exit 1, standard output empty, standard error the one line `pero: cannot connect to the daemon on the socket <the path>: No such file or directory (os error 2)`, which names the socket as E1 says.
  - `pero run --json=true demo hello`: exit 2, standard output empty, `error: unexpected value 'true' for '--json' found; no more were expected` and the usage line (G6, G7). `pero run --json demo -j hello`: exit 2, `error: unexpected argument '-j' found` (5.1, no short option).
- **The skeleton daemon and the version check.** Read, not run: the daemon of the binary (`crates/pero/src/backend.rs`) answers `daemon_status` with `unavailable`, so `Client::daemon_version` gives `None` against it and a `pero run` that meets an answer that does not read says `Unreadable`, never “the daemon has to be restarted”. That the two ends name one version text stays open until a daemon answers `daemon_status` (code review 1, point 8).
- **Not run, because they belong to task 166:** the four commands `status`, `reload`, `secrets` and `vars` as processes of the binary (they are not wired yet and ran only in the test process, in the target `cli` and the unit tests); a closed pipe on standard output (section 13, the note for 300); and the error line of the binary through `safe_text` (section 13, code review 1, P3-1).

## Findings

**P3-1. The help of `pero run` still says only that it prints the run id.** `spec.md`, 5.8 and RN2: with `--json` the command prints the answer of `run_start`. `pero run --help` and the command list of `pero --help` show the line “Starts a run of a workflow and prints its run id”, which is the doc comment of the variant `Run` in `crates/pero/src/main.rs`. The option line below it is right, so a person is not misled for long, and this task may not touch the crate `pero` (D2). For 166, which changes that file: the line could say that `--json` prints the answer.

## Failures

None. No command failed, and nothing was rerun.

## Flaky

None.

## Failure in merged code

None.

## Left behind

- Under `target/it1-152/` in the worktree, which git ignores, about 2 MB: `check.txt`, `case67.txt`, `case63.txt`, `cli-1.txt` to `cli-4.txt`, `cli-5-serial.txt`, `skeleton.txt`, `hand-help.txt`, `hand-nodaemon.out`, `hand-nodaemon.err`, `hand-value.out`, `hand-value.err`, `hand-short.out`, `hand-short.err`, and `linux/` with `root.sh`, `user.sh`, `run.log` and `ws.txt`. Only `rm` removes them.
- In the Docker volume `pero-linux-target-137`: the folder `/tgt/u152`, whose build folder `cargo clean` cleared. The container is gone.
- `cargo clean` was not run on the worktree's own `target`, which holds the build of the check.
