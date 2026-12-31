Verdict: approved

# Integration 1 of 137-config-scan-links

Branch `task/137-config-scan-links`, tested as it is: the code at `f1ff38d` (main `040a26c` in it; `origin/main` is `666bd27`, the publish step merges it). The work in progress of the pause (`2b9fd0e`) is replaced by this file. Scratch, scripts and every log are in `target/it1-137/` of the worktree.

## Findings

No P0, P1 or P2 finding. No test of the task, of a neighbour or of the workspace failed with a cause in the code.

- **Unclassified, with the disk full (no level).** In the first whole-workspace run on Linux, `config_links` printed `case 27: 12 of 20 rounds passed` and `case 29: 0 of 20 r…`, and then its log stops, because the Mac disk was full. The failure messages were lost. Section “The incident of the full disk” has the evidence. Two clean reruns of the whole workspace and 5 extra `config_links` runs on the same overlay passed. This is not called flaky, and it names no answer. It is recorded for the board.

## What ran

| # | Command | Where | Result |
| --- | --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and before anything else | Mac; and first in each of the four containers | 1 passed each time |
| 2 | `scripts/check.sh` | Mac (APFS) | `==> all checks passed`, exit 0. 74 lines `test result: ok.`, 3606 tests passed, 0 failed. `pero-config` 108, `config_links` 20, `config_open` 31, `config_sources` 60, `preflight_layers` 105, `skeleton` 43. The only `did not` lines are the two of 134 that main has too: a name that is not UTF-8 on APFS, in `config_sources` case 26 and in a unit test of the scan |
| 3 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Mac | exit 0 |
| 3 | `cargo build --workspace --locked` | Mac | exit 0 |
| 4 | `cargo test -p pero-config --locked` | Mac | 108 passed |
| 4 | Case 72: `config_links` built once, then the test program 20 times in a row | Mac | 20 of 20 runs passed. 220 swap lines, all `2 of 2 rounds passed`, every sum right, no `did not run` or `did not check` |
| 4 | `config_links`, four copies at once | Mac | 4 of 4 passed, about 35 s each. 44 swap lines, all `2 of 2`, every sum right |
| 5, 6 | Container `pero-linux-it1-137-c12`, 12 processors (`target/it1-137/linux/run.sh`) | Linux | Unit tests of `pero-config` 3 times each on ext4, tmpfs and overlay: 108 passed in all 9. `config_links` 10 times on ext4 (case 74), 3 on tmpfs, 3 on overlay: 16 of 16 passed. 176 swap lines, all `20 of 20`, every sum right. Neighbours once on ext4: `config_open` 31, `config_sources` 60, `preflight_layers` 105, `skeleton` 43, `pero-preflight` unit tests 21, all passed. The last step, the whole workspace, is the incident below |
| 6 | Container `pero-linux-it1-137-ws3`, 12 processors (`linux/ws3.sh`): `cargo test --workspace --locked --no-fail-fast` | Linux | exit 0. 74 lines `test result: ok.`, 3600 tests passed, none failed. `config_links` inside it: 11 lines `20 of 20` on the overlay |
| 6 | Container `pero-linux-it1-137-ws2` (`linux/ws2.sh`): the whole workspace, then `config_links` 5 more times on the overlay | Linux | `config_links` inside the workspace run: 11 lines `20 of 20`. The 5 extra runs on the overlay: 5 of 5 passed, 55 lines `20 of 20`, every sum right. The workspace run itself stopped at `contracts_api` case 91: `cannot read /w/CLAUDE.md: No such file or directory`. That was an error of my script, whose copy of the sources left out `CLAUDE.md`. ws3 copies the whole worktree and passed |
| 6 | Container `pero-linux-it1-137-c2`, `--cpus 2` (`linux/run2.sh`; `nproc` 2, `cpu.max` 200000 100000) | Linux | Unit tests 3 times each on ext4, tmpfs and overlay: 108 passed in all 9. `config_links` 10 times on ext4, 2 on tmpfs, 2 on overlay: 14 of 14 passed. 154 swap lines, all `20 of 20`, every sum right |
| 8 | `git diff origin/main...HEAD -- Cargo.lock Cargo.toml crates/*/Cargo.toml` | worktree | empty: no new dependency |

Linux: image `ubuntu:26.04`, kernel 7.0.12-linuxkit, aarch64, `fs.protected_symlinks` 1, rustc 1.101.0. The tests ran as the user `pero` (uid 1001). ext4 is `/e/it1-137` on `/dev/vda1`, tmpfs is `/t` and the overlay is `/tmp`. In every Linux run of `config_links` the system line names the processors (12 or 2) and the file system of the round's folder.

