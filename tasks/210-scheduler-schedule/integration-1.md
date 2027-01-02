Verdict: approved

# 210-scheduler-schedule: integration tests, iteration 1

Tested head: `06315aa` on the local branch `task/210-scheduler-schedule`. The code is `f303a5e`, which sits on the merge `3bca7e1` of main `a2f0d1e`. Code review 1 approved this head. Main has not moved since `a2f0d1e`, so the branch is up to date with main.

## Findings

None. Every command below passed at its first run, on macOS and on Linux. No test failed, so nothing was rerun and nothing is flaky. This includes the known flaky twins of task 174 (`dashboard_ui` case 41, `api_server` case 51): both passed in both whole checks. No failure comes from merged code.

## Order of the runs

On both systems:

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked` ran alone, before any other test program of the acceptance crate. It passed: 1 passed, 46 filtered out.
2. Then these ran, each as its own cargo command:
   - the two programs of the task, ten rounds each;
   - each of the two once more with `-- --test-threads=1`;
   - `engine::case_68` and `engine::case_69` by name;
   - the in-process engine targets `engine_core`, `engine_adopt` and `engine_cancel`.
3. The whole check ran last.

Details of the runs:

- Every cargo command ran with `--locked`, under its own `timeout` (600 s or 900 s for one program, 2700 s or 3600 s for the check), and wrote to a file.
- In the container the commands also had `--offline` and `CARGO_NET_OFFLINE=true`.
- On the Mac, at most one test program ran at a time. The container started only after the Mac runs had ended.

## macOS (the worktree, its own `target`)

rustc 1.101.0. The system zoneinfo is version `2026f` (`/usr/share/zoneinfo/+VERSION`). `jiff` is built with `tzdb-zoneinfo`, so the tests read that database.

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-scheduler --locked`, 10 rounds | 13 passed in every round |
| `cargo test -p pero-acceptance --test scheduler_schedule --locked`, 10 rounds | 78 passed in every round, 0.31 to 0.35 s |
| `cargo test -p pero-scheduler --locked -- --test-threads=1` | 13 passed |
| `... --test scheduler_schedule --locked -- --test-threads=1` | 78 passed, 0.61 s |
| `... --test scheduler_schedule --locked engine::case_68` | 1 passed, 77 filtered out |
| `... --test scheduler_schedule --locked engine::case_69` | 1 passed, 77 filtered out |
| `engine_core`, `engine_adopt`, `engine_cancel`, one command each | 72, 116 and 109 passed |
| `scripts/check.sh` (limit 2700 s) | exit 0, `all checks passed`; 105 test programs, 5248 passed, 0 failed, 0 ignored; no `FAILED`, no `panicked at` |

After the check, `pgrep -fl "pero wrapper"` found nothing.

## Linux (one container)

The container was `pero-linux-int1-210`: image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, 12 processors, rustc 1.101.0, Bun 1.5.0 (the version in `crates/pero-dashboard/ui/.bun-version`). The zone database came from the package `tzdata` `2026f-0ubuntu0.26.04.1`; `tzdata.zi` says `# version 2026f`.

Setup:

- `docker run --rm --init --memory 12g` under an outer `timeout 7000`.
- The volumes were `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt`. The build went to `/tgt/u210i/t`.
- `--tmpfs /t:exec,mode=1777` held the home folder, the temporary folders and the copy of the tree.
- The worktree was mounted read-only at `/src`. The check writes the dashboard build into the tree, so the tree was copied to `/t/src`, leaving out `target`, `node_modules` and the dashboard `dist`.
- Root only installed `build-essential curl tzdata python3 unzip procps ca-certificates`, created the user `tester` (uid 1001) and the folder `/tgt/u210i`. Everything else ran as that user.
- None of `--privileged`, the host network, `--cap-add`, `--security-opt`, `mount` or `unshare` was used.

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-scheduler`, 10 rounds | 13 passed in every round |
| `... --test scheduler_schedule`, 10 rounds | 78 passed in every round, 0.05 to 0.06 s |
| `cargo test -p pero-scheduler -- --test-threads=1` | 13 passed |
| `... --test scheduler_schedule -- --test-threads=1` | 78 passed, 0.11 s |
| `engine::case_68`, `engine::case_69` by name | 1 passed each |
| `engine_core`, `engine_adopt`, `engine_cancel`, one command each | 72, 116 and 109 passed |
| `scripts/check.sh` (limit 3600 s) | exit 0, `all checks passed`; 105 test programs, 5245 passed, 0 failed, 0 ignored |

This is the first run of the whole workspace on Linux at this head. The check ran its full script:

- the dashboard install and `bun run check`;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets --locked -- -D warnings`;
- the build;
- `cargo test --workspace --locked --no-fail-fast`.

