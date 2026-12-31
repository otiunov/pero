# Integration 1 of 137-config-scan-links: work in progress (paused)

The loop was paused by the person while this step ran. This file has no verdict. It holds what ran, what came out, and what is still to run. Branch `task/137-config-scan-links`, head `f1ff38d` when the step began (main `040a26c` in it; `origin/main` is `666bd27`). Scratch is in `target/it1-137/` of the worktree.

## What ran and passed

| What | Where | Result |
| --- | --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and first | Mac | 1 passed |
| `scripts/check.sh` | Mac (APFS) | `==> all checks passed`, exit 0. 74 lines `test result: ok.`, 3606 tests passed, 0 failed. Among them `pero-config` 108, `config_links` 20, `config_open` 31, `config_sources` 60, `preflight_layers` 105, `skeleton` 43. Lines with `did not`: the two of 134 that main has (a name that is not UTF-8 on APFS), none of this task |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Mac | exit 0 |
| `cargo build --workspace --locked` | Mac | exit 0 |
| `cargo test -p pero-config --locked` | Mac | 108 passed |
| Case 72: `config_links` 20 times, one after the other | Mac | 20 of 20 runs passed, 20 tests each. 220 swap lines, every one `2 of 2 rounds passed`, in every one the answers add up to the calls; no line with `did not run` or `did not check` |
| Container `pero-linux-it1-137-c12` (12 processors, kernel 7.0.12-linuxkit, aarch64, user `pero` 1001, `fs.protected_symlinks` 1, rustc 1.101.0) | Linux | `case_67` first: 1 passed. Unit tests of `pero-config` 3 runs each on ext4 (`/e/it1-137`, `/dev/vda1`), tmpfs (`/t`), overlay (`/tmp`): 108 passed in all 9 (each with the line of 134 `a unit test of the stamp did not run …`, as on main). `config_links` 10 runs on ext4 (case 74), 3 on tmpfs, 3 on overlay: all 16 passed with 20 tests; every swap line `20 of 20 rounds passed`, answers add up to the calls, paced cases 25, 26, 29 never the refusal, no `did not`. Neighbours once on ext4: `config_open` 31, `config_sources` 60, `preflight_layers` 105, `skeleton` 43, `pero-preflight` unit tests 21, all passed |
| Command cases 70, 71, 73, 75 | worktree | 70: no diff of the manifests and the lock file (no new dependency). 71: the check passes; below `tests/acceptance/` only the 11 added files of `config_links`; `git diff --exit-code 24bdc25 HEAD -- tests/acceptance/` exits 0. 73: all three searches print nothing. 75: only the files of section 9 and the design and review files. `git apply --check -R --unidiff-zero amendments.diff`: exit 0 |

### Swap lines, Mac, sums over the 20 runs of case 72

Calls; moves; first / second / refusal.

| Case | Calls | Moves | Answers |
| --- | --- | --- | --- |
| 20 | 120000 | 125775 | 41400 / 42230 / 36370 |
| 21 | 120000 | 128081 | 40954 / 40807 / 38239 |
| 22 | 120000 | 122998 | 49555 / 47930 / 22515 |
| 23 | 120000 | 103971 | 58419 / 58278 / 3303 |
| 24 | 120000 | 127495 | 52177 / 52086 / 15737 |
| 25 | 120000 | 31489 | 60343 / 59657 |
| 26 | 120000 | 19984 | 59685 / 60315 |
| 27 | 2000000 | 392834 | 1186183 / 813796 / 21 |
| 28 | 2000000 | 309941 | 975196 / 1024798 / 6 |
| 29 | 800000 | 42000 | 800000 |
| 30 | 800000 | 191220 | 376302 / 423698 |

### Swap lines, Linux with 12 processors, one run on each file system

Each line `20 of 20 rounds passed`. Calls; moves; first / second / refusal. ext4 is run 10, tmpfs and overlay run 1. All lines are in `target/it1-137/linux/c12/run.log`.

| Case | ext4 | tmpfs | overlay |
| --- | --- | --- | --- |
| 20 | 60000; 368868; 13350 / 12701 / 33949 | 60000; 753594; 21881 / 21818 / 16301 | 60000; 226121; 25803 / 25997 / 8200 |
| 21 | 60000; 374106; 13078 / 12253 / 34669 | 60000; 750618; 23578 / 22897 / 13525 | 60000; 237158; 24441 / 24813 / 10746 |
| 22 | 60000; 444885; 16074 / 15923 / 28003 | 60000; 823046; 23193 / 22547 / 14260 | 60000; 223113; 28630 / 28480 / 2890 |
| 23 | 60000; 405106; 23079 / 22550 / 14371 | 60000; 1022546; 21131 / 19933 / 18936 | 60000; 322157; 24098 / 23804 / 12098 |
| 24 | 60000; 742905; 21772 / 21169 / 17059 | 60000; 1616133; 23601 / 23782 / 12617 | 60000; 476793; 27643 / 27569 / 4788 |
| 25 | 60000; 29833; 29992 / 30008 | 60000; 30012; 29998 / 30002 | 60000; 25541; 29670 / 30330 |
| 26 | 60000; 26512; 30017 / 29983 | 60000; 29904; 29988 / 30012 | 60321; 11104; 34187 / 26134 |
| 27 | 1000000; 2735051; 160069 / 469454 / 370477 | 1000000; 5514352; 456741 / 323062 / 220197 | 1000000; 1928823; 296257 / 126335 / 577408 |
| 28 | 1000000; 2041306; 303575 / 303141 / 393284 | 1000000; 4013408; 383213 / 374089 / 242698 | 1000000; 1154730; 413170 / 432706 / 154124 |
| 29 | 400000; 170435; 400000 | 400000; 192606; 400000 | 400000; 113641; 400000 |
| 30 | 400000; 795458; 164623 / 235377 | 400000; 1766371; 269135 / 130865 | 400000; 537656; 197639 / 202361 |