The only `did not` line in the unit-test runs on Linux is the one from 134 that main has too: `pero-config: a unit test of the stamp did not run: setting the access date of a file moves its change date on this system`. No `config_links` run anywhere had a line with `did not`.

## Swap lines

Every swap line of every run says all its rounds passed, and in every line the counted answers add up to the calls. In total: 220 + 44 + 11 lines on the Mac, and 176 + 154 + 55 + 11 + 11 on Linux. No answer that is not allowed and no end by the watchdog. The paced cases 25, 26 and 29 never gave the refusal.

The answers: 20, 21, 25 and 26 give the first tree and the second tree. 22 to 24 give the files of size 1 and of size 2. 27 gives the candidate of the first root and that of the main root. 28 gives `NotAFolder` and `NotFound`. 29 gives the candidate of the first root. 30 gives the value of the own file and `ForeignOwner`. The refusal comes last where the case allows it.

### Mac (APFS), sums

Each cell: calls; moves; first / second / refusal.

| Case | 20 runs in a row (case 72) | Four copies at once |
| --- | --- | --- |
| 20 | 120000; 125775; 41400 / 42230 / 36370 | 24000; 32824; 6725 / 6965 / 10310 |
| 21 | 120000; 128081; 40954 / 40807 / 38239 | 24000; 33109; 6700 / 6852 / 10448 |
| 22 | 120000; 122998; 49555 / 47930 / 22515 | 24000; 31523; 9019 / 8972 / 6009 |
| 23 | 120000; 103971; 58419 / 58278 / 3303 | 24000; 23780; 11305 / 11280 / 1415 |
| 24 | 120000; 127495; 52177 / 52086 / 15737 | 24000; 28523; 10214 / 10392 / 3394 |
| 25 | 120000; 31489; 60343 / 59657 | 24000; 5502; 12043 / 11957 |
| 26 | 120000; 19984; 59685 / 60315 | 24000; 4418; 11984 / 12016 |
| 27 | 2000000; 392834; 1186183 / 813796 / 21 | 400000; 112324; 239222 / 159333 / 1445 |
| 28 | 2000000; 309941; 975196 / 1024798 / 6 | 400000; 96294; 195443 / 204019 / 538 |
| 29 | 800000; 42000; 800000 | 160000; 7389; 160000 |
| 30 | 800000; 191220; 376302 / 423698 | 160000; 45284; 79827 / 80173 |

One run as printed, run 1 of case 72 (calls; moves; answers): 20: 6000; 6328; 2056 / 2113 / 1831. 21: 6000; 6484; 2149 / 1993 / 1858. 22: 6000; 4921; 3118 / 1879 / 1003. 23: 6000; 5163; 2929 / 2919 / 152. 24: 6000; 6386; 2598 / 2575 / 827. 25: 6000; 1612; 3006 / 2994. 26: 6000; 990; 2952 / 3048. 27: 100000; 19611; 59353 / 40641 / 6. 28: 100000; 15413; 48976 / 51024 / 0. 29: 40000; 2150; 40000. 30: 40000; 9533; 18860 / 21140.

### Linux, 12 processors (container c12), sums

| Case | ext4, 10 runs (case 74) | tmpfs, 3 runs | overlay, 3 runs |
| --- | --- | --- | --- |
| 20 | 600000; 3709057; 125288 / 119881 / 354831 | 180000; 2267485; 65304 / 64698 / 49998 | 180000; 686444; 76828 / 77026 / 26146 |
| 21 | 600000; 3718343; 129504 / 122745 / 347751 | 180000; 2263735; 69687 / 68673 / 41640 | 180000; 709199; 72477 / 73741 / 33782 |
| 22 | 600000; 4303081; 181503 / 180459 / 238038 | 180000; 2478096; 69138 / 68075 / 42787 | 180000; 694345; 84768 / 84026 / 11206 |
| 23 | 600000; 4028379; 228731 / 227321 / 143948 | 180000; 3029471; 63995 / 60673 / 55332 | 180000; 966659; 71942 / 72236 / 35822 |
| 24 | 600000; 7542015; 211871 / 207527 / 180602 | 180000; 4863724; 70352 / 70410 / 39238 | 180000; 1439902; 82572 / 82464 / 14964 |
| 25 | 600000; 299395; 299848 / 300152 | 180000; 90034; 89991 / 90009 | 180000; 85436; 89632 / 90368 |
| 26 | 600000; 260389; 300848 / 299152 | 180000; 89697; 89916 / 90084 | 180321; 50830; 94325 / 85996 |
| 27 | 10000000; 26854157; 1558996 / 4612637 / 3828367 | 3000000; 16534698; 1363098 / 958786 / 678116 | 3000000; 5753337; 888739 / 396905 / 1714356 |
| 28 | 10000000; 19475613; 3234348 / 3187488 / 3578164 | 3000000; 12066936; 1146252 / 1113362 / 740386 | 3000000; 3459400; 1245348 / 1305730 / 448922 |
| 29 | 4000000; 1664848; 4000000 | 1200000; 574941; 1200000 | 1200000; 348757; 1200000 |
| 30 | 4000000; 7931413; 1508794 / 2491206 | 1200000; 5248165; 826083 / 373917 | 1200000; 1675505; 590449 / 609551 |

