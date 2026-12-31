# 137-config-scan-links: notes

## Design 1

The designer wrote `spec.md`, `test-cases.md` and `amendments.diff`, the folder `probe/`, the section `## 137-config-scan-links` of `docs/open-questions.md`, and one empty line in the section of 136 there (specification, section 13, point 6). No product code and no test was written.

### What was decided

In short; the specification has the reasons.

- The scan and the lookup read every symbolic link themselves, with the walk of 136, and never ask the system to follow one (D1).
- One call is made of attempts. An attempt has one text for every link, asks every entry below the path that it walked, and asks every link again at its end (D2, D3). An attempt whose links changed is thrown away; there is a second attempt and never a third; then a refusal with a text of its own, carried by the `Read` variants that exist (D4, D5, D12).
- No public item changes. The lookup still returns the path as given (D6).
- An entry that is no link costs one question, as on main (D7). An attempt keeps at most 10 000 link texts (D8).
- The two reads of 136 are not touched (D9). The walk stays a private module, behind a border that holds no path, so that 138 swaps `src/links.rs` alone (D11).
- The six backlog findings of the code review of 136 are all taken (section 13): one unit test, one new acceptance case, three marked changes in the specification of 136, the comments of five fields, and the empty line.
- One task is proposed in another crate: `224-preflight-environment-links` (section 11).

### What was measured, and how

Everything in section 2 of the specification comes from one program, `probe/src/main.rs`, a package of its own with its own `[workspace]` table: `cargo metadata --no-deps --locked` of the workspace lists 15 packages and none below `tasks/`. It depends on `pero-config`, `pero-contracts` and `pero-platform` of the worktree by path, three folders up, and was built in the scratch folder `target/design1-137/probe/`, which lies as deep as `tasks/137-config-scan-links/probe/`. The copy in the task folder is byte for byte the program, the manifest and the lock file of the last runs.

The program has four readers: `control`, which calls `pero_config::scan_space` and `pero_config::resolve_workdir` as main has them; `new`, the scan and the lookup of the specification; `noend`, the same without the end check; and `fresh`, a scan that reads the links itself and walks the whole text anew for every question. Its modes:

- `fixed <place>`: the fixed layouts, `control` beside `new`, one line for each layout with `same` or `DIFF` (M1, M11).
- `swap <layout> <place> <calls> [--reader r] [--paced] [--absolute] [--spare-inside]`: one thread calls, a second replaces a link by a rename. Every answer is compared with the answer for the first tree and for the second, both taken before the swap starts, and counted as `first`, `second`, `refused` or `other`; `from_decoy` counts the other answers that hold something of the decoy. The layouts are those of the acceptance cases: `above` (case 20), `last` (21), `source` (22), `files` (23), `entry` (24), `gone` (25), `emptied` (26), `wabove` (27), `wlast` (28), `wgone` (29) (M2 to M6, M8, M12).
- `listing <place> <calls> [--plain n] [--spare-inside]`: one listing after the other while an entry of the folder is renamed over (M7).
- `cost <place> <calls> [--reader r] [--sources n] [--files n] [--behind-link] [--file-links]` and `cost-lookup <place> <calls> [--reader r] [--behind-link]`: the time of one call and the number of questions, nothing moved (M9; section 10).
- `secrets <place> <calls> [--fault] [--paced]`: `EnvFileSecrets` of main while the link of the secrets file leads in turn to a file of the user and to `/bin/sh`; `--fault` is a model of a read that takes the owner from a question about the path (M10).

Every call of the program makes its folders below the place that it is given and removes them itself when it ends.

**Linux.** Two runs, each one container that ended by itself:

```text
docker run --rm --name pero-linux-design1-137-runN \
  -v <worktree>:/src:ro -v <worktree>/target/design1-137:/src/target/design1-137 \
  -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-137:/tgt \
  --tmpfs /t:exec,mode=1777 ubuntu:26.04 timeout 5400 bash /src/target/design1-137/linux-runN.sh
```

The image is `ubuntu:26.04` on arm64, the kernel 7.0.12-linuxkit, 12 processors, `fs.protected_symlinks` 1, rustc 1.101.0. The setup ran as the root of the container; the build and every call of the program ran as the user `pero`, with the id 1001, each call under `timeout`. The three places: `/e/design1-137`, a folder of this design on the ext4 volume that other tasks use too; `/t`, a tmpfs; `/tmp`, the overlayfs of the container. Both runs ended with `runner exit 0`, and the listing at the end of each shows `/e/design1-137` empty. The scripts are `probe/run/linux-run1.sh` and `linux-run2.sh`, as they ran; the output is `probe/out/linux-runN.txt`, with `linux-runN.log` for the setup.

