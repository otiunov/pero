Verdict: approved

# Integration 1 of 028-platform-link-walk

Tested: the local branch `task/028-platform-link-walk` at `78a17fc` (code review 1), which contains main `355e126`. `git merge-base --is-ancestor origin/main HEAD` exits 0, and `origin/main` and `main` are both `355e126`, so main had not moved and nothing was merged. Nothing was pushed, and no GitHub workflow was started, rerun or cancelled.

No finding. Every test of this task passed in every run on the Mac (macOS 27.3.1, APFS) and on Linux (ext4 mounted at two places, and tmpfs). No swap case or premise case failed or named an answer, and every count of "no answer" was 0. The one failed command is the first whole-workspace run in the container: 144 tests of five other targets failed because the bare `ubuntu:26.04` image has no time zone database, no `curl` and no `python3` (each failure message says so). With those three packages installed, the same workspace run is green: 3979 passed, 0 failed. That run is recorded below under "A failure of the container, not of the code".

## Rows 70 to 76

| Row | Result |
| --- | --- |
| 70 | `scripts/check.sh` exits 0, "all checks passed": 3982 tests passed, 0 failed, 0 ignored, in 79 lines that start with `test result: `. `platform_walk` printed "did not run" for cases 13 and 14 only. Cases 23 and 24 ran (APFS ignores case, and `/System/Volumes/Data` gives a second path). The system line and the four premise lines are copied below |
| 71 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning and no error line |
| 72 | Container, ext4 at `/e` and again at `/e2`, `TMPDIR=/e/it1-028`: the unit tests of `pero-platform` passed (110), and `platform_walk` passed ten times out of ten (24 each). Case 24 ran in every run, 20 of 20 rounds, with 0 `Changed`. Every run printed "did not run" for 9, 11, 13, 14 and 23 and for nothing else, and every system line names `type ext4`. The premise lines are copied below |
| 73 | The same container, `TMPDIR=/t/tmp` on the tmpfs: `platform_walk` 24 passed. "Did not run" for 9, 11, 13, 14, 23 and 24 (`no second path to the temporary folder`) |
| 74 | The same container. Before the tests, its root made the user `other` and the folder `/t/foreign` (mode `1777`, owned by root, on the tmpfs) holding `file`, `dir/file`, and the links `to-file` and `to-dir`, which `other` made. Then the whole target ran as the user `pero` (id 1001) with `PERO_TEST_FOREIGN_LINKS=/t/foreign` and `TMPDIR=/e/it1-028`: 24 passed. No line says that case 13 did not run. "Did not run" for 9, 11, 14 and 23. Case 24 ran, 20 of 20, 0 `Changed` |
| 75 | `git diff --stat origin/main...HEAD`: 154 files. All of them are files that section 9 of the specification allows: `crates/pero-platform/src/{lib.rs,open.rs,walk.rs,sys/mod.rs,sys/linux.rs,sys/macos.rs}`, the ten files of `tests/acceptance/tests/platform_walk/`, `tasks/028-platform-link-walk/` and `docs/open-questions.md`. The `open-questions.md` change is only the section `## 028-platform-link-walk`. `open.rs` changes in exactly the three comment lines of section 8. No manifest and no lock file changed |
| 76 | `grep -c -e --no-fail-fast scripts/check.sh` gives 1 |

The freeze: `git diff --exit-code eaad36b HEAD -- tests/acceptance/tests/platform_walk/` exits 0. Under `tests/acceptance/` the branch changes no file outside that folder compared with main; the files are the ten that `notes.md`, "Acceptance tests", lists.

Trial merge with task 139: `git merge-tree --write-tree --name-only task/139-config-links-macos-26 HEAD`, where 139 is at `0bafe11`, exits 0 with the tree `dc6e7231f2c67687de583e6cc8f0045991e5e87a` and lists no conflicted file. Nothing was merged.

## What ran on the Mac