One run as printed, ext4 run 10 (calls; moves; answers): 20: 60000; 368868; 13350 / 12701 / 33949. 21: 60000; 374106; 13078 / 12253 / 34669. 22: 60000; 444885; 16074 / 15923 / 28003. 23: 60000; 405106; 23079 / 22550 / 14371. 24: 60000; 742905; 21772 / 21169 / 17059. 25: 60000; 29833; 29992 / 30008. 26: 60000; 26512; 30017 / 29983. 27: 1000000; 2735051; 160069 / 469454 / 370477. 28: 1000000; 2041306; 303575 / 303141 / 393284. 29: 400000; 170435; 400000. 30: 400000; 795458; 164623 / 235377. Kernel 7.0.12-linuxkit; the line of the system: `processors 12; … its mount /e, type ext4, source /dev/vda1, options rw,relatime`.

The overlay with 12 processors once more: the 5 extra runs in container ws2 (step 2 of the resume), sums. 20: 300000; 1155479; 122965 / 124967 / 52068. 21: 300000; 1191411; 117203 / 119772 / 63025. 22: 300000; 1179316; 139812 / 138728 / 21460. 23: 300000; 1582529; 121677 / 123285 / 55038. 24: 300000; 2427215; 134198 / 135021 / 30781. 25: 300000; 149093; 150044 / 149956. 26: 300000; 99114; 150437 / 149563. 27: 5000000; 9392354; 1469975 / 726555 / 2803470. 28: 5000000; 5740309; 2066585 / 2187175 / 746240. 29: 2000000; 577273; 2000000. 30: 2000000; 2842992; 980108 / 1019892. The run inside the whole workspace (ws3), case 27: 1000000; 1842579; 312254 / 147829 / 539917. Case 29: 400000; 114462; 400000.

### Linux, 2 processors (container c2), sums

| Case | ext4, 10 runs | tmpfs, 2 runs | overlay, 2 runs |
| --- | --- | --- | --- |
| 20 | 600000; 3737313; 153861 / 142024 / 304115 | 120000; 1492753; 43098 / 42497 / 34405 | 120000; 447116; 50084 / 51653 / 18263 |
| 21 | 600000; 3721954; 162904 / 153167 / 283929 | 120000; 1497003; 45042 / 43940 / 31018 | 120000; 466099; 48246 / 49540 / 22214 |
| 22 | 600000; 4029146; 222378 / 224444 / 153178 | 120000; 1640807; 46364 / 45036 / 28600 | 120000; 455593; 56558 / 56141 / 7301 |
| 23 | 600000; 4459109; 219117 / 217811 / 163072 | 120000; 1978446; 43947 / 40884 / 35169 | 120000; 618883; 47200 / 47224 / 25576 |
| 24 | 600000; 7302992; 217085 / 212771 / 170144 | 120000; 3169602; 47530 / 47302 / 25168 | 120000; 968171; 53044 / 53022 / 13934 |
| 25 | 600000; 282938; 300010 / 299990 | 120000; 58936; 59783 / 60217 | 120000; 59844; 60045 / 59955 |
| 26 | 600296; 237944; 303515 / 296781 | 120000; 59829; 59960 / 60040 | 120000; 39785; 60179 / 59821 |
| 27 | 10000000; 29074286; 1449728 / 5333960 / 3216312 | 2000000; 10789320; 896843 / 677254 / 425903 | 2000000; 3675139; 616662 / 304621 / 1078717 |
| 28 | 10000000; 21257166; 3151584 / 3073854 / 3774562 | 2000000; 7802000; 771583 / 756823 / 471594 | 2000000; 2267965; 823764 / 856421 / 319815 |
| 29 | 4000000; 1747252; 4000000 | 800000; 388828; 800000 | 800000; 231819; 800000 |
| 30 | 4000000; 8072452; 2404673 / 1595327 | 800000; 3396587; 549523 / 250477 | 800000; 1112047; 391962 / 408038 |