- Run 1: the fixed layouts, the swaps of every reader on the three places, the listing, the cost. It used the program before its last two changes: the mode `secrets`, and then the bound of E6 with the fixed layouts for the sticky folder, for the links that may not be read and for the bound.
- Run 2, with the last program: the fixed layouts again, the secrets read, `control` with more calls on ext4, and `new` with a paced swapper.

**The states of the program.** The program grew during the design: layouts, decoys, the count of the answers that come from a decoy, and modes were added between the runs. The four readers are the same code in every run, with one exception: the last change gave the reader `new` the bound of E6, which no layout of a swap comes near.

**macOS.** Darwin 27.3 on arm64, 12 processors, APFS, as the ordinary user of the session (502). The program was built with `cargo build --release --locked` in the scratch folder and run through `probe/run/mac-run1.sh` to `mac-run5.sh`, with `target/design1-137/mac-tmp/` as its place. In the copies of the scripts and of the output the path of the worktree on this machine reads `<worktree>`; nothing else was changed. The output: `probe/out/mac-run1-50000.txt` (every reader in every layout), `mac-run2.txt` (the listing, the layout `entry`, the spare link inside), `mac-source-new.txt`, `mac-run3.txt` (the secrets read), `mac-run4.txt` (the fixed layouts and the cost), `mac-fixed2.txt` (the fixed layouts with the last program) and `mac-run5.txt` (the reader `new` alone, with more calls, with the last program). `mac-run1-20000.txt` and `mac-fixed.txt` are of the first state of the program, before the decoys and the layout `entry` were added; of them the specification uses one line, the answer of `control` in the layout `wgone` (M6), and `control` is the code of main in every state.

**The totals.** `probe/run/sum_runs.py` adds the lines of the swaps over the files that are named to it, and `probe/out/sums.txt` is what it printed for the two Linux runs and `mac-run1-50000.txt`, `mac-run2.txt` to `mac-run5.txt` and `mac-source-new.txt`. The numbers of M5, M6 and M12 and of T5 and T6 are read from it: for the reader `new`, 33 100 000 scans and 49 500 000 lookups, none of them `other` but those of the layout with the spare link inside the space folder (M8), which the totals leave out.

### How the files are made

`spec.md` is built from parts that stay in the scratch folder `target/design1-137/spec/`: `part1.md` (sections 1 to 6), `measured.md` (the table of section 2), `catches.md` (the table of T7), `changes.py` (the changes of section 7, as data) and `part3.md` (sections 8 to 16). `target/design1-137/build_spec.py <worktree>` joins them, writes section 7 from `changes.py`, checks that every old text stands exactly once in its file and every new text exactly once in the result, and writes `spec.md`, `test-cases.md` and `amendments.diff`. `copy_record.py <worktree>` copied the probe. **A second iteration needs `target/design1-137/spec/` and the two programs**; without them the two files can be edited by hand, and then section 7 and `amendments.diff` must be kept the same by hand.

The diff is not applied by the design: the files of 134 and of 136 are as on main, and the developer applies it (W7; case 64).

### What was not run

Section 16 of the specification has the list. In short:

- The cases were not written out as tests, and no `pero-config` of this design exists: the frozen targets `config_sources`, `config_open` and `preflight_layers` were not run against it.
- Nothing ran as the user 0, and nothing with a link of a second user.
- A scan or a lookup that returns the refusal after one attempt was not staged as a reader of the probe (T7).
- `scripts/check.sh` was not run: the design changes documents only.
- A mount with `nosymfollow`, the links of `/proc`, a path longer than the system takes, a volume that ignores case, a network file system.

### A model for case 74

A script for the inside of a container, after the model of 136 for its case 63. `/src` is the task worktree, read-only; `/out` a scratch folder of the worktree; `/cargo` the volume with the pinned toolchain; `/tgt` a build volume; `/e` a volume with an ext4 file system. The rules for containers on this machine are those that the main session gives with the task. The script removes nothing: the tests remove their own temporary folders, and the folder of the run stays on the volume, empty, for the person.

