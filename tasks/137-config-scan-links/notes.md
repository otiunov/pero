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
