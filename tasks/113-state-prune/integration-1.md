Verdict: approved

# Integration tests 1 of 113-state-prune

Branch `task/113-state-prune` at c14ef57 (code review 2, approved), in the worktree `.worktrees/113-state-prune`, clean tree. The branch holds main 5fd30e1; main is 29ab853, one wording-only merge later, and was not merged here. Everything ran on macOS (Apple silicon, APFS), as the user that owns the worktree and the temporary folders, never as root. Nothing ran on Linux. Logs are under `target/it1-113/` of the worktree.

No test failed, none was flaky, and no run left anything behind. There is no finding of level P0, P1 or P2.

## What ran

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` on the clean tree, once (case 69) | Exit 0, `==> all checks passed`. 2 724 passed, 0 failed, 0 ignored over 60 test binaries. `pero-state` unit tests 138 passed; `state_prune` 73 passed; `skeleton` 43 passed. Log: `check.log` |
| 2 | The built binaries of `state_prune` and of the `pero-state` unit tests, each ten times with default threads and ten times with `--test-threads=1`, each under `perl -e 'alarm shift; exec @ARGV' 300`, from the package folder as Cargo runs them | 40 runs, all exit 0, every run the same counts: `state_prune` 73 passed, `pero_state` 138 passed, 0 failed. Logs: `flaky/` |
| 2 | Copies of the binaries at once, each under the alarm: 4 copies of `state_prune`; 8 copies; 4 of `state_prune` with 4 of `pero_state`; 8 with 8 | 36 runs, all `ok`, 73 and 138 passed each, 0 failed. Logs: `parallel/` |
| 3 | `cargo test -p pero-acceptance --test state_runs --test state_workflows --test state_history --test state_logs --test skeleton`, three times (case 71, with the skeleton) | Exit 0 each time, the same counts each time: `state_runs` 76, `state_workflows` 95, `state_history` 62, `state_logs` 67, `skeleton` 43 passed, 0 failed. Logs: `others-1.log` to `others-3.log` |
| 3 | `cargo build --workspace --locked` | Exit 0. Log: `build-locked.log` |
| 4 | `cargo test -p pero-acceptance --test state_prune` (case 70) | Exit 0, 73 passed. The test names hold the case numbers 1 to 55, 85 and 86: all 57 cases of kind A. Log: `case70.log` |
| 4 | `cargo test -p pero-state` | Exit 0, 138 passed. Log: `unit.log` |
| 4 | Cases 72, 73, 74, 75 and 94 of kind C | As expected; below. Log: `kind-c.log` |
| 5 | The freeze | Unchanged; below |
| 6 | Leftovers in `$TMPDIR` and processes | None; below |

Every run of the unit tests writes, as the test cases foresee for macOS: `case 92 DID NOT RUN and gives no verdict: the file system of this system (Macos) refuses a name that is not UTF-8: Illegal byte sequence (os error 92)`. Case 92 is counted among the passed tests but gave no verdict here. The same kind of line comes from case 53 of 114 and from two tests of `pero-config`, which are not of this task.

### The cases of kind C

- 72: `git diff --exit-code origin/main...HEAD -- tests/acceptance/src tests/acceptance/Cargo.toml` and the four targets `state_runs`, `state_workflows`, `state_history`, `state_logs`: no difference (exit 0). `origin/main` and local `main` are both 29ab853.
- 73: `git diff --exit-code origin/main...HEAD -- Cargo.lock crates/pero-state/Cargo.toml`: no difference. `git diff --stat origin/main...HEAD -- crates` names ten files, all in `crates/pero-state/src`: `error.rs`, `file.rs`, `file/blocking.rs`, `file/history.rs`, `file/io.rs`, `file/layout.rs`, `file/prune.rs`, `file/prune/tests.rs`, `lib.rs`, `prune_store.rs`.
- 74: outside the files named `tests.rs`, the removals and renames of the crate are three, all in `src/file/io.rs`: `fs::remove_file` (line 337), `fs::rename` (503), `fs::remove_dir_all` (522). On main the one match outside the tests is `src/file/io.rs:217`, as the case says.
- 75: no match of `kill`, `signal`, `SystemTime`, `Instant`, `Command`, `take_run` or `write_atomic` in `src/file/prune.rs` and `src/prune_store.rs`, not even in a comment.
- 94: outside the files named `tests.rs`, `current_uid` and `MetadataExt` appear only in `src/file/io.rs` (lines 18 and 603). On main the command gives no match.

### The freeze

- `git diff --exit-code 38dd93b HEAD -- tests/acceptance/tests/state_prune`: no difference (exit 0).
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`, and the same against `main`: exactly the ten added files of `notes.md`, `tests/acceptance/tests/state_prune/` `interface.rs`, `logs.rs`, `main.rs`, `oldest.rs`, `removing.rs`, `scenes.rs`, `size.rs`, `standing.rs`, `support.rs`, `sweeping.rs`, each `A`. No other file under `tests/acceptance/`.
- No manifest and no lock file changed: `git diff --name-status origin/main...HEAD -- '*Cargo.toml' Cargo.lock` is empty.