```bash
#!/bin/bash
set -u
exec > /out/run.log 2>&1
uname -sr; nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
E=/e/137-config-scan-links-case74
mkdir -p "$E" || { echo "SETUP FAILED: $E"; exit 3; }
chown pero "$E" /tgt
findmnt -n -T "$E" -o TARGET,FSTYPE,SOURCE
cat > /home/pero/go.sh <<'INNER'
set -u
E=/e/137-config-scan-links-case74
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd /src
rustc --version; id -u; nproc
for target in config_links config_sources config_open; do
  cargo test -p pero-acceptance --test $target --locked --no-run >/out/build-$target.log 2>&1 || { echo "BUILD FAILED: $target"; tail -30 /out/build-$target.log; exit 4; }
done
bin() { sed -n "s/.*Executable tests\/$1\/main.rs (\(.*\))\$/\1/p" /out/build-$1.log | tail -1; }
BIN=$(bin config_links)
[ -x "$BIN" ] || { echo "NO BINARY"; exit 5; }
for i in 1 2 3 4 5 6 7 8 9 10; do
  TMPDIR=$E timeout 900 "$BIN" >/out/links-$i.out 2>/out/links-$i.err
  echo "run $i exit $?"
  grep "^test result" /out/links-$i.out
  grep -F "config_links: " /out/links-$i.err
done
for target in config_sources config_open; do
  TMPDIR=$E timeout 900 "$(bin $target)" >/out/$target.out 2>/out/$target.err
  echo "$target exit $?"
  grep "^test result" /out/$target.out
done
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
ls -la "$E"
```

The container, with the worktree and one scratch folder mounted and nothing else of the machine:

```text
docker run --rm --name <a name the main session allows> \
  -v <worktree>:/src:ro -v <worktree>/target/<scratch>:/out \
  -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-137:/tgt \
  ubuntu:26.04 timeout 3000 bash /out/run.sh
```

The script was not run: there is no target `config_links` yet.

### The checks at the end

- `python3 target/design1-137/build_spec.py <worktree>`: it wrote `spec.md`, `test-cases.md` and `amendments.diff`; 22 changes in three files, and every old text stood exactly once in its file.
- `git apply --check --unidiff-zero tasks/137-config-scan-links/amendments.diff` passes on the branch. The diff names files of task folders only, so no frozen line of a test changes.
- 45 cases, no number twice: A 20, U 11, R 7, C 6, I 1. Every statement P1 to P9, E1 to E7, N1 to N7, L1 to L3, H1 to H5, G1 to G3, W1 to W7 and T1 to T9 has a row in the coverage table of `test-cases.md`.
- `cargo metadata --no-deps --locked --format-version 1` of the workspace: 15 packages, none below `tasks/`.
- `git status`: only files below `tasks/137-config-scan-links/` and `docs/open-questions.md`. No file of the task folder names a path of this machine.

### Leftovers

No container of this design runs, and none is left: the two ran with `--rm` and ended by themselves. No image was built or pulled, nothing was deleted on the Mac but build output with `cargo clean`, and no process was ended with a signal.

- `target/design1-137/` in the task worktree, ignored by git: the parts of the specification and the two programs that build it and copy the record (`spec/`, `build_spec.py`, `copy_record.py`), the scratch copy of the probe with its lock file (`probe/`), the scripts and the output of the runs (`*.sh`, `out/`), `sum_runs.py`, `metadata.json` with `metadata.err`, and the empty folder `mac-tmp/`; about 0.7 MB. The build output of the probe on the Mac, `tgt-mac/`, 104 MB, was removed with `cargo clean`. **A second iteration needs `spec/` and the two programs.**
- The Docker volume `pero-linux-target-137`, made by this design: the build output of the probe on Linux. The integration tester can use it for case 74. It is the person’s to remove.
- The folder `/e/design1-137` on the Docker volume `pero-linux-ext4`: empty, as the listing at the end of run 2 shows. It is the person’s to remove.
- The volume `pero-linux-cargo` was used and holds nothing of this design.

## Design review 1

The review is `design-review-1.md`. These are its leftovers; nothing of them is tracked by git.

No container of the review runs, and none is left: all ran with `--rm`, under names that start with `pero-linux-dr1-137`, and ended by themselves. No image was built or pulled, nothing was deleted but build output with `cargo clean`, and no process was ended with a signal.

