Verdict: approved

# 136-config-open: integration 1

Integration iteration 1, run on 2026-12-30 and 2026-12-31 in the task worktree, on the local branch `task/136-config-open` at `40892cb`, with a clean tree. The branch holds main `a3b1d79`, which is also `origin/main`. Scratch output is under `target/it1-136/` of the worktree.

No test failed, nothing was flaky, and there is no finding. No source or test file was changed.

## What ran, and the results

### macOS (Darwin 27.3 on arm64, 12 processors, APFS, the ordinary user 502)

The machine was loaded by other sessions throughout: load averages of 5 to 8 at the start and 15 to 24 during case 62.

| What | Result |
| --- | --- |
| `scripts/check.sh` (item 1, case 61) | `all checks passed`, exit 0. **3 378 tests in 68 lines** `test result: ok. N passed`; no line `test result: FAILED`. The only `did not run` lines are those of merged code that main has too: `config_sources: case 26 did not run: the file system refuses a name that is not UTF-8 (part a, on Macos)` and the matching unit test of the scan of `pero-config`. Neither belongs to `config_open` or to this task. `pero-config` unit tests: 99 passed |
| Case 62: the test program of `config_open`, built with `cargo test -p pero-acceptance --test config_open --locked --no-run`, run 20 times under `perl -e 'alarm shift; exec @ARGV' 600`, output in `target/it1-136/mac62/run-N.out` and `.err` | **20 of 20 runs passed**, each `31 passed; 0 failed` in 30.6 to 62.9 seconds. Each run wrote exactly the 13 lines `2 of 2 rounds passed` for the cases 20 to 23 and 30 to 38, and no other line. **No line holds `did not run` or `did not check`, in any of the 20 runs** |
| Item 3: `config_main`, `config_spaces`, `config_secrets`, `config_access`, `config_sources`, `platform_open`, `preflight_layers`, three times each with `cargo test -p pero-acceptance --test <target> --locked` | All 21 runs passed: 62, 72, 64, 42, 60, 30 and 105 tests, every time |
| Item 5: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning |

The lines of one run of case 62 (run 20):

```text
config_open: case 20: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 14200 moves, 19849 times the value made-up-one of r1/a.env, 20151 times the value made-up-two of r2/b.env
config_open: case 21: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 13249 moves, 20133 times the bytes one of r1/files/a, 19867 times the bytes two of r2/files/b
config_open: case 22: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3052 moves, 8267 times the value made-up-good of the file good.env itself, 31733 times OpenToOthers with the mode 0644 of wide.env behind the link
config_open: case 23: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3668 moves, 9371 times the bytes one of the file itself, 30629 times the bytes two of the file behind the link
config_open: case 30: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 9081 moves, 19296 times the value made-up-good of good.env, 20704 times OpenToOthers with the mode 0644 of wide.env
config_open: case 31: 2 of 2 rounds passed; the numbers of the reader: 100000 calls returned, 25533 moves, 49874 times the value made-up-one of r1/prod.env, 50126 times the value made-up-two of r2/prod.env
config_open: case 32: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3618 moves, 19843 times the value made-up-one of r1/prod.env, 20157 times the value made-up-two of r2/prod.env
config_open: case 33: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3630 moves, 18334 times the value made-up-good of good.env, 21666 times OpenToOthers with the mode 0644 of wide.env
config_open: case 34: 2 of 2 rounds passed; the numbers of the reader: 63701 calls returned, 2006 moves, 10357 times the value made-up-good of good.env, 53344 times NotAFile for the named pipe
config_open: case 35: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 10679 moves, 20024 times the bytes one of files/one, 19976 times the bytes two of files/two
config_open: case 36: 2 of 2 rounds passed; the numbers of the reader: 100000 calls returned, 24718 moves, 50130 times the bytes one of r1/space/src/pero/a.yaml, 49870 times the bytes two of r2/space/src/pero/a.yaml
config_open: case 37: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3673 moves, 20073 times the bytes one of r1/space/src/pero/a.yaml, 19927 times the bytes two of r2/space/src/pero/a.yaml
config_open: case 38: 2 of 2 rounds passed; the numbers of the reader: 60338 calls returned, 2022 moves, 11052 times the bytes one of files/one, 49286 times NotAFile for the named pipe
```

### Linux (case 63, items 3 and 6)