### Leftovers

- `$TMPDIR` (`/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/`) had 344 entries (with `.` and `..`) before the first run and 344 after the last, and `diff` of the two name lists is empty: no entry appeared and none went away during these runs, over 46 starts of the `state_prune` binary and 34 of the `pero-state` unit tests, among them every run of case 36. The two known folders of the acceptance test author (`.tmpNtHqBD`, `.tmprUbiOJ`) and the six of another task (`.tmp7dqJ3B`, `.tmprvBqUS`, `.tmp1Edcgr`, `.tmpkjX0K0`, `.tmp3wGfMY`, `.tmprD7dD8`) are still there, as before; they are not from this session. The other `.tmp*` entries in the list were there before the first run too.
- No command hit its time limit and no alarm fired. `pgrep -fl state_prune` and `pgrep -fl pero_state` find nothing at the end.
- No file of the repository differs from c14ef57 but this report. The scratch files are in `target/it1-113/` (ignored by git): the two lists of `$TMPDIR`, the logs, and the two scripts `flaky.sh` and `parallel.sh` that start the built binaries under the alarm and remove nothing.

## What did not run, and why

- **Kind I cases.** `test-cases.md` has none: nothing of this task can be reached through the binary before 230, and the cases with a cleanup beside a running daemon belong to 230 and 301. Following the rules of this step, I wrote no probe and pointed no removal function at any path, so nothing was tried by hand.
- **Linux.** Nothing ran on Linux here. The first Linux run will be the check of the pull request. The code reviewer names these expectations as at risk there, in this order: unit case 92 (names that are not UTF-8, which gives no verdict on macOS and gives one on Linux); `on_disk` in unit case 65 and frozen case 85 (APFS reports no blocks for folders and links, while ext4 and others do); frozen case 36 (a folder of mode 555 that the user of the test cannot write into).
- **Root or another user.** Nothing ran as root or as another user. So the refusal of `NotOwner` for another real user (PG7, D21) was seen only as unit case 91 stages it, and frozen case 36 was seen only for a user that is not root (as root it fails by design).

## Flaky

None. All 46 runs of `state_prune` and 34 runs of the `pero-state` unit tests across the check, the repeated runs, the runs at once and the Cargo runs gave the same result.

## Failure in merged code

None.

## What a person who runs `pero prune` may be surprised by

These follow from the specification and are not findings; they are here so that 230 and its documentation can name them.

- **Only the owner of the data root can remove.** Run as root, or as any user that does not own the data root, the three removing methods answer `NotOwner` and do nothing (PG7, D21; assumption A16). A `sudo pero prune` will refuse.
- **A read-only folder in a run's output makes the run disappear without freeing the space.** The run folder is renamed to `.<run id>.removed` first, so every reader stops seeing it, and then the tree removal fails on the folder it may not write into (frozen case 36). The store changes no mode (D13), so every later sweep counts that failure again until someone gives the folder its write bit back. Steps that leave read-only folders behind (some package managers and build tools do) will cause this.
- **Hidden leftovers keep using space between sweeps.** A parked folder `.<run id>.removed` is not in `old_runs` or a run listing, but it is in `runs_size` until a sweep removes it.
- **Young leftovers are kept for an hour.** A run folder without `run.json`, a damaged run folder and a temporary marker file are removed only when the start time in their run id is at least `PRUNE_GRACE`, one hour, before `now` (D7, D9). Parked folders are removed by a sweep at any age.
- **Empty folders stay.** After the last run of a workflow or space is removed, its workflow and space folders stay as empty folders (PR8), and they count as entries in the size.
- **Removing logs keeps everything else.** `remove_run_logs` removes only `attempt-<n>.log` and its temporary form in the step folders; results, outputs and states stay (PL3).
- **What is not of the layout is never removed.** Foreign entries in `runs`, runs behind a link and runs whose state is of a newer format or names another place are counted or kept as blocked, never removed, however old (PO6, PS6, PN3).
- **A run reused by a rerun can be removed** while the later run that reuses its output still works (D22; assumption A10, for the person).
- **The space on disk depends on the file system.** On APFS folders and links report no blocks, so the `on_disk` of a run there is the blocks of its files alone; on Linux the same tree weighs more (D16, A9).