- `target/dr1-137/` in the task worktree, ignored by git: `copy/`, a copy of `crates`, `tests` and the workspace files in which `crates/pero-config` holds the reviewer's second implementation of the attempt (`src/dr1.rs`, and the changed `src/sources.rs`, `src/workdir.rs` and `src/lib.rs`); `probe/`, the reviewer's probe; `dprobe/`, a copy of the designer's probe that is built against that copy; four scripts; `out/`, the output of every run; and the empty folder `tmp/`. The build output of the three on the Mac was removed with `cargo clean`. It is the person's to remove. A `cargo clean` of the whole worktree would also take `target/design1-137/`.
- The folder `/tgt/dr1` on the Docker volume `pero-linux-target-137`: empty; the build output of the review in it was removed with `cargo clean`. It is the person's to remove.
- The folder `/e/dr1-137` on the Docker volume `pero-linux-ext4`: empty, as the listing at the end of the last run shows. It is the person's to remove.
- The volume `pero-linux-cargo` was used and holds nothing of this review.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design 1 after design review 1, before any code of the task. The branch was first updated with main (`040a26c`), without a conflict.

### Files

All new, all below `tests/acceptance/tests/config_links/`. No other file below `tests/acceptance/` was added or changed: no helper in `tests/acceptance/src/`, not `tests/acceptance/Cargo.toml`, not `Cargo.lock`. Cargo finds the target by its folder.

| File | What |
| --- | --- |
| `main.rs` | The rules of the target (T1 to T9) and the list of its modules |
| `support.rs` | The conventions: `Folder` (`t` and `c`), `dir`, `file`, `link`, `put`, the tree, the guard of a mode, the chain, the texts, `as_user_0` |
| `support/answers.rs` | The notation of the answers: `Scan(…)`, `SRead`, `Missing`, the faults, `look`, `Ok`, `WNotFound`, `WNotAFolder`, `WRead`, `WCannotEnter` |
| `support/swap.rs` | “The swap”: rounds, the lock of the target, the swapper with spare names and steps, the paced swapper, the reader, the guard, the lines |
| `support/secrets.rs` | The case folder and the provider of case 30, a copy of what `config_open` has |
| `on_the_way.rs` | Cases 1 and 4 |
| `bounds.rs` | Cases 2, 3 and 9 |
| `permissions.rs` | Cases 5 to 8 |
| `swapped_scan.rs` | Cases 20 to 26 |
| `swapped_lookup.rs` | Cases 27 to 29 |
| `swapped_secrets.rs` | Case 30 |

### Tests

Twenty tests, one for each case of kind A. No case is left out.

| Case | Test |
| --- | --- |
| 1 | `on_the_way::case_01_links_on_the_way_of_a_scan_are_read_and_the_result_names_the_paths_as_given` |
| 2 | `bounds::case_02_forty_links_on_one_way_are_read_and_forty_one_are_refused_with_the_text_of_the_crate` |
| 3 | `bounds::case_03_a_link_in_a_circle_ends_at_the_bound_of_the_crate_in_every_question` |
| 4 | `on_the_way::case_04_a_link_that_was_moved_or_removed_is_read_anew_by_the_next_call` |
| 5 | `permissions::case_05_a_link_of_the_user_in_a_sticky_folder_that_everybody_may_write_is_followed` |
| 6 | `permissions::case_06_a_link_that_may_not_be_read_is_refused_with_an_error_that_names_it` |
| 7 | `permissions::case_07_a_space_folder_that_may_not_be_searched_is_a_read_error_of_the_question_that_met_it` |
| 8 | `permissions::case_08_a_working_directory_that_may_not_be_entered_is_found_and_refused` |
| 9 | `bounds::case_09_an_attempt_reads_ten_thousand_links_and_refuses_one_more` |
| 20 | `swapped_scan::case_20_a_link_above_the_space_folder_that_is_replaced_gives_one_tree_or_the_refusal` |
| 21 | `swapped_scan::case_21_a_space_folder_that_is_a_link_which_is_replaced_gives_one_tree_or_the_refusal` |
| 22 | `swapped_scan::case_22_a_source_that_is_a_link_which_is_replaced_has_the_files_of_one_tree` |
| 23 | `swapped_scan::case_23_two_workflow_files_through_one_link_that_is_replaced_are_of_one_tree` |
| 24 | `swapped_scan::case_24_a_workflow_file_that_is_a_link_which_is_replaced_is_listed_once_and_is_one_file` |
| 25 | `swapped_scan::case_25_a_tree_that_is_moved_away_right_after_the_link_left_it_is_never_read_in_part` |
| 26 | `swapped_scan::case_26_a_tree_that_is_emptied_right_after_the_link_left_it_is_never_read_in_part` |
| 27 | `swapped_lookup::case_27_a_link_above_a_working_directory_that_is_replaced_gives_the_folder_of_one_tree` |
| 28 | `swapped_lookup::case_28_a_candidate_that_is_a_link_to_a_file_or_to_nothing_is_never_a_folder` |
| 29 | `swapped_lookup::case_29_a_lookup_never_falls_back_when_the_tree_behind_the_first_root_is_moved_away` |
| 30 | `swapped_secrets::case_30_a_secrets_link_to_a_file_of_the_user_and_to_one_of_another_user_in_turn` |