macOS 27.3.1, build 26C91, 12 processors, APFS. All commands ran in the worktree.

- `ls -d ~/.pero` at the start: it does not exist. `df -h /System/Volumes/Data`: 52 GiB free at the start, and between 49 and 56 GiB before each container run.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole: exit 0 (row 70). Result lines of the targets that the brief names: `pero-platform` (unit) 113 passed; `platform_walk` 24 passed; `platform_open` 31 passed; `config_links` 20 passed; `config_open` 31 passed.
- `cargo test -p pero-acceptance --test platform_walk --locked`, ten times, one run per command: every run `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`, finished in 82.82, 83.38, 87.63, 85.61, 84.75, 84.80, 84.75, 84.67, 85.52 and 82.18 s. Every run printed "did not run" for 13 and 14 and "did not check" for case 10 (`a walked path that is not UTF-8`), and nothing else of that kind. Every swap case passed 5 of 5 rounds in every run.
- `Changed` counts across the check and the ten runs. Case 23: 0 in the check, then 0, 0, 3, 0, 0, 0, 2, 0, 3 and 0 (allowed; T5 counts 1 651 in 1 000 000 on APFS). Case 24: 0 in all eleven.
- `cargo test -p pero-platform --lib --locked`, five times: every run 113 passed, 0 failed (22.52, 22.36, 22.43, 55.71 and 31.01 s). Every premise case passed 4 of 4 rounds (case 87 its 20000 replacements) with 0 times no answer and at most 0 in a row, in all five runs.
- Case 71 (above), and `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps --locked`: exit 0, no warning.

The lines of the check (row 70), word for word. The path of the round folder is left out because it is a path of this machine:

```text
platform_walk: case 13 did not run: PERO_TEST_FOREIGN_LINKS names no folder with links of another user
platform_walk: case 14 did not run: PERO_TEST_NOSYMFOLLOW names no folder on a mount with nosymfollow
platform_walk: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round <the temporary folder of the user>/.tmptLyeZ3
platform_walk: case 10 did not check: a walked path that is not UTF-8
platform_walk: case 20: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 48905 moves, 49889 times the mode 0600, the size 2 and the bytes r1, 50111 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 48898 moves, 50247 times Bytes(x), 49753 times Bytes(y)
platform_walk: case 22: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 63217 moves, 50052 times Bytes(r1a), 49948 times Bytes(r2b)
platform_walk: case 23: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 87291 moves, 49932 times Bytes(r1a), 50068 times Bytes(r2b), 0 times Changed
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 81451 moves, 49884 times Bytes(r1a), 50116 times Bytes(r2b), 0 times Changed
platform_walk: case 25: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 82250 moves, 50055 times Bytes(sa), 49945 times Bytes(sb)
platform_walk: case 26: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 21638 moves, 49243 times Bytes(file), 50757 times Bytes(two)
platform_walk: case 27: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 17041 moves, 50184 times Bytes(r1), 49816 times Bytes(r2)
platform_walk: case 28: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 36682 moves, 50176 times an Ok with is_folder() whose path() is <c>/r1/app, 49824 times an Ok with is_folder() whose path() is <c>/r2/app
pero-platform: system macos, version 27.3.1, build 26C91, 12 processors
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 11305 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 49697 moves, 199921 times the text a, 200079 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 48522 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 199483 times the file x, 200517 times the file yy, 0 times no answer, at most 0 in a row
```

## What ran on Linux