Every `config_links` line on Linux named `processors 12` and the file system of the folder of a round (`type ext4, source /dev/vda1`; `type tmpfs`; `type overlay`).

## The incident of the full disk, and the open failure

The last step of `pero-linux-it1-137-c12` was `cargo test --workspace --locked` with the temporary folders of the tests at the default, `/tmp`, the overlay of the container, and the build output in `/tgt/it1` on the volume `pero-linux-target-137`. During it the disk of the Mac filled (ENOSPC): from then on no command of this session could start, and no file could be written on the Mac. The run ended with exit 101. Its log, `target/it1-137/linux/c12/workspace.log`, lies on the Mac disk and is cut off at line 457, inside `config_links`:

```text
config_links: case 27: 12 of 20 rounds passed; the numbers of the reader: 600000 calls returned, 1110018 moves, 180056 times Ok with the candidate of the first root, which the first tree has, 99950 times Ok with the candidate of the main root, for the second tree, 319994 times the refusal
config_links: case 29: 0 of 20 r
```

The three answers of case 27 add up to its calls. The failure messages of those rounds are not in the file: they come at the end of the output and were lost with the full disk. Only 9 lines `test result: ok.` (366 tests) were written before it. The coordinator reported that the space came back when the container ended (the Docker build volumes of the project hold about 127 GB).

**Status: unclassified, with the disk full.** Not called flaky, and not yet a finding.

Evidence so far for “no space” as the cause:

- The Docker disk (`/dev/vda1`, the overlay and the volumes alike) is a file on the Mac disk, which was full at that time. Every write of a round goes to the overlay there: a round makes its temporary folder and its links (`support.rs`, `dir`, `file`, `link`), and its swapper makes a spare symbolic link and renames it, again and again (`support/swap.rs`, `swap_until_stopped`). A failed write panics with a message that names the write (`cannot make the symbolic link …: <error>`), or ends the swapper with an error (`the swapper ended with an error: …`). Neither names an answer.
- Case 27 failed in round 13 and case 29, the next one, in its first round: a lasting cause and not one answer.
- The rerun found the incremental cache of `/tgt/it1` broken (below), which shows that writes of that container failed while it ran.

Evidence against: none seen, but the failure messages are lost, so an answer that is not allowed cannot be ruled out from that run.

### The rerun (container `pero-linux-it1-137-ws`, `target/it1-137/linux/ws.sh`)

12 processors, `case_67` alone first: 1 passed; `/home/pero/.pero` absent before and after. Then `cargo test --workspace --locked` with the build output in `/tgt/it1` and the logs first on the volume (`/tgt/it1/logs/ws/`) and copied to `target/it1-137/linux/ws/` at the end. It did not reach a test: exit 101, because rustc stopped with an internal error on the incremental cache that the full disk had broken:

```text
error: internal compiler error: …/compiler/rustc_query_impl/src/incremental.rs:143:9: failed to load disk-cached value for green node externally_implementable_items(platform_open[7d52])
error: could not compile `pero-acceptance` (test "platform_open")
```

`df -h` of the volume inside the container: 157 G used before, 158 G after (the Docker disk of 1007 G; it grew by about 1 G in that short run). So the cases 27 and 29 have not run again yet.

The next step, prepared and not run because of the pause: `target/it1-137/linux/ws2.sh` was to be the same run with `CARGO_INCREMENTAL=0`, so that the broken cache is not read, building into `/tgt/it1` as before (no second target folder). (The file was not written: the call was held by the pause.) If that still meets broken build output, `cargo clean` of `/tgt/it1` inside the container, which is this step's own build output, is the other way.

## Still to run

1. The whole workspace on Linux with 12 processors, `case_67` alone first, past the broken cache (above). The swap rule stands for its `config_links`.
2. The container with `--cpus 2`: `target/it1-137/docker-c2.sh`, which runs `linux/run2.sh` (unit tests 3 times and `config_links` 10 times on ext4, 2 on tmpfs, 2 on overlay; the last 200 lines of every failing output kept in `/tgt/it1/logs/c2/`). Prepared, not run.
3. Four copies of `config_links` at once on the Mac: `sh target/it1-137/mac-runs.sh four`. Prepared, not run.
4. `df -h /System/Volumes/Data` before every container run and every build of the whole workspace; start nothing with less than 20 GB free.
5. Then `integration-1.md` with the verdict.

## State at the pause

- No container of this step runs: `docker ps --filter name=pero-linux-it1-137` lists nothing. No test process of this step runs.
- `ls -d ~/.pero`: `No such file or directory`, at the start and at the pause.
- Free space: 47 GB on `/System/Volumes/Data` at the pause.

## Leftovers

- `target/it1-137/` in the worktree: scripts (`docker-c12.sh`, `docker-c2.sh`, `docker-ws.sh`, `linux/run.sh`, `linux/run2.sh`, `linux/ws.sh`, `mac-runs.sh`, `swap.awk`, `agg.awk`), logs (`logs/`, `mac/`, `linux/c12/`, `linux/ws/`).
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` in the worktree grew by the check and the lint.
- `/tgt/it1` on the volume `pero-linux-target-137`: the Linux build output, with a broken incremental cache, and `/tgt/it1/logs/ws/`.
- `/e/it1-137` on the volume `pero-linux-ext4`: empty, as the listing at the end of the run shows.