One container, `pero-linux-136i-1`, started detached with `docker run -d --rm`, the image `ubuntu:26.04`, and `timeout 10800` inside. It mounted the worktree read-only at `/src`, the scratch folder `target/it1-136/linux` at `/out`, the volumes `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` and `pero-linux-target-136` at `/tgt`, and a tmpfs at `/t`. The setup ran as the root of the container: `apt-get` of `ca-certificates curl build-essential tzdata python3 util-linux`, `useradd pero`, and the folder `/e/it1-136`, emptied at the start. Everything else ran as the user `pero` (id 1001) through `runuser`, with `rustc 1.101.0`, the build in `/tgt/it1-136`, and `TMPDIR` on subfolders of `/e/it1-136`. The script is `target/it1-136/linux/run.sh` and its log is `run.log` beside it. It ran from 22:31:04 to 22:52:57 UTC and ended with `runner exit 0`. At the end it emptied `/e/it1-136` and removed it with `rmdir`, and the log has that line.

The system: `Linux 7.0.12-linuxkit`, 12 processors, and `/e ext4 /dev/vda1[/docker/volumes/pero-linux-ext4/_data] rw,relatime,discard`.

| What | Result |
| --- | --- |
| Case 63: the test program of `config_open`, 10 runs one after the other with `TMPDIR=/e/it1-136/seq` | **10 of 10 runs passed**, each `31 passed; 0 failed`, in 72.8 to 85.9 seconds. Each run wrote the line of the system with `processors 12` and `type ext4`, and 13 lines `20 of 20 rounds passed`. No line holds `did not run` or `did not check`. The load inside the VM was 1.6 to 4.2 during these runs |
| Four copies of the test program at once, 3 rounds, each copy with its own `TMPDIR` on ext4 (`/e/it1-136/parN`) | **12 of 12 runs passed**, each `31 passed; 0 failed`, in 94.7 to 103.6 seconds. Each run wrote the line of the system with `type ext4` and 13 lines `20 of 20 rounds passed`, with no `did not run` and no `did not check`. Load 7.5 to 9.5. So 52 swap cases with 20 rounds each ran four at a time on ext4, on 12 processors |
| `cargo test -p pero-config --locked`, `TMPDIR` on ext4 | 99 passed |
| Item 3, once each, `TMPDIR` on ext4: `config_main`, `config_spaces`, `config_secrets`, `config_access`, `config_sources`, `platform_open`, `preflight_layers` | All passed: 62, 72, 64, 42, 60, 30 and 105 tests |
| Item 6: `cargo test --workspace --locked --no-fail-fast`, `TMPDIR` on ext4 | Exit 0. **3 378 tests in 68 lines** `test result: ok`, the same count as on macOS, with no failed line. One `did not run` line, from a unit test of the stamp in `crates/pero-config/src/sources.rs`, which main has unchanged (`setting the access date of a file moves its change date on this system`): it is merged behaviour, not a finding |

The lines of one run of case 63 (run 1):

```text
config_open: the system: kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/it1-136/seq/.tmpLBomNd; its mount /e, type ext4, source /dev/vda1, options rw,relatime
config_open: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1391100 moves, 205367 times the value made-up-one of r1/a.env, 194633 times the value made-up-two of r2/b.env
config_open: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1275304 moves, 198818 times the bytes one of r1/files/a, 201182 times the bytes two of r2/files/b
config_open: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 181535 moves, 209814 times the value made-up-good of the file good.env itself, 190186 times OpenToOthers with the mode 0644 of wide.env behind the link
config_open: case 23: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 180865 moves, 176019 times the bytes one of the file itself, 223981 times the bytes two of the file behind the link
config_open: case 30: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 759757 moves, 321066 times the value made-up-good of good.env, 78934 times OpenToOthers with the mode 0644 of wide.env
config_open: case 31: 20 of 20 rounds passed; the numbers of the reader: 1000000 calls returned, 2323574 moves, 525815 times the value made-up-one of r1/prod.env, 474185 times the value made-up-two of r2/prod.env
config_open: case 32: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 174876 moves, 199583 times the value made-up-one of r1/prod.env, 200417 times the value made-up-two of r2/prod.env
config_open: case 33: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 816468 moves, 98559 times the value made-up-good of good.env, 301441 times OpenToOthers with the mode 0644 of wide.env
config_open: case 34: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 808937 moves, 162176 times the value made-up-good of good.env, 237824 times NotAFile for the named pipe
config_open: case 35: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 872391 moves, 203837 times the bytes one of files/one, 196163 times the bytes two of files/two
config_open: case 36: 20 of 20 rounds passed; the numbers of the reader: 1000000 calls returned, 1859599 moves, 502284 times the bytes one of r1/space/src/pero/a.yaml, 497716 times the bytes two of r2/space/src/pero/a.yaml
config_open: case 37: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 132947 moves, 199877 times the bytes one of r1/space/src/pero/a.yaml, 200123 times the bytes two of r2/space/src/pero/a.yaml
config_open: case 38: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 792108 moves, 191949 times the bytes one of files/one, 208051 times NotAFile for the named pipe
```