One run as printed, ext4 run 1 (calls; moves; answers): 20: 60000; 389487; 13326 / 12082 / 34592. 21: 60000; 379941; 15780 / 14573 / 29647. 22: 60000; 441872; 20579 / 20983 / 18438. 23: 60000; 460767; 20441 / 20528 / 19031. 24: 60000; 810847; 19439 / 19498 / 21063. 25: 60000; 29932; 29931 / 30069. 26: 60000; 26849; 30027 / 29973. 27: 1000000; 3041216; 94385 / 590356 / 315259. 28: 1000000; 2255006; 298279 / 286232 / 415489. 29: 400000; 173711; 400000. 30: 400000; 810540; 273707 / 126293. The line of the system: `processors 2; … type ext4, source /dev/vda1`.

## The incident of the full disk

The last step of container c12 was `cargo test --workspace --locked`. The build output went to `/tgt/it1` on the volume `pero-linux-target-137`, and the tests' temporary folders went to the default `/tmp`, which is the container's overlay. While it ran, the Mac disk filled up (ENOSPC). After that no command could start and no file could be written on the Mac. The coordinator found that the project's Docker build volumes held about 127 GB, and space came back once the container ended. The run ended with exit 101. Its log, `target/it1-137/linux/c12/workspace.log`, lives on the Mac disk and stops at line 457, inside `config_links`:

```text
config_links: case 27: 12 of 20 rounds passed; the numbers of the reader: 600000 calls returned, 1110018 moves, 180056 times Ok with the candidate of the first root, which the first tree has, 99950 times Ok with the candidate of the main root, for the second tree, 319994 times the refusal
config_links: case 29: 0 of 20 r
```

The failure messages of those rounds come at the end of the output, and they are not in the file. Only 9 lines `test result: ok.` (366 tests) were written before it stopped.

**Status: unclassified, with the disk full.** It is not called flaky, and it is not a finding, because no answer is named.

For “no space” as the cause:

- The Docker disk (`/dev/vda1`: the overlay and the volumes alike) is a file on the Mac disk, which was full.
- Every write of a round went to the overlay: the round's folder, files and links, and the swapper's spare link, made and renamed again and again (`support.rs` `dir`, `file`, `link`; `support/swap.rs` `swap_until_stopped`). A failed write panics with a message that names the write (`cannot make the symbolic link …: <error>`), or it ends the swapper (`the swapper ended with an error: …`). Neither names an answer.
- Case 27 failed in round 13 and case 29, the next case, in its first round. That looks like one lasting cause, not one wrong answer.
- The answers of case 27 that were counted add up to its calls.
- The first rerun (container `pero-linux-it1-137-ws`, `linux/ws.sh`) found the incremental cache in `/tgt/it1` broken: `internal compiler error: … incremental.rs:143:9: failed to load disk-cached value for green node externally_implementable_items(platform_open[7d52])`. So writes of the first container did fail.
- Afterwards, on the same overlay with the same 12 processors and the same binary of the task, everything passed: `config_links` inside two whole-workspace runs (ws2, ws3) and 5 extra runs in ws2. That is 77 more swap lines on the overlay, all `20 of 20`, among them 7 more lines each of case 27 (7 000 000 lookups) and of case 29 (2 800 000 lookups). Add the 3 runs of c12 and the 2 runs of c2 on the overlay. Earlier, the developer and the code reviewer each had 3 to 4 runs per file system.

Against it: the failure messages are lost, so that run alone cannot rule out an answer that is not allowed.

The reruns built into a fresh folder of the same volume, `/tgt/it2`, with `CARGO_INCREMENTAL=0`. `/tgt/it1` stays as it is. The logs went first to the volume (`/tgt/it2/logs/<run>/`) and were copied to `target/it1-137/linux/<run>/` at the end. The last 200 lines of any failing output stayed on the volume. Where the whole-workspace runs put their files: the build output in `/tgt/it1` (first run) and `/tgt/it2` (reruns), the tests' temporary folders in `/tmp` on the overlay, and the copy of the sources in `/w` on the overlay.

