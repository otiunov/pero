Verdict: approved

# Integration 1 of 117-state-probe-files

Tested: the branch `task/117-state-probe-files` at `49d945e` (code review 1 approved; development 1 at `da8fa6e`), in the worktree, and the tree that merging main `12fe303` into it gives. Nothing is pushed.

No finding. Nothing failed, on macOS or on Linux, on the branch or on the merged tree. No flaky test. No failure in merged code.

## The branch, macOS (APFS), the worktree as it stands

| Command | Result |
| --- | --- |
| `ls -d ~/.pero` at the start | No such file or directory |
| `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"` at the start | nothing |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `scripts/check.sh` | exit 0, “all checks passed”; 103 lines `test result: ok.`, 3 856 passed, 0 failed, 0 ignored |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, clean |
| `cargo build --workspace --locked` | exit 0 |

Lines `did not run` in the check, all expected on macOS: case 26 of `config_sources` and a unit test of the scan of `pero-config` (both merged code, APFS refuses a name that is not UTF-8), and case 43 (f) of this task, as the test cases say.

## Repetitions, macOS, the branch

Each target five times in a row, then four copies at once (`cargo test --locked`, script `target/it1-117/reps.sh`): 9 runs per target, 90 runs, every run exit 0, nothing failed.

| Target | Tests per run | Runs passed |
| --- | --- | --- |
| `state_commands` | 66 | 9 of 9 |
| `state_runs` | 76 | 9 of 9 |
| `state_logs` | 67 | 9 of 9 |
| `state_prune` | 73 | 9 of 9 |
| `state_workflows` | 95 | 9 of 9 |
| `state_history` | 62 | 9 of 9 |
| `ops_prune` | 93 | 9 of 9 |
| `ops_wire_prune` | 47 | 9 of 9 |
| `skeleton` | 43 | 9 of 9 |
| unit tests of `pero-state` (`--lib`) | 151 | 9 of 9 |

Every unit run of `pero-state` wrote the line `case 43 (f) did not run and gives no verdict` on macOS, as case 58 expects.

## The merged tree

The branch does not hold main `12fe303` yet. `git merge-tree --write-tree --name-only origin/main HEAD` exits 0 and prints the tree `7030ffd2961bf86f600193d7f83e0f82ff5fa5d1` with no conflict. That tree was written with `git archive` and unpacked into `target/it1-117/merged/` (it holds `CLAUDE.md` and `docs/`); the worktree was not merged.

**macOS, the merged tree:**

- `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and first: 1 passed.
- `cargo test --workspace --locked`: exit 0; 104 lines `test result: ok.`, **3 885 passed**, 0 failed, 0 ignored. The same three expected lines `did not run` as on the branch.

**Linux, the merged tree** (one container `pero-linux-it1-117-3`, `ubuntu:26.04`, kernel 7.0.12-linuxkit, `rustc` 1.101.0, 12 processors, tests as the ordinary user `pero`, id 1001, built into `/tgt/it1` of the volume `pero-linux-target-117` with `CARGO_INCREMENTAL=0`; the source mounted read-only):

| File system of `TMPDIR` | Command | Result |
| --- | --- | --- |
| ext4 (`/e/it1-117`) | `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, first | 1 passed |
| ext4 | `cargo test --workspace --locked --no-fail-fast` | exit 0; 104 lines `test result: ok.`, **3 879 passed**, 0 failed, 0 ignored |
| tmpfs (`/t`) | `cargo test -p pero-state --locked` | 151 passed (and 0 doc tests) |
| tmpfs | `cargo test -p pero-acceptance --test state_commands --locked` | 66 passed |
| overlay (`/tmp`) | `cargo test -p pero-state --locked` | 151 passed |
| overlay | `cargo test -p pero-acceptance --test state_commands --locked` | 66 passed |

3 885 on macOS against 3 879 on Linux: the six unit tests of `pero-platform` that exist on macOS only, as known. The swap tests of merged code (`platform_open`, `config_links`) passed. On Linux no line `did not run` came from this task: case 43 (f) gave its verdict in the workspace run and in both runs on tmpfs and overlay. The one line `did not run` on Linux is merged code and no failure: `pero-config: a unit test of the stamp did not run: setting the access date of a file moves its change date on this system`.

