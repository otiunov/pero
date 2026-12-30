# 136-config-open: notes

## Design 1

Design iteration 1, by the designer. It wrote `spec.md`, `test-cases.md`, `amendments.diff`, this section, the folder `probe/` and the section `## 136-config-open` of `docs/open-questions.md`. No file under `crates/` or `tests/` was changed.

### What was decided

A decision of the person of 2026-12-30 binds the design: a secrets file or a workflow source may sit behind a symbolic link that is replaced while the daemon runs. The condition on the operator that 135 and 026 had instead is withdrawn for these two.

- **The remedy.** The two reads resolve the symbolic links of their path themselves, with `std::fs::read_link` for every part, and never ask the system to follow one. Then they look once at what the path without links names (`std::fs::symlink_metadata`), and open a regular file with `pero_platform::open_regular(…, LastLink::Refuse)`. One second attempt is made at once in two cases: a link stood where the walk had found none, or the attempt ended with `NotFound` after it had read at least one link. Never a third.
- **What it gives.** When a link on the path is replaced by a rename, a read answers for the old target or for the new one: the file there, whole, or the refusal that the same read gives for that target. Never a third file, never a mix, and no `NotFound` for one replacement whose old target is removed at once.
- **Where it lives.** A private module of `pero-config`, `src/links.rs`, with `std` alone. `pero-platform` does not change, and 136 waits for no other task.
- **The look in front** answers A1 of 135 for the callers: a mistake in a space file opens no pipe and no device, and no frozen test of 132 or 134 has to be reworded.
- **The owner check:** a new variant `SecretsError::ForeignOwner`, after the kind and before the mode.
- **The bound:** 40 links on both systems, with an error text of the crate.
- **Split off:** `137-config-scan-links` (the scan and the lookup of 134 follow links through the system too) and `027-platform-open-link-comment` (one comment of `open_regular`). Both depend on 136.
- **Swap cases** are strict on both systems; the two that move a link above the file carry a decoy that is a folder, so that every stray walk of the system ends in an answer that is not allowed.

### What was measured, and how

One program, `probe/src/main.rs` (a crate of its own, no part of the workspace; it depends on `crates/pero-platform` by path). `probe136 <mode> <base> <calls> [flags]` makes a layout in a new folder below `<base>`, starts a thread that replaces an entry by a rename again and again, calls a reader `<calls>` times, and prints one line with the count of every answer. The modes: `last` (the link is the last part), `above` (the link stands for a folder above the file), `gone` (the old target goes away after each move), `hard` (the name is the file itself, by hard links), `pipe` (a writer waits in the open of a named pipe), `chain` (a chain of links) and `fixed` (62 fixed paths). The readers (`--reader`): `open` is `open_regular` with `Follow`, as merged; `walk` is the remedy; `walk1` the remedy without its second attempt; `walk-nolook` the remedy without its look; `statfirst-walk` the remedy with a look by `std::fs::metadata` in front; `look-values` the remedy with the values of its look; `compare` the open-and-compare alternative; `stat`, `list`, `readlink` and `raw` ask the system one thing each. The flags are the fields of `Options` in that file: `--decoy` and `--decoy-folder` put a file or a folder of the same name where a stray walk lands, `--absolute` and `--long` choose the link text, `--paced` lets the swapper wait for the reader, `--move-away` moves a folder where the layout `gone` would remove it, `--pipe` gives the name to a named pipe in turn, `--no-swap` measures the cost with nothing moved, and `--no-delete` keeps the folder of the run.

**Linux.** Docker Desktop on this Mac: linux/arm64, kernel 7.0.12-linuxkit, 12 processors; the image `ubuntu:26.04`; rustc 1.101.0 from the volume `pero-linux-cargo`. Every run was one container, started as

```text
docker run -d --rm --name pero-linux-136-runN \
  -v <worktree>:/src:ro -v <worktree>/target/design1-136:/src/target/design1-136 \
  -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-136:/tgt \
  --tmpfs /t:exec,mode=1777 ubuntu:26.04 timeout <seconds> bash /src/target/design1-136/linux-runN.sh
```