Both programs of the task ran inside this check as well.

The Linux check has 3 tests fewer than the Mac check. The only difference is the unit tests of `pero-platform`: 154 on Linux, 157 on the Mac. That crate has tests for one operating system only and is not part of this task, as in earlier integration reports.

At the end of the container run:

- `pgrep -fl 'pero wrapper'` found nothing.
- The home folder of the user had no `.pero` at the start or at the end.
- `cargo clean` of `/tgt/u210i/t` removed 28890 files, 17.2 GiB.
- The container ended with exit code 0 and is gone.

## Repeated runs

On each system, each program of the task ran 12 times: 10 rounds, one run with one thread, and one run inside the whole check. That makes 24 runs of each program, 48 runs in all, and every run passed. Cases 68 and 69 also ran alone by name on each system.

## Time zone database

Both systems use zoneinfo `2026f`, so the Mac and the container had the same rules for `Europe/Warsaw`. The tests that depend on that zone (cases 4, 9 to 12, 35, 37 and 41) passed on both systems. Because the two versions are equal, these runs cannot show whether a different zoneinfo version would give other fire times. For the summer-time and winter-time switches of 2026 and 2027 that the cases use, no difference between recent tzdata releases is expected.

## Cases of `test-cases.md` given to integration

None. Section 1 of `test-cases.md` has only three kinds: A (acceptance, in process), U (unit) and R (reading). No case is left for integration, and no case starts a `pero` process.

No case was tried by hand through the binary, for three reasons:

- The daemon does not run the scheduler yet: task 300 builds it in.
- The binary has no command that reaches `Scheduler` or `manual_interval`: tasks 222 and 304 do that.
- The brief forbids starting `pero` by hand.

The nearest end-to-end evidence is cases 68 and 69 through the real `pero_engine::Engine`, together with the engine targets, which all passed on both systems.

## The freeze and the diff

- `git diff --exit-code 5a037e6 HEAD -- tests/acceptance/tests/scheduler_schedule tests/acceptance/Cargo.toml` is silent.
- `git diff main...HEAD --stat` under `tests/acceptance/` names exactly the files that `notes.md` lists: the eleven files of `tests/scheduler_schedule/` and `tests/acceptance/Cargo.toml`.
- `git diff --exit-code main HEAD -- tests/acceptance/`, leaving out those files, is silent.
- Outside the task folder and `docs/open-questions.md`, the branch changes only `crates/pero-scheduler/` and `Cargo.lock`.

## Not run, and why

- No case through the binary, for the reasons above.
- No seeded faults. That is not the integration tester's job, and the brief forbids it.
- No measurement beyond what the workspace already tests inside both whole checks. The lightness budget of a daemon with the scheduler in it waits for task 300.

## Left on disk

- `target/int1-210/` in the worktree, which git ignores:
  - `logs/`: the Mac logs;
  - `mac-repeat.sh` and `count.sh`;
  - `linux/`: `outer.sh`, `root.sh`, `inner.sh`, `summary.txt` and the container logs.
  
  Only `rm` removes it.
- In the volume `pero-linux-target-137`, the empty folder `/tgt/u210i`. `cargo clean` removed its build output; only `rm` removes the folder.
- The worktree's own `target` holds the Mac build of the check and was not cleaned.
- No container, volume, image or process of this session is left. `~/.pero` did not exist at the start or at the end.

## Rules and slips

- Nothing was pushed. No `rm`, `kill` or docker removal command was run. No command was refused.
- The container used the network for `apt-get`, the Bun installer and `bun install`, as earlier container runs did. Every cargo command was offline.
- One typed search command was wrong: the shell's `grep` took `--invert-match` with `-e` patterns differently from what was meant and printed part of a log. It changed nothing. The counts above come from `count.sh`, which uses `/usr/bin/grep` and `awk`.
