Verdict: approved

# Integration 1 of 139-config-links-macos-26

Tested: the task branch at code review 4 (`b836543`), merged locally with main `355e126` (task 034) in the merge commit `0bafe11`. The merge was clean. `docs/open-questions.md`, the one file changed on both sides, merged by `union`. The sections of 139 and of 034 are both whole and in that order, and each matches its side byte for byte.

Nothing failed. No test was rerun, and nothing is flaky.

## Findings

### P0, P1, P2

None.

### P3, for the backlog

**1. No blank line before the heading of 034 in `docs/open-questions.md` after the merge.**
The `union` merge put `## 034-platform-open-macos-26` directly under the last entry of the section of 139, with no blank line between them. Markdown still reads it as a heading. The fix is one empty line. It can wait until the file is next touched. Reference: `CLAUDE.md`, "Repository layout", `docs/open-questions.md`.

## What was run

### Before the runs

- `ls -d ~/.pero`: "No such file or directory".
- `df -h /System/Volumes/Data`: 74 GiB free at the start. Before each container run: 72, 57, 49 and 46 GiB. It never fell under 20 GiB.
- `git merge --no-edit origin/main`: "Merge made by the 'ort' strategy", no conflict. The commit is `0bafe11`.

### Case 50: the check on the Mac (macOS 27.3.1, 12 processors)

- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole: exit 0, "all checks passed".
  - 79 result lines (lines that start with `test result: `, with the space). 3 953 passed, 0 failed, 0 ignored. Every result line is `ok`.
  - Some targets:

    | Target | Passed |
    | --- | --- |
    | `pero-config` unit tests | 128 |
    | `config_link_premise` | 3 |
    | `config_links` | 20 |
    | `config_open` | 31 |
    | `platform_open` | 31, now that main is merged |

  - Every swap case wrote "2 of 2 rounds passed": 11 cases of `config_links` and 13 of `config_open`.
  - The four lines of `config_link_premise`, in the order printed:

    ```text
    config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors
    config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 14809 moves, 800000 times a symbolic link; the text after it: 401541 times one, 398459 times two, 0 times none, 0 times anything else
    config_link_premise: case 1: 4 of 4 rounds passed; 879950 calls, 8068 moves, 441461 times the text one, 438489 times the text two, 0 questions without a text, at most 0 of them in one call
    config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 9246 moves, 400530 times the file of 1 byte, 399470 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
    ```

- `grep -n "no-fail-fast" scripts/check.sh`: `37:cargo test --workspace --locked --no-fail-fast`.

### The three swap targets ten times each on the Mac

`cargo test -p pero-acceptance --locked --test <target>`, one run per command.

- **`config_links`:** 10 of 10 runs `test result: ok. 20 passed; 0 failed`, finished in 19 to 65 s. In every run all 11 swap cases wrote "2 of 2 rounds passed". Runs 1 and 2 were sent in one message and may have overlapped; both passed, in 45 s and 54 s.
- **`config_open`:** 10 of 10 runs `test result: ok. 31 passed; 0 failed`, finished in 34 to 87 s. In every run all 13 swap cases wrote "2 of 2 rounds passed".
- **`config_link_premise`:** 10 of 10 runs `test result: ok. 3 passed; 0 failed`.
  - Case 1 counted 0 questions without a text in every run, "at most 0 of them in one call".
  - Case 2 counted 800 000 times a symbolic link, 0 times none and 0 times anything else in every run.
  - Case 3 counted 0 InvalidInput, 0 NotFound and 0 anything else in every run.

### The Linux lint on the Mac

`cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning and no error.

### Case 52 and more: Linux in Docker

- **Setup.** Image `ubuntu:26.04`, kernel 7.0.12-linuxkit, Rust 1.101.0. Tests ran as an ordinary user (id 1001), with the worktree mounted read-only at `/src`.
- **Build.** On the volume `pero-linux-target-137`, in `/tgt/u139/t`, a folder that Cargo created and built from scratch.
- **Temporary folders.** On ext4, in `/e/it1-139` on the volume `pero-linux-ext4`, or on a tmpfs at `/t`.
- **Containers.** Four, all with `--rm`, each ended by itself:

  | Container | What it ran |
  | --- | --- |
  | `pero-linux-it1-139-ws` | The whole workspace |
  | `pero-linux-it1-139-rep` | The four targets, 5 times on ext4 and 5 times on tmpfs |
  | `pero-linux-it1-139-cpu2` | The four targets with `--cpus 2` |
  | `pero-linux-it1-139-last` | Read the workspace log, then `cargo clean` |

- **The whole workspace, once, on ext4, 12 processors** (`cargo test --workspace --locked --no-fail-fast`): exit 0.
  - 79 result lines. 3 947 passed, 0 failed, 0 ignored. Every result line is `ok`.
  - Some targets: `pero-config` unit tests 128, `config_link_premise` 3, `config_links` 20, `config_open` 31, `platform_open` 31.
  - All 24 swap cases wrote "20 of 20 rounds passed": 11 of `config_links` and 13 of `config_open`.
  - The four premise lines:

    ```text
    config_link_premise: system linux, version 7.0.12-linuxkit, build -, 12 processors
    config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 51337 moves, 403432 times the file of 1 byte, 396566 times the file of 2 bytes, 0 times InvalidInput, 2 times NotFound, 0 times anything else
    config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 139799 moves, 800000 times a symbolic link; the text after it: 396448 times one, 403552 times two, 0 times none, 0 times anything else
    config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 56750 moves, 415781 times the text one, 384219 times the text two, 0 questions without a text, at most 0 of them in one call
    ```

- **The four targets, 5 times on ext4 and 5 times on tmpfs, 12 processors.** Each target ran as `cargo test -p pero-config --lib --locked` or `cargo test -p pero-acceptance --locked --test <target>`. All 40 runs exited 0:
  - `pero-config` unit tests: 10 of 10 runs, 128 passed.
  - `config_link_premise`: 10 of 10 runs, 3 passed. Case 1 counted 0 questions without a text in every run, at most 0 in one call. Case 2 counted 0 times none and 0 times anything else.
  - `config_links`: 10 of 10 runs, 20 passed. In every run all 11 swap cases wrote "20 of 20 rounds passed".
  - `config_open`: 10 of 10 runs, 31 passed. In every run all 13 swap cases wrote "20 of 20 rounds passed".
  - The only other line the swap targets wrote is the line of the system.
  - Case 3 of the premise counted NotFound 0 to 12 times per run on ext4 and 0 times on tmpfs. That case judges nothing (Q3).
  - The four premise lines of tmpfs round 1:

    ```text
    config_link_premise: system linux, version 7.0.12-linuxkit, build -, 12 processors
    config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 130667 moves, 416090 times the text one, 383910 times the text two, 0 questions without a text, at most 0 of them in one call
    config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 269853 moves, 800000 times a symbolic link; the text after it: 409821 times one, 390179 times two, 0 times none, 0 times anything else
    config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 138798 moves, 406171 times the file of 1 byte, 393829 times the file of 2 bytes, 0 times InvalidInput, 0 times NotFound, 0 times anything else
    ```

- **The same four targets with `--cpus 2`, once on ext4 and once on tmpfs.** All 8 runs exited 0, with 128, 3, 20 and 31 passed.
  - Every swap case wrote "20 of 20 rounds passed".
  - The premise lines on ext4:

    ```text
    config_link_premise: system linux, version 7.0.12-linuxkit, build -, 2 processors
    config_link_premise: case 1: 4 of 4 rounds passed; 800000 calls, 42619 moves, 408122 times the text one, 391878 times the text two, 0 questions without a text, at most 0 of them in one call
    config_link_premise: case 2: 4 of 4 rounds passed; 800000 calls, 91725 moves, 800000 times a symbolic link; the text after it: 404015 times one, 395985 times two, 0 times none, 0 times anything else
    config_link_premise: case 3: 4 of 4 rounds passed; 800000 calls, 45106 moves, 403542 times the file of 1 byte, 396455 times the file of 2 bytes, 0 times InvalidInput, 3 times NotFound, 0 times anything else
    ```

  - On tmpfs, case 1 again counted 0 questions without a text.
- **Home folder.** `/home/pero/.pero` was absent before and after the tests in every container.
- **Cleanup.** `cargo clean` with `CARGO_TARGET_DIR=/tgt/u139/t`: "Removed 19039 files, 9.6GiB total", exit 0.

On Linux, case 1 never counted a question without a text: 0 in each of the 12 premise runs. There is nothing to report for the person under case 52.

### Cases 50 and 51 on the merged tree

- **The freeze check.** `git diff --exit-code 14d3aa0 HEAD -- tests/acceptance/tests/config_link_premise/`: exit 0.
- **Acceptance files against main.** `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists exactly five added files and nothing else:
  - `A tests/acceptance/tests/config_link_premise/main.rs`
  - `A tests/acceptance/tests/config_link_premise/support.rs`
  - `A tests/acceptance/tests/config_link_premise/the_entry.rs`
  - `A tests/acceptance/tests/config_link_premise/the_text.rs`
  - `A tests/acceptance/tests/config_link_premise/through_the_link.rs`
- **Crates and manifests against main.** `git diff --stat origin/main...HEAD -- crates Cargo.toml Cargo.lock`: `crates/pero-config/src/links.rs`, 1 489 insertions and 41 deletions, and nothing else.

## Flaky

None.

## Failure in merged code

None.

## What was not run

- **macOS 26.** Nothing ran on it. This Mac runs macOS 27.3.1, and the containers run Linux. The changed arm of the walk, a link that gives no text, therefore ran only against the test doubles of the unit tests. The premise target counted 0 questions without a text everywhere it ran.
- **GitHub.** The run on the runner, case 53, belongs to the publish session. No workflow was started, rerun or cancelled.
- **Publishing.** Nothing was pushed.

## Leftovers

Deleting any of these needs `rm`, so they stay:

- `target/it1-139/` in the task worktree: the scripts, the copied summary script and the logs.
- `/e/it1-139` on the Docker volume `pero-linux-ext4`: the logs of the container runs.
- The empty folder `/tgt/u139` on the Docker volume `pero-linux-target-137`. `cargo clean` emptied it; the build folder beneath it is gone.

No image was built or pulled and no volume was created. No process was ended with a signal. The build output of the worktree's `target/` stays for the publish.

## The home folder

`ls -d ~/.pero` at the start and at the end: "No such file or directory".