and waited for by polling `docker ps`. The script sets the container up as its root (`apt-get`, `useradd`), and builds and runs everything as the user `pero`, id 1001, through `runuser`. `/e` is ext4 (`/dev/vda1`, `rw,relatime,discard`), `/t` a tmpfs, `/tmp` the overlayfs of the container. Six runs, each ended with `runner exit 0`. The scripts are in `probe/run/` as they ran, and their output in `probe/out/`: `linux-runN.txt` has one line for every call of the probe, `linux-runN.log` the system.

| Run | What | Rows of section 2 of the specification |
| --- | --- | --- |
| 1 | The fault as merged, in `last` and `above`, on the three file systems; `stat`, `list`, `readlink`; the remedy; `compare`; `gone` in the form that removes the folder; the cost | M1 to M11, M13, M14, M25; part of M12 |
| 2 | The writer on a pipe; the chain; the remedy without a decoy and with a link text of 91 bytes; the look in front | M22, M24, M19; part of M12 |
| 3 | The 62 fixed paths; the remedy in its final form, with the rules for `..` and for a text that ends in `/` | M23; part of M12 |
| 4 | `gone` in the form that moves the folder away, paced and not | M15 to M18 |
| 5 | The name as the file itself, by hard links, with a file and with a pipe | M20, M21 |
| 6 | The decoy as a folder: the fault, the look in front, and the remedy | M26; part of M12 and M13 |

The sums, counted from the output files by a script: the remedy in its full form ran 116 000 000 calls on ext4 in 11 runs of the probe, 12 000 000 on tmpfs in 3 and 8 000 000 on overlayfs in 2, in the layouts `last` and `above`, and every answer was one of the two files. `open_regular` with `Follow` under the same swaps, on ext4: a folder 185 times in 4 million calls for a link at the last part; `NotFound` 75 times in 8 million, the file of the same name in the folder of the link 61 and 97 times in 8 million, and with a folder as the decoy a refusal 34 to 50 times in 8 million, for a link above the file. On tmpfs and overlayfs: never, in 4 million calls of each layout.

**macOS.** Darwin 27.3 on arm64, 12 processors, APFS, as the ordinary user of the session. The probe was built with `cargo build --release` in its folder and run through the scripts `probe/run/mac-*.sh`, always with `--no-delete`, so that it removes nothing: every run keeps its folder below the scratch folder (see “Leftovers”). The layout `gone` ran only in its form `--move-away`, which moves the folder and removes nothing. 200 000 calls for each line of the layouts `last`, `above`, `gone` and `hard`, and 20 000 for each run of the mode `pipe`. The scripts are kept as they ran: they name the scratch folder `target/design1-136/` of the worktree, where a copy of the probe was built, so running one again needs that build first. Output: `probe/out/mac-smoke.txt` (the layouts `last` and `above`, every reader, and the cost), `mac-chain.txt`, `mac-fixed.txt`, `mac-gone.txt`, `mac-hard.txt`, `mac-pipe2.txt`.

**The writer on a pipe, and something that was not the probe.** In the first runs of the mode `pipe` on the Mac (`probe/out/mac-pipe.txt`) the writer came through also when the reader was the remedy, which opens nothing, at about its call 500. Two small programs, `probe/extra/w.rs` and `w2.rs`, showed that the probe was not the cause: a thread that waits in the open of a new named pipe in the scratch folder came through after about 10 ms, also when the program asked the system nothing at all, in 6 of 6 runs (`mac-w.txt`, at 13:31 UTC, while the container of run 1 had that folder mounted; it ended at 13:32). From 13:33 to 13:35, with no container of this design running, the writer never came through in 16 waits of 4 or 5 seconds (`mac-w2.txt`, `mac-w3.txt`, `mac-w4.txt`). The file sharing of the container tool is the likely cause. It was not looked into further, and it was not tried again during the later runs; a container of the main session was at work on this machine in the same hours, and the record cannot tell the two apart. The runs of `mac-pipe2.txt` were made at 13:59, between run 5 and run 6, and they are the ones that the specification quotes. On Linux, inside the container, the mode `pipe` had no such disturbance. The cases 8 and 15 carry a witness pipe for it.