The target builds on main today, because the design adds no public name. `cargo clippy -p pero-acceptance --test config_links --locked -- -D warnings` and `cargo fmt --all -- --check` pass. `scripts/check.sh` is red on this branch until the code is there, because the target runs in it and fails against main, as the next section shows.

### Three things in the support that a row does not spell out

- **The wait of the paced swapper and the join (design review 1, finding 8).** The wait of the paced swapper is `while calls < n + 2 { if the stop flag is set { return } yield_now() }`, so a reader that has ended cannot hold the swapper. The swapper thread leaves a mark when it ends, in whatever way. The test sets the stop flag, waits for that mark with `wait_for`, and only then joins, so the watchdog covers the end of the swapper and no join can hold a test. The guard of a round does the same when the test fails, inside `catch_unwind`, because the watchdog is a panic and the guard may run while a failed test unwinds; a swapper that did not end is then named on standard error and not joined. Nothing that a case asserts changed.
- **The refusal in a paced case.** The cases 25, 26 and 29 do not allow the refusal. The reader reports it as an answer that is not allowed, and the message adds why (T6).
- **`as_user_0` for another user than 0.** The helper writes the line of the convention with the user id that runs the test. For the user 0 it is the line of the convention byte for byte. A case calls it only where its row says so, which is where the test found that it cannot check what it is for; should that ever be another user than 0, the line names that user, and the case does not pass in silence.

A failure message of a fixed case writes the result of a scan in the notation of the test cases, with a list of more than 30 entries shortened. The answer that a reader keeps is written so first, and then with `{:?}` as the convention asks.

### The state before the code

The target against main as merged into the branch. An ordinary user in every run. The logs are in `target/acc-137/logs/`.

**macOS on APFS, two runs** (`mac-main-1.*`, 7 passed and 13 failed; `mac-main-2.*`, 6 passed and 14 failed; the second ran while a container kept the machine busy). The numbers of the calls below are those of the second run; the first run failed the same cases with answers of the same kinds, case 29 apart.

- Pass on main: 1, 4, 5, 24, 28, 30, and 29 in the first run.
- Case 2 (a): `Read` with `FilesystemLoop`, “Too many levels of symbolic links (os error 62)”, where forty links are to be read.
- Case 3 (a): the same error of the system where the text `more than 40 symbolic links on the path` is expected.
- Case 6: `Scan([<c>/cur/space/app]; [<c>/cur/space/app/pero/a.yaml:3]; [])` where the refusal that names `<c>/cur` is expected: the system follows the link that may not be read.
- Case 7: `Read` with the path `<t>/space/pero` where `<t>/space/` is expected.
- Case 8, `tos`: `CannotEnter` with `PermissionDenied` where `Read` is expected.
- Case 9 (1): a fault `Read` with `FilesystemLoop` for `w000.yaml` and no file: the system refuses the forty links of a file.
- Case 20, round 1, call 1: the sources `b` and `c` with `b/pero/x.yaml:1` and `b/pero/y.yaml:1` and a fault `NotFound` for `c/pero`. Case 21, round 1, call 1 and case 22, round 1, call 16: mixes of the same kind. Case 23, round 1, call 67: `a.yaml:1` beside `b.yaml:2`. Case 25, round 1, call 195 and case 26, round 1, call 2: parts of two trees.
- Case 27, round 1, call 18: `CannotEnter` with `NotFound`.
- Case 29, second run only, round 1, call 219 664: `Ok(<t>/main/app)`, the fallback to the second root. In the first run it passed: `2 of 2 rounds passed; … 84597 calls returned, 1000 moves, 84597 times Ok …`.
- The lines of the cases that passed, second run: `case 24: 2 of 2 rounds passed; … 6000 calls returned, 5972 moves, 3149 times a.yaml of the size 1 …, 2851 times a.yaml of the size 2 …, 0 times the refusal`; `case 28: 2 of 2 rounds passed; … 598984 calls returned, 4073 moves, 279304 times NotAFolder …, 319680 times NotFound …, 0 times the refusal`; `case 30: 2 of 2 rounds passed; … 40000 calls returned, 14697 moves, 19524 times the value made-up-one of own.env, 20476 times ForeignOwner with the owner of /bin/sh`.