Each run was one `docker run --rm` of `ubuntu:26.04`, with a name that starts `pero-linux-it1-028` (`-main`, `-cpus2`, `-workspace`, `-workspace2`, `-clean`). Every run used the same mounts: the volume `pero-linux-cargo` at `/cargo` (Rust 1.101.0), the volume `pero-linux-ext4` at `/e` and a second time at `/e2`, the volume `pero-linux-target-137` at `/tgt` with the build folder `/tgt/u028/t`, `--tmpfs /t:exec,mode=1777`, and the worktree read-only at `/src`. No privilege, no `--cap-add`, no `--security-opt`, the default network, and no `mount` or `unshare` inside. The kernel was 7.0.12-linuxkit, with 12 processors (2 in `-cpus2`). The root of the container only installed packages, made the users `pero` (id 1001) and `other`, and made the folders, including the folder of case 13. Every test ran as `pero` under `timeout`. `/proc/self/mountinfo` had no mount with `nosymfollow`, and `PERO_TEST_NOSYMFOLLOW` was never set. The scripts are in `target/it1-028/linux/` of the worktree (not tracked).

Run `-main` (rows 72 to 74). It first ran `cargo clean -p pero-platform -p pero-acceptance -p pero-dashboard` in `/tgt/u028/t` and then built from the worktree.

| Command, file system | Result line |
| --- | --- |
| unit tests of `pero-platform`, ext4 | 110 passed; 0 failed |
| `platform_walk`, ext4, runs 1 to 10 | 24 passed; 0 failed, ten times (55.95, 54.08, 54.67, 54.35, 53.94, 55.58, 54.99, 54.93, 54.36, 54.21 s) |
| `platform_open`, ext4 | 31 passed; 0 failed |
| `platform_walk`, tmpfs | 24 passed; 0 failed |
| `platform_open`, tmpfs | 31 passed; 0 failed |
| unit tests of `pero-platform`, tmpfs | 110 passed; 0 failed |
| `platform_walk`, ext4, with `PERO_TEST_FOREIGN_LINKS=/t/foreign` | 24 passed; 0 failed |

Run `-cpus2` (`--cpus 2`, `nproc` 2), ext4, using the build of `-main`: the unit tests of `pero-platform` 110 passed, and `platform_walk` 24 passed. Every swap case passed 20 of 20 rounds, case 24 with 0 `Changed`. "Did not run" for 9, 11, 13, 14 and 23.

Every swap case passed 20 of 20 rounds with 400000 calls in all twelve `platform_walk` runs of `-main` and in the one of `-cpus2`. Case 24 ran in the eleven runs on ext4 with 1258724 to 1610819 moves and 0 `Changed` each time. Case 23 never runs on Linux (ext4 and tmpfs tell case apart). No line named an answer outside a case's list.

The lines of ext4 run 1 (row 72), word for word, as printed:

```text
platform_walk: case 13 did not run: PERO_TEST_FOREIGN_LINKS names no folder with links of another user
platform_walk: case 9 did not run: this system has no symbolic link that may not be read
platform_walk: case 14 did not run: PERO_TEST_NOSYMFOLLOW names no folder on a mount with nosymfollow
platform_walk: case 23 did not run: the volume of the temporary folder tells case apart
platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/it1-028/.tmpa3fb5x; its mount /e, type ext4, source /dev/vda1, options rw,relatime
platform_walk: case 11 did not run: this system makes no symbolic link with an empty text
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 814481 moves, 198173 times the mode 0600, the size 2 and the bytes r1, 201827 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1202905 moves, 202515 times Bytes(r1a), 197485 times Bytes(r2b)
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 794047 moves, 196115 times Bytes(x), 203885 times Bytes(y)
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1459818 moves, 198975 times Bytes(sa), 201025 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 82074 moves, 103548 times Bytes(file), 296452 times Bytes(two)
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 133215 moves, 200057 times Bytes(r1), 199943 times Bytes(r2)
platform_walk: case 24: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1574790 moves, 202084 times Bytes(r1a), 197916 times Bytes(r2b), 0 times Changed
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 642479 moves, 194904 times an Ok with is_folder() whose path() is <c>/r1/app, 205096 times an Ok with is_folder() whose path() is <c>/r2/app
```