`probe/extra/k.rs` printed the kinds of the errors of `std::fs::read_link` on the Mac (`probe/out/mac-k.txt`): `InvalidInput` for an entry that is no link and for a NUL byte, `NotADirectory` through a file, `InvalidFilename` for a part of 300 bytes. It was not run on Linux by itself: there the kinds `NotADirectory` and `InvalidFilename` show in the lines of the 62 fixed paths (`probe/out/linux-run3.txt`), and the kind for an entry that is no link is the one every call of the remedy on Linux went through.

### What was not run

- The cases of `test-cases.md` as tests: they are specified and not written. The remedy ran as the probe and not as code of `pero-config`.
- `scripts/check.sh`: the design changes no code.
- Anything as the user 0, on either system.
- A link that is removed and not replaced; `ln -sfn`; any shell command for replacing a link in one step.
- xfs, btrfs, network file systems; the links of `/proc`; a path of more than 4 096 bytes; access lists.
- The runner of the pull request check: its kernel and its processor are not those of the container.
- The layout `gone` in its removing form on the Mac, where no deletion was allowed.

### A model for case 63

A script for the inside of a container, after the model of the main session for 026. `/src` is the task worktree, read-only; `/out` a scratch folder of the worktree; `/cargo` the volume with the pinned toolchain; `/tgt` a build volume; `/e` a volume with an ext4 file system. The rules for containers on this machine are those that the main session gives with the task.

```bash
#!/bin/bash
set -u
exec > /out/run.log 2>&1
uname -sr; nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
chown pero /e /tgt /out
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE
cat > /home/pero/go.sh <<'INNER'
set -u
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd /src
rustc --version; id -u
cargo test -p pero-acceptance --test config_open --locked --no-run >/out/build.log 2>&1 || { echo "BUILD FAILED"; tail -30 /out/build.log; exit 4; }
BIN=$(sed -n 's/.*Executable tests\/config_open\/main.rs (\(.*\))$/\1/p' /out/build.log | tail -1)
[ -x "$BIN" ] || { echo "NO BINARY"; exit 5; }
for i in 1 2 3 4 5 6 7 8 9 10; do
  TMPDIR=/e timeout 600 "$BIN" >/out/e-$i.out 2>/out/e-$i.err
  echo "run $i exit $?"
  grep "^test result" /out/e-$i.out
  grep -F "config_open: " /out/e-$i.err
done
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
```

The container, with the worktree and one scratch folder mounted and nothing else of the machine:

```text
docker run -d --rm --name <a name the main session allows> \
  -v <worktree>:/src:ro -v <worktree>/target/<scratch>:/out \
  -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-136:/tgt \
  ubuntu:26.04 timeout 3000 bash /out/run.sh
```

### Leftovers

On the Mac nothing was deleted but the build output of the probe, with `cargo clean`, and no process was ended with a signal. One container, the first, was started attached by mistake; it was stopped with `docker stop pero-linux-136-run1` and started again detached. No container of this design is running, and none is left: all ran with `--rm`. No image was built or pulled.

- `target/design1-136/` in the task worktree, ignored by git, about 2.5 MB after the build output of the probe was removed with `cargo clean` (92 MB): the scratch copy of the probe, its scripts and all output; `kind/`, the three small programs of `probe/extra/` as built; `spec/`, the three parts of the specification and the program that joins them and writes `spec.md` and `amendments.diff`; `check/`, a script that compares the case numbers and the statement names of the two files; and `mac-tmp/`, the folders that the runs on the Mac kept, some with named pipes in them. It goes with the worktree, or by hand.
- The Docker volume `pero-linux-target-136`, made by this design: the build output of the probe on Linux, about 100 MB. The integration tester can use it for case 63. It is the person's to remove.
- The volumes `pero-linux-cargo` and `pero-linux-ext4` were used and not changed in what they hold for others: the probe removed its own folders on `/e` at the end of each run, and `/e` was empty after the last one.