**Linux on ext4, one run** (`linux-main-ext4.*`; `config_links: the system: kernel 7.0.12-linuxkit; processors 12; … its mount /e, type ext4, source /dev/vda1, options rw,relatime`): 5 passed and 15 failed.

- Pass on main: 1, 4, 5, 6 (a link has no mode on Linux), 30 (`20 of 20 rounds passed; … 400000 calls returned, 776474 moves, 139176 times the value …, 260824 times ForeignOwner …`).
- Case 2 (b) and case 3 (a): `Read` with `FilesystemLoop`, “Too many levels of symbolic links (os error 40)”, where the text of the crate is expected. Case 7 and case 8: as on macOS. Case 9 (2): the result with 251 files where `more than 10000 symbolic links were read` is expected.
- Cases 20 to 23, round 1, call 1: mixes of two trees. Case 25 and case 26, round 1, call 4: a part of a tree.
- Case 24, round 9, call 144: the result without `a.yaml` and with the fault `NotAFile { path: S/app/pero/a.yaml }`. Eight rounds had passed: `8 of 20 rounds passed; … 24000 calls returned, 126574 moves, 11968 …, 12032 …`.
- Case 27, round 1, call 15: `CannotEnter` with `NotFound`. Case 28, round 1, call 494: `CannotEnter` with `NotADirectory`. Case 29, round 1, call 8139: `CannotEnter` with `NotFound`.

### The stand-in

To see the tests pass, a stand-in of the designed scan and lookup was written from the statements (P1 to P9, E1 to E7, N1 to N7, L1 to L3) in a scratch workspace, `target/acc-137/ws/`: a copy of `crates/` and of the workspace files in which `crates/pero-config` has one file more, `src/standin.rs`, and `scan_space` and `resolve_workdir` go through it; `tests/acceptance/tests` there is a link to the tests of the worktree, so the stand-in is always built with the tests as they are. Nothing of it is tracked. The environment variable `ACC137_FAULT` seeds one fault into it.