Case 24 in ext4 runs 2 to 10, by moves, `r1a`, `r2b`, `Changed`: 1570736, 200339, 199661, 0; 1559407, 204284, 195716, 0; 1567002, 200431, 199569, 0; 1578168, 202614, 197386, 0; 1290239, 200375, 199625, 0; 1274432, 199487, 200513, 0; 1258724, 198708, 201292, 0; 1567845, 200802, 199198, 0; 1571752, 203666, 196334, 0. In the run with `PERO_TEST_FOREIGN_LINKS`: 1610819, 206901, 193099, 0.

The swap lines of the tmpfs run (row 73), word for word:

```text
platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /t/tmp/.tmpHSXkw5; its mount /t, type tmpfs, source tmpfs, options rw,nosuid,nodev,relatime
platform_walk: case 24 did not run: no second path to the temporary folder
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1617548 moves, 201066 times Bytes(x), 198934 times Bytes(y)
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 3140067 moves, 203402 times Bytes(sa), 196598 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 198137 moves, 108898 times Bytes(file), 291102 times Bytes(two)
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1660442 moves, 201183 times the mode 0600, the size 2 and the bytes r1, 198817 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 2449618 moves, 203316 times Bytes(r1a), 196684 times Bytes(r2b)
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1325606 moves, 202474 times an Ok with is_folder() whose path() is <c>/r1/app, 197526 times an Ok with is_folder() whose path() is <c>/r2/app
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 197211 moves, 199272 times Bytes(r1), 200728 times Bytes(r2)
```

The premise lines of the unit tests on ext4 (row 72), word for word:

```text
pero-platform: unit case 54 did not see a mount with nosymfollow: PERO_TEST_NOSYMFOLLOW is not set
pero-platform: system linux, version 7.0.12-linuxkit, build -, 12 processors
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 62837 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 230297 moves, 201124 times the text a, 198876 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 46220 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 201335 times the file x, 198665 times the file yy, 0 times no answer, at most 0 in a row
```

On tmpfs:

```text
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 149453 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 383842 moves, 187657 times the text a, 212343 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 269820 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 202629 times the file x, 197371 times the file yy, 0 times no answer, at most 0 in a row
```

With two processors, on ext4:

```text
pero-platform: system linux, version 7.0.12-linuxkit, build -, 2 processors
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 63798 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 256114 moves, 193908 times the text a, 206092 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 56490 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 204612 times the file x, 195388 times the file yy, 0 times no answer, at most 0 in a row
```

### The whole workspace on ext4

Run `-workspace2` ran `cargo test --workspace --locked --offline --no-fail-fast` with `TMPDIR=/e/it1-028`, in a container that also had `tzdata`, `curl` and `python3` installed. Exit 0: 3979 passed, 0 failed, 0 ignored, in 79 lines that start with `test result: `. The Mac had 3982; the difference is the three unit tests of `pero-platform` that exist only on macOS (113 against 110). Result lines: `pero-platform` (unit) 110 passed; `platform_walk` 24 passed, with case 24 at 20 of 20 rounds, 1647782 moves and 0 `Changed`, and "did not run" for 9, 11, 13, 14 and 23; `platform_open` 31 passed; `config_links` 20 passed; `config_open` 31 passed. Every premise line had 4 of 4 rounds and 0 times no answer.

Across the whole session, all 44 premise lines (eleven runs of the unit tests of `pero-platform`, four lines each, on the Mac and on Linux) show 0 for every count of "no answer" and at most 0 in a row. No swap line in any run shows fewer rounds passed than it ran.

The first whole-workspace run, without those three packages, is in the next section.

## A failure of the container, not of the code

The first run `-workspace` ran `cargo test --workspace --locked --offline --no-fail-fast` with `TMPDIR=/e/it1-028`, in a container with only `ca-certificates`, `build-essential` and `git` installed. It exited 101: 3835 passed and 144 failed, in 79 result lines. The five failed targets, as Cargo printed them:

```text
error: 5 targets failed:
    `-p pero-acceptance --test api_server`
    `-p pero-acceptance --test config_spaces`
    `-p pero-acceptance --test platform_group_members`
    `-p pero-acceptance --test workflow_cron`
    `-p pero-workflow --lib`
```

```text
test result: FAILED. 47 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s     (api_server)
test result: FAILED. 66 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s     (config_spaces)
test result: FAILED. 14 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s     (platform_group_members)
test result: FAILED. 70 passed; 125 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s   (workflow_cron)
test result: FAILED. 53 passed; 11 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.68s    (pero-workflow, unit)
```

All 144 messages name something the machine lacks. 1 says `this test needs /usr/bin/curl, which Linux and macOS both have`. 1 says `case 11 needs python3 with ctypes on Linux: python3 could not be started: No such file or directory (os error 2)`. 138 say the system has no time zone database, for example `the time zone database of this machine does not have the zone Europe/Berlin (failed to find time zone `Europe/Berlin` since there is no time zone database configured): the acceptance tests of 131-config-spaces need it, on Linux from the package tzdata` and `Zone::named refused the time zone "…": the time zone "…" cannot be looked up, because the system has no time zone database: only UTC is known`. The last 4 are assertions in `pero-workflow` whose left side is the "no database" error where the right side expects "unknown zone", for example `left: Zone(NoDatabase { zone: "Mars/Olympus" })`, `right: Zone(Unknown { zone: "Mars/Olympus" })`. None of these targets reaches the code of this branch: nothing outside `pero-platform`'s own tests calls `open_walked` or `walk_path`. The same targets pass on the Mac in row 70, and the GitHub runner has all three packages. So this is not a finding. Run `-workspace2` is the same run with `tzdata`, `curl` and `python3` installed.

## What was not run

- macOS 26 and every macOS before 27: nothing here runs them. The run of `check-macos` on the pushed branch (V2 to V5) and the Linux check of the pull request (row 80) belong to the publish session.
- A mount with `nosymfollow`: acceptance case 14 and unit case 54b ran nowhere (`PERO_TEST_NOSYMFOLLOW` unset everywhere). Unit case 54 printed `did not see a mount with nosymfollow` on Linux. The row "`nosymfollow` was never met on a real mount (028 T7)" stays open.
- Acceptance case 13 on the Mac: no second user, and nothing runs as root. It ran on Linux (row 74).
- Cases 9 and 11 on Linux, and case 23 on Linux, do not apply to that system. Case 24 does not run on tmpfs.
- No hand trial through the binary: nothing in the binary calls the walk yet.

## Said plainly

- Each container run is one call that makes many test runs. The scripts write them out line by line, without a loop, as the model scripts of code review 1 do.
- The container runs `-main` and `-cpus2` ran in the background while the ten Mac runs of `platform_walk` and the Mac unit runs ran in the foreground, so at most two test programs ran at once. Another task's container, `pero-linux-it1-139-rep`, was running at the same time and was left alone.
- `ls -d ~/.pero` at the end: it does not exist. The `pero` binary was never started by hand.
- Run `-workspace2` is not a rerun of a flaky test. It is the same command in a container with the three packages that the failure messages of `-workspace` name.

## Leftovers

Nothing in the source tree. None of this is tracked by git.

- In the worktree, `target/it1-028/`: `linux/` (the container scripts) and `out/` (every output). Only `rm` can remove them.
- On the volume `pero-linux-ext4`: the folder `it1-028`, empty after the runs (the tests remove their own folders). Only a command of the container tool or `rm` can remove it.
- On the volume `pero-linux-target-137`: the folder `u028`, now empty. The last container run (`-clean`) ran `cargo clean` with `CARGO_TARGET_DIR=/tgt/u028/t`, which printed `Removed 2211 files, 6.3GiB total`; `du` gave 6.3G before. The publish step has no build left to reuse there and will build again if it needs a container.
- No container, no new volume and no new image is left.