How much the Docker disk grew during the first run cannot be told: it had no `df` before or after. Inside the container, the volume showed 157 GB used at the first rerun and 158 GB after it. Building `/tgt/it2` from nothing and running the whole workspace (ws2) took it from 39 GB to 45 GB. ws3 left it at 45 GB, and c2 at 47 GB. Before every container run and every build of the whole workspace, `df -h /System/Volumes/Data` showed 46 to 176 GB free.

## Command cases

- **70.** `git diff main...HEAD -- Cargo.toml Cargo.lock crates/pero-config/Cargo.toml tests/acceptance/Cargo.toml` prints nothing (0 bytes). The merge base is `040a26c`.
- **71.** `scripts/check.sh` passes, with `config_sources` 60, `config_open` 31 and `preflight_layers` 105. `git diff --stat main...HEAD -- tests/acceptance` names the 11 files under `tests/acceptance/tests/config_links/`, all added, and nothing else. `git diff --exit-code 24bdc25 HEAD -- tests/acceptance/` exits 0, so the frozen files are unchanged.
- **72.** 20 runs on the Mac, all passed. Each run has the 11 lines `config_links: case N: 2 of 2 rounds passed; …`, and run 1 is quoted above. No line has `did not run` or `did not check`.
- **73.** `grep -rn "unsafe_code\|target_os\|libc" crates/pero-config/src` prints nothing. `fs::` above `#[cfg(test)]` in `src/sources.rs` (line 810) and `src/workdir.rs` (line 306): nothing. Searching `src/links.rs` above line 721 for `fs::metadata`, `.metadata()`, `File::open`, `OpenOptions`, `canonicalize`, `.exists()`, `try_exists` and `LastLink::Follow` prints nothing.
- **74.** In a container, as the ordinary user `pero`, `config_links` ran 10 times with `TMPDIR=/e/it1-137` on ext4 (`/dev/vda1`), once with 12 processors and once with 2. All 20 runs passed, each case 20 to 30 with `20 of 20` rounds. The kernel is 7.0.12-linuxkit. `config_sources` 60 and `config_open` 31 ran once on ext4 and passed. No `did not` line.
- **75.** `git diff --stat main...HEAD` names only the files of section 9: `crates/pero-config/src/{error,lib,links,sources,workdir}.rs`, the three amended documents of 134 and 136, and the task folder (spec, test cases, `amendments.diff`, `probe/`, reviews, notes). It also names `docs/open-questions.md` from the design and the 11 acceptance files. `git apply --check -R --unidiff-zero tasks/137-config-scan-links/amendments.diff` exits 0.

## What did not run

- Nothing as user 0, on either system.
- `scripts/check.sh` as a whole did not run on Linux: the dashboard step needs `bun`. Its Rust part ran there: the whole workspace's tests (ws3); clippy for the Linux target ran on the Mac. The pull request check runs the whole script on Linux.
- No container with 1 processor.
- The branch was not merged with `666bd27` for these runs: it was tested as it is.

## Leftovers

Nothing was deleted, no process was signalled, and `cargo clean` was not run. `docker ps --filter name=pero-linux-it1-137` lists nothing at the end. All six containers (`…-probe`, `…-c12`, `…-ws`, `…-ws2`, `…-ws3`, `…-c2`) ran with `--rm` and ended by themselves.

- `target/it1-137/` in the worktree, ignored by git. Scripts: `docker-*.sh`, `linux/run.sh`, `linux/run2.sh`, `linux/ws.sh`, `linux/ws2.sh`, `linux/ws3.sh`, `mac-runs.sh`, `swap.awk`, `agg.awk`. Logs: `logs/`, `mac/`, `linux/c12/`, `linux/ws/`, `linux/ws2/`, `linux/ws3/`, `linux/c2/`. Plus three copies of the top of source files used for case 73.
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` in the worktree grew from the check, the lint and the builds.
- On the volume `pero-linux-target-137`: `/tgt/it1`, the first Linux build output, with a broken incremental cache and still large; and `/tgt/it2`, the build output of the reruns, with `/tgt/it2/logs/`. They are the person's to remove.
- `/e/it1-137` on the volume `pero-linux-ext4`: empty, as the listing at the end of c2 shows.
- The volume `pero-linux-cargo` was used and holds nothing of this step.

## `ls -d ~/.pero`

At the start, at the pause and at the end: `ls: /Users/otiun/.pero: No such file or directory`. In every container `/home/pero/.pero` was absent before the first test and after the last.