### Command cases and the freeze

| Case | Command | Result |
| --- | --- | --- |
| 60 | `git diff main...HEAD -- Cargo.toml tests/acceptance/Cargo.toml` | Prints nothing |
| 60 | `git diff main...HEAD -- Cargo.lock crates/pero-config/Cargo.toml` | One added line in each: `"pero-platform",` in the entry of `pero-config`, and `pero-platform = { workspace = true }` |
| 60 | `cargo tree -p pero-config --edges normal --depth 1` | Six lines below the crate: `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror`, `toml` |
| 60 | `cargo tree -p pero-config --edges normal`, searched for `pero-workflow`, `pero-access`, `log`, `clap` | No hit |
| 61 | `scripts/check.sh`; `git diff --stat main...HEAD -- tests/acceptance` | The check passes (above). The diff names the nine new files below `tests/acceptance/tests/config_open/` and nothing else |
| 64 | `grep -rn "unsafe_code\|target_os\|libc" crates/pero-config/src` | Prints nothing |
| 64 | The search for `fs::metadata`, `.metadata()`, `File::open`, `OpenOptions`, `canonicalize`, `read_dir`, `.exists()`, `try_exists`, `LastLink::Follow` in `src/secrets.rs` above line 296 and `src/links.rs` above line 415, the first `#[cfg(test)]` of each | Prints nothing |
| 65 | `git diff --stat main...HEAD` | 85 files. All of them are in section 10 of the specification, or are files of the design and review steps that section 10 names (`amendments.diff`, `notes.md`, `probe/`, `spec.md`, `test-cases.md`, the two design reviews, code review 1), or are the nine files of `config_open`, with one exception: `docs/open-questions.md`. This is **the known departure**. The designer changed the section `## 136-config-open` in both design iterations. The developer's one commit to the file, `04504e2`, adds 6 lines and removes none, on the main session's instruction, and `notes.md` (“Departures from the specification”) and code review 1 record it. No other file lies outside section 10 |
| Freeze | `git diff --exit-code 2747507 HEAD -- tests/acceptance/tests/config_open/` | Prints nothing, exit 0 |
| Freeze | `git diff --name-status origin/main...HEAD -- tests/acceptance` | Only the nine added files (`A`) of `config_open`: `main.rs`, `owner.rs`, `refusals.rs`, `secrets.rs`, `support.rs`, `support/pipe.rs`, `support/swap.rs`, `swapped.rs`, `workflow.rs`. These are the files that `notes.md` lists |

### By hand through the binary

Not possible. The `pero` binary has the commands `daemon`, `run` and `wrapper`, and none of them reads a secrets file or a workflow file through `pero-config` yet. The task's behaviour reaches merged code only in `pero-preflight`, which `preflight_layers` exercises, in process, on both systems (above). The acceptance target `config_open` is the end-to-end exercise of the cases of `test-cases.md`.

## Failures

None.

## Flaky

None. No test failed in any run, and no run was repeated to make it pass.

## Failure in merged code

None. Two `did not run` lines come from tests of merged code: case 26 of `config_sources` on macOS, and one unit test of the stamp of `pero-config` on Linux. Main has both lines unchanged. They are the tests' own declared skips for these file systems, not failures.

## What was not run

- Nothing ran as the user 0, on either system.
- No real link of another user (T9). The refusal of X13 is held by the unit tests with staged answers.
- `scripts/check.sh` as a whole on Linux. The dashboard steps (bun) and the linter were not run in the container. The formatting, the build and the whole `cargo test --workspace` were run there.
- The pull request check, case 70: that belongs to the session that publishes the task.
- Case 62 asks for a quiet machine. The Mac was heavily loaded by other sessions, and still no line `did not run` or `did not check` appeared.
- xfs, btrfs, tmpfs and overlayfs for `config_open` in this iteration: the container runs used ext4 only.

## Leftovers

- `target/it1-136/` in the task worktree, ignored by git: the logs of the check, of clippy and of the frozen targets, `mac62/` with the 20 runs of case 62, and `linux/` with the container script, its log and every output file. It goes with the worktree, or by hand.
- The Docker volume `pero-linux-target-136` holds one more folder, `it1-136`: the build output of this step on Linux. It is the person's to remove with the volume.
- The volume `pero-linux-ext4` holds nothing of this step: the run removed `/e/it1-136` with `rmdir` at its end.
- No container of this step is left: `pero-linux-136i-1` ran with `--rm` and ended by itself. No image was built or pulled, nothing was removed on the Mac, and no process was ended with a signal.