Every run below passed with 20 of 20 tests, and no run had a line with `did not`. On Linux: `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, the user `pero`.

| System | File system | Alone | Four copies at once |
| --- | --- | --- | --- |
| macOS | APFS | 1 run | 4 runs |
| Linux | ext4 (`/e/acc-137`) | 1 run | 4 runs |
| Linux | tmpfs (`/t`) | 1 run | 4 runs |
| Linux | overlayfs (`/tmp`) | 1 run | 4 runs |

So all eleven swap cases ran on ext4, on tmpfs and on overlayfs, five runs each (design review 1, finding 5). The lines of the runs that ran alone, as numbers: the rounds that passed, the calls that returned, the moves, the first answer, the second answer, the refusal where the case allows it.

| Case | APFS | ext4 | tmpfs | overlayfs |
| --- | --- | --- | --- | --- |
| 20 | 2 of 2; 6000; 11083; 629; 592; 4779 | 20 of 20; 60000; 357224; 22257; 21160; 16583 | 20 of 20; 60000; 854350; 22391; 22031; 15578 | 20 of 20; 60000; 325558; 12568; 12680; 34752 |
| 21 | 2 of 2; 6000; 11310; 596; 592; 4812 | 20 of 20; 60000; 348221; 23628; 22459; 13913 | 20 of 20; 60000; 863808; 22586; 22000; 15414 | 20 of 20; 60000; 326425; 12440; 12890; 34670 |
| 22 | 2 of 2; 6000; 10410; 1157; 1125; 3718 | 20 of 20; 60000; 446244; 23012; 23020; 13968 | 20 of 20; 60000; 910684; 23623; 22761; 13616 | 20 of 20; 60000; 293168; 25912; 26363; 7725 |
| 23 | 2 of 2; 6000; 9822; 2163; 2133; 1704 | 20 of 20; 60000; 539956; 18928; 18108; 22964 | 20 of 20; 60000; 1146966; 22718; 22580; 14702 | 20 of 20; 60000; 291013; 28887; 28786; 2327 |
| 24 | 2 of 2; 6000; 11788; 1766; 1787; 2447 | 20 of 20; 60000; 814492; 21010; 20398; 18592 | 20 of 20; 60000; 1821359; 22877; 23131; 13992 | 20 of 20; 60000; 554549; 23963; 24390; 11647 |
| 25 | 2 of 2; 6000; 2001; 2999; 3001 | 20 of 20; 60000; 29970; 29972; 30028 | 20 of 20; 60000; 29986; 29975; 30025 | 20 of 20; 60000; 29551; 29837; 30163 |
| 26 | 2 of 2; 6000; 1454; 3000; 3000 | 20 of 20; 60000; 29559; 29891; 30109 | 20 of 20; 60000; 29966; 29984; 30016 | 20 of 20; 60000; 19547; 29855; 30145 |
| 27 | 2 of 2; 100000; 41611; 62018; 37889; 93 | 20 of 20; 1000000; 3002450; 190026; 516113; 293861 | 20 of 20; 1000000; 6143099; 381990; 418502; 199508 | 20 of 20; 1000000; 2422405; 147679; 146748; 705573 |
| 28 | 2 of 2; 100000; 30288; 48827; 51172; 1 | 20 of 20; 1000000; 2693030; 183765; 224513; 591722 | 20 of 20; 1000000; 4002816; 450546; 457260; 92194 | 20 of 20; 1000000; 1520490; 308845; 320819; 370336 |
| 29 | 2 of 2; 40000; 3229; 40000 | 20 of 20; 400000; 192764; 400000 | 20 of 20; 400000; 198329; 400000 | 20 of 20; 400000; 131431; 400000 |
| 30 | 2 of 2; 40000; 13532; 18853; 21147 | 20 of 20; 400000; 766882; 131288; 268712 | 20 of 20; 400000; 1676699; 274336; 125664 | 20 of 20; 400000; 534314; 197389; 202611 |

No run against the stand-in gave an answer that is not allowed, and none ended by the watchdog. A run of the target against the stand-in takes about 20 seconds on the Mac and about a minute on Linux; four copies at once take about 50 and 85 seconds.

### The seeded faults

One run of the target for each fault and each place; on Linux the three places ran at once. The cases that failed, each with an answer that it names:

| Fault of the stand-in | APFS | ext4 | tmpfs | overlayfs |
| --- | --- | --- | --- | --- |
| No end check | 25, 26 | 25, 26, 29 | 25, 26, 29 | 25, 26, 29 |
| A text is kept for one question only, so for one root of a lookup, and the end check asks for the text read last | 23 | 23 | 23 | 23 |
| One attempt only | 25, 26, 29 | 25, 26, 29 | 25, 26, 29 | 25, 26, 29 |
| Three attempts | none | none | none | none |
| The system follows the link at the last part of a question | 2, 3, 6, 8, 9, 21, 22, 23 | 2, 3, 8, 9, 21, 22, 23, 28 | 2, 3, 8, 9, 21, 22, 23 | 2, 3, 8, 9, 21, 22, 23 |
| The refusal becomes an empty result (`Scan([]; []; [])`, or `NotFound` with every candidate) | 20 to 24, 27 | 20 to 24, 27 | 20 to 24, 27 | 20 to 24, 27 |

What was not caught, and where:

- **Three attempts: nowhere.** No acceptance case can tell a third attempt from the refusal; the unit cases 43, 44 and 46 count the attempts.
- **Texts kept for one root of a lookup: nowhere.** Only the scan shows the fault, in case 23. In the cases 27 and 29 the link lies on the way of the first root alone, so the two roots never share a text. The second layout of the unit case 46 holds L2.
- **No end check: not by case 29 on macOS.** There the lookup without the end check answered `Ok` with the first candidate 40 000 times. On Linux case 29 failed in round 1 on all three file systems, with `Ok(<t>/main/app)`. It is the limit that the designer names. The cases 25 and 26 catch the fault on both systems.
- **The system follows the last link: case 28 only on ext4.** There it failed in round 10, call 29 676, with `CannotEnter` and `NotADirectory`: the fault of the kernel. On tmpfs, on overlayfs and on APFS it passed with 0 answers of a third kind. Case 24 did not fail under this fault anywhere, and the cases 20 and 27 cannot see it, because their link is not at the last part. Case 6 sees it on macOS only.
- **An empty result for the refusal: not by case 28**, where `NotFound` with the one candidate is an allowed answer, and not by the paced cases, which never come to the refusal.
- The cases 1, 4, 5, 7 and 30 failed under no seeded fault. 1, 4, 5 and 30 also pass on main: they hold what must stay as it is.

### What each test catches, in short

| Case | Fails against main | Fails under a seeded fault |
| --- | --- | --- |
| 1, 4, 5 | No | None |
| 2, 3, 9 | Both systems | The system follows the last link |
| 6 | macOS | The system follows the last link, on macOS |
| 7 | Both systems | None |
| 8 | Both systems | The system follows the last link |
| 20 | Both systems | The empty result |
| 21, 22 | Both systems | The system follows the last link; the empty result |
| 23 | Both systems | A text kept for one question; the system follows the last link; the empty result |
| 24 | ext4, in round 9 of one run; not on macOS | The empty result. Nothing else: the limit that the designer names |
| 25, 26 | Both systems | No end check; one attempt only |
| 27 | Both systems | The empty result |
| 28 | ext4; not on macOS | The system follows the last link, on ext4 only: the limit that the designer names |
| 29 | ext4; on macOS in one run of two | No end check, on Linux only: the limit that the designer names; one attempt only, on both |
| 30 | No | None: the read of 136 is on main |

Nothing was strengthened beyond a row.

### Points for the designer

None of them stopped a case, and no row had to be guessed.

1. Case 24 failed against main on ext4 with a fault `NotAFile` for `a.yaml`: main lets the system follow the link, and the fault of the kernel answers for the folder that holds it. So against main the case does catch something by number; against the design it has nothing to catch, as the row says.
2. Case 29 failed against main on macOS in one run of two, at call 219 664, with `Ok(<t>/main/app)`. The stand-in without its end check passed the case on macOS. The limit of the row is about the design, and it held.
3. No acceptance case holds L2 or the number of attempts; see above. The unit cases 43, 44 and 46 do.
4. Under a swapper that is not paced the refusal is a common answer of the stand-in, built without optimization: in case 20, 80 % of the scans on APFS, 28 % on ext4, 58 % on overlayfs. The cases still saw both trees in every round, also with four copies at once.
5. The guard of a failed round adds “the swap was not seen” whenever the count of the first or of the second answer is 0, as the convention says. A round that fails at its first call with an answer that is not allowed therefore prints that line too.
6. `as_user_0` names the user that runs the test, as described above.

### What did not run

- Nothing ran as the user 0, on either system. No line with `did not check` or `did not run` was written in any run.
- Main ran on ext4 and on APFS only, not on tmpfs and overlayfs.
- Each seeded fault ran once in each place.
- `scripts/check.sh` as a whole was not run: it is red until the code is there.
- The 20 runs of case 72 are the integration tester's.

### Leftovers

No container of this step runs, and none is left: the two ran with `--rm`, under the names `pero-linux-acc-137-run1` and `pero-linux-acc-137-run2`, and ended by themselves. No image was built or pulled, nothing was deleted but build output with `cargo clean` inside the scratch workspace, and no process was ended with a signal.

- `target/acc-137/` in the task worktree, ignored by git, about 4 MB: `ws/`, the scratch workspace with the stand-in (its build output on the Mac was removed with `cargo clean`); four scripts (`linux-run1.sh`, `linux-run2.sh`, `mac-four.sh`, `mac-fault.sh`); `logs/`, the output of every run; and `tmp/` with eleven empty folders. It is the person's to remove.
- `target/debug/` in the task worktree: the build of the target against main, from this step. It was not cleaned, because a `cargo clean` of the worktree would also take the scratch of the design and of the review.
- The folder `/tgt/acc` on the Docker volume `pero-linux-target-137`: the build output of the target on Linux, against main (`/tgt/acc/main`) and against the stand-in (`/tgt/acc/standin`). It is the person's to remove.
- The folder `/e/acc-137` on the Docker volume `pero-linux-ext4`: empty, as the listing at the end of each run shows. It is the person's to remove.
- The volume `pero-linux-cargo` was used and holds nothing of this step.