## The freeze

- `git diff --exit-code 17c176e HEAD -- tests/acceptance/`: exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: exactly the ten added files of `notes.md`, all `A`, all in `tests/acceptance/tests/state_commands/` (`creating.rs`, `interface.rs`, `logs.rs`, `main.rs`, `neighbours.rs`, `removing.rs`, `result.rs`, `support.rs`, `sweeping.rs`, `wrapper.rs`). No other file under `tests/acceptance/` changed: the harness, `tests/acceptance/Cargo.toml` and the neighbour targets have no diff against main.

## The cases of kind C

| # | Command | Result |
| --- | --- | --- |
| 57 | `cargo test -p pero-acceptance --test state_commands` | passed: 66 of 66 in each of the 9 runs on macOS (branch), in the merged run on macOS, and on Linux on ext4, tmpfs and overlay; the cases 44 and 45 ran with the built binary and a real wrapper every time |
| 58 | `cargo test -p pero-state`; `--test state_runs`, `state_workflows`, `state_history`, `state_logs`, `state_prune`, `ops_prune` | passed: 151 unit tests, and 76, 95, 62, 67, 73, 93, in each of 9 runs on macOS and in the workspace runs on both systems. No file of these targets differs from main. On macOS the line `did not run` of case 43 (f) is on standard error in every run; on Linux that part gave its verdict (ext4, tmpfs, overlay) |
| 59 | `scripts/check.sh` | green on macOS (3 856 passed) |
| 60 | `git diff --stat main...HEAD`; `git diff --exit-code main...HEAD -- Cargo.lock crates/pero-state/Cargo.toml`; search for `unsafe_code` and `target_os` below `crates/pero-state/src` | 26 files, all in section 13 of the specification (ten files of `crates/pero-state/src`, `docs/open-questions.md`, the task folder, the ten frozen files); the second command exits 0; the search finds nothing (grep exit 1) |

## The two tests with a real wrapper (cases 44 and 45)

- macOS: passed in all 9 runs of `state_commands` on the branch (four of them as copies at the same time) and in the merged workspace run.
- Linux: passed in the workspace run on ext4, in the two runs of `state_commands` on tmpfs and overlay, and in three more runs of `cargo test ... --test state_commands -- case_44 case_45` on each of ext4, tmpfs and overlay (9 runs, 2 passed each).
- At the end: `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"` find nothing on the Mac and found nothing in the container; the test folders on ext4 and tmpfs were empty after the runs.

## Not run

- `scripts/check.sh` on Linux and on the merged tree (no Bun step there): the merged tree ran `cargo test --workspace` on both systems instead, as asked. The check on Linux runs in GitHub Actions when the task is published.
- No `pero` binary was started by hand; none with `prune` among its arguments. No test ran as root.

## Process notes

- My first container, `pero-linux-it1-117-1`, was started with its output folder not mounted (my error in the `docker run` line). I stopped it with `docker stop` after about three minutes, before any test ran; it had built part of the workspace into `/tgt/it1`, which the later run reused. The second, `pero-linux-it1-117-2`, exited at once because its script path was wrong. Both were started with `--rm` and are gone. All results above come from the third, `pero-linux-it1-117-3`.
- The workspace build on Linux and the repetitions on macOS ran at the same time; nothing failed, so nothing had to be rerun.

## Leftovers

Not removed, because no session of the loop runs `rm`:

- `target/it1-117/` in the worktree, which git ignores: `merged.tar`, `merged/` (the merged tree, without build output after `cargo clean`, which removed 5.0 GiB), `reps.sh`, `reps/` (the outputs of the 90 runs), `out/` (the outputs of the check, clippy, build and the merged runs), `lin/run.sh` and `lin/out/` (a copy of `run.sh` and the outputs of the container run).
- In the Docker volume `pero-linux-target-117`: the folder `/tgt/it1`, 6.1 GB, the Linux build of the merged tree, with the empty folder `/tgt/it1/logs`.
- In the Docker volume `pero-linux-ext4`: the empty folder `/e/it1-117/`.
- `~/.pero` did not exist at the start and does not exist at the end. No image and no volume was created or removed.
