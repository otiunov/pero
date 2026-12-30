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

## Design 2, work in progress, NOT READY FOR REVIEW

Design iteration 2, by the designer, stopped on 2026-12-30 at about 16:20 UTC because the person paused the loop. This section says where the work stands, so that a session without memory can go on from it. It is not the section “Design 2” that the specification and case 63 point to: that one is written when the work is finished, and this one is then replaced by it.

### The state of the files

- `spec.md`, `test-cases.md` and `amendments.diff` agree with each other as they stand. Every change that the review asked for is written into them; no statement is half rewritten. They were **not read as a whole** after the last changes, so they are not ready for review.
- `spec.md` is built, not edited: its three parts and the program that joins them are scratch files, `target/design2-136/spec/part1.md`, `part2.md`, `part3.md` and `build_spec.py`, which git ignores. A change is made in a part, and `python3 target/design2-136/spec/build_spec.py`, run from the worktree, writes `spec.md` and `amendments.diff`. The program takes every old text of the sections 7 and 8 from the files of the other tasks and stops when one does not stand exactly once. If the scratch folder is gone, `spec.md` is the whole text and can be edited directly, but `amendments.diff` then has to be made again from the sections 7 and 8.
- Checked by script at the stop: 54 cases (A 31, U 10, R 6, C 6, I 1), no number twice; 46 statements X, S, Y, G, W and T in the specification, each with a row in the coverage table of `test-cases.md`; `amendments.diff` has 58 changes in ten files (35 of section 7, 23 of section 8), and `git apply --check --unidiff-zero tasks/136-config-open/amendments.diff` passes on the branch. It touches task folders only: no frozen line of a test changes.
- `docs/open-questions.md`: the section `## 136-config-open` is updated (A13 to A16, eleven entries for the person, “Design 2” marks in the older entries). No word of another section changed.
- `probe/`: trimmed as design review 1 ruled (finding 17). `Cargo.lock`, `extra/k.rs`, `extra/w.rs`, `extra/w2.rs` and the four `run/mac-*.sh` left the tree with `git rm`; commit 93e4bda has them, and “Design 1” above still names them. `src/main.rs` is the probe as the last runs used it. New: `run/linux-run7.sh`, `linux-run8.sh`, `linux-run9.sh`, and in `out/` their `.txt` and `.log` and `mac-design2-run1.txt`, `-run2.txt`, `-run3.txt`. In the three Mac outputs the path of the worktree is written `<worktree>`.
- The one text `/Users/` in `spec.md` is the folder `/Users/Shared` of macOS, in D19; it is no path of this machine.

### The findings of design review 1

| # | Level | State | What was done, and where |
| --- | --- | --- | --- |
| 1 | P0 | Done, to be read once more | One attempt keeps the text of every link that the system gave it, by the bytes of the walked path of the link, and uses it again: X12, D18, G3, X2, X3, X9. The limits that remain are in section 14. Cases 20 and 21 (swap) and 48 (unit) fail on the walk of design 1. Measured: M27, M28, M29 |
| 2 | P2 | Done, to be read once more | (a) macOS, a link that may not be read: refused and named, X14, D20, G2 (4), case 17, item 7 for 232 and 302, point 9 for the person. (b) `fs.protected_symlinks`: the walk keeps the rule, X13, D19, G2 (3), cases 16 and 47, T9, M32. Beside it D21: a mount with `nosymfollow` is not honoured, as a named difference and a point for the person |
| 3 | P2 | Done | X4 stays. G2 (8) names the difference, case 41 has the exception, case 18 is new, M34 |
| 4 | P2 | Done | Swap cases 22 and 23 (a file and a link in turn under one name, paced), unit case 49, a bullet in T5, M31 |
| 5 | P3 | Done | The swap cases take turns by one lock (T4, D16, the convention “The swap”); T6 says for what load its rates hold and has rows for the new cases; case 63 asks for at least 2 processors in the line of the system; M36 |
| 6 | P3 | Done | G6, A10, item 3 for 232 and 302 (a command of two steps), point 6 for the person, the correction in `docs/open-questions.md` |
| 7 | P3 | Done | Section 13, 222 and 210, item 3: the two-scan rule stays after 137 |
| 8 | P3 | Done | A bullet in T5; D4 left the Checks of the cases 30 and 35; case 52 holds it |
| 9 | P3 | Done | The bullet of T5 on a look that follows links, and a row of T6 |
| 10 | P3 | Done | The second row of the table in section 4; two rows more in case 43 |
| 11 | P3 | Done | G5 has the second exception; seen in M31 |
| 12 | P3 | Done | Case 70 |
| 13 | P3 | Done | Section 14, the limit of two links, says what it can give; not measured |
| 14 | P3 | Done | Section 8.3 (A9 of 026) and the new section 8.6 (`test-cases.md` of 026) |
| 15 | P3 | Done | Section 13, 200, item 1: “within one attempt of a step” |
| 16 | P3 | Half done | Case 63 names a folder of the task on the volume, and the corrected model is below. Not done: a sentence at the model of “Design 1” that it is replaced |
| 17 | P3 | Done | See “The state of the files”. `cargo metadata --no-deps --locked` of the workspace listed 15 packages and none below `tasks/`, before the trimming; to be run once more at the end |
| 18 | P3 | Done | D2, section 12 (028, 124, 138), the notes for 028 in section 13 |

The rulings of the main session: 137 stays a task of its own, and 222 and 210 depend on it (section 12, section 13); there is no 027, and the text for the comment of `open_regular` stands in section 8.5, to be taken as it stands by the next task of `pero-platform` that is published after 136 is merged (section 13); the task of the wrapper and the task of the platform crate it needs are in section 12 in the form of the board, with who waits.

### The decisions taken so far, and why

**Finding 1.** *One attempt has one text for one link.* The walk of design 1 asked the system for a link every time its path came to it. A path can cross one link more than once (a link inside a release whose text leads back through `current`), and one rename between two questions then gave the old text once and the new text once: a file that the path named at no moment, as `Ok`. Now an attempt keeps every text that the system gave it and takes the kept one when it comes to the same link again; a text that is used again counts toward the bound of 40, so a circle still ends there and at most 40 texts are kept; the second attempt starts with nothing kept, because it is made to see the path as it is now. “The same link” is the same walked path, byte for byte, which is how the walk knows an entry at all. Rejected: to narrow G3 to a path that crosses the link once (a wrong file would stay in the design); to ask every link again after the walk (it also closes the limit of two links, but under a link that is replaced again and again it turns right answers into the refusal of X8); to know a link by device and file number (two questions more for every part of every path). What remains, in section 14: two different links of one path that are both replaced within one read, the outer one first; and one link that the path reaches under two walked paths, on a volume that ignores case or a file system mounted twice. Neither was run.

**Finding 2 (b), decided two times.** First the walk asked for every link whether it lies in a folder that every user may write and that has the sticky bit, and whose it is. Run 7 then showed what Linux itself does: with `fs.protected_symlinks` at 1 it refuses such a link of another user only as the last part of a path, and follows it as a folder above a file. So the first shape was stricter than both systems, would have refused paths that both read (a link that an administrator who is not the user 0 put into `/tmp` or `/Users/Shared` for a folder), and cost one question for every link of every read. The decision as it stands: **X13 asks for a link at the last part only**, which means that nothing is still to go behind it but the folder mark at most; that holds again for the last part of the text of such a link, and also when the text of the link was kept from an earlier part of the same walk. The rule itself is that of Linux: followed when the owner of the link is the user of the daemon or the owner of the folder. It is applied on both systems and whatever the setting of the system is, without reading `/proc`. One corner differs from Linux: with `/.` behind such a link Linux follows it and the walk refuses; both reads refuse such a path anyway, because it asks for a folder. The owner and the text of a link are two questions; what can pass between them is a limit of section 14, and closing it is in the scope of 028.

**Finding 2 (a).** On macOS `readlink` needs the read permission of the link and the system’s own walk does not. No remedy exists with `std` alone that keeps G3: without the text the link can only be followed by the system, once for every question of the walk. So the walk refuses, with an error of the kind `PermissionDenied` that names the link (X14), the words for 232 and 302 tell the operator (`chmod -h a+r`, or another umask), and following such a link by a handle is in the scope of 028. It is a step back for one layout and a point for the person.

**A mount with `nosymfollow`** is the one place where the walk gives a file that a rule of the system refuses. `std` has no question for it; the remedy is a foreign call, in 028. Stated as D21, G2 (5), a limit and point 10 for the person, who may want 136 to wait. Not run.

**Finding 3.** X4 stays as it is: for a closed folder named with a `/` the walk says `PermissionDenied`, which is what an open of the system gives for a path into such a folder; `open_regular` with `Follow` says “a folder”. Both refuse, and G2 names it.

**Finding 5.** The swap cases run one at a time, by a lock of the support, because the fault of Linux needs a processor for each of the two threads: with one processor it never showed (M36).

**The tasks that follow,** in the form of the board, are in section 12 of the specification: `137-config-scan-links` (on the board); `028-platform-link-walk` (Platform: the walk moves beside `open_regular`; depends on 136, after 018); `124-wrapper-workdir-links` (Wrapper: the change into the working directory; depends on 028 and 123); `138-config-links-platform` (Config: `links.rs` leaves and the platform walk is called; depends on 028 and 137). 136 waits for none of them.

### The measurements of iteration 2

The probe, `probe/src/main.rs`, as “Design 1” describes it, with these additions: the layout `twice` (the path `cur/s` crosses the replaced link `cur` two times; right are `r1/a` and `r2/b`, and `r1/b` and `r2/a` are third files); `hard --link` (the name is a file by a hard link and a symbolic link in turn); the modes `sticky <path> 0` and `unreadable`; the readers `walk` (the walk of the specification), `walk-d1` (the walk of design 1), `walk-rule-all` (the rule of X13 for every link), `walk-look-other`, `walk-open-other` and `walk-open-follow` (one fault each); the flag `--sticky` (the folder of the link gets the mode 1777).

**Linux:** Docker Desktop on arm64, kernel 7.0.12-linuxkit, 12 processors, image `ubuntu:26.04`, rustc 1.101.0, as the ordinary user 1001, with a second user 1002 for the sticky folder; `fs.protected_symlinks` 1 and `fs.protected_hardlinks` 1; ext4 (the volume `pero-linux-ext4`, in a folder of the run that the run removed at its end), tmpfs, overlayfs. Three containers, `pero-linux-136-run7`, `-run8` and `-run9`, each started detached with `--rm`, with a `timeout` inside, the worktree mounted read-only and the scratch folder `target/design2-136` for output; each ended with `runner exit 0` and every call of the probe with exit 0. In run 7 the walk asked the question of X13 for every link; in run 8 for a link at the last part; in run 9 also for a kept text. **macOS:** Darwin 27.3.0 (macOS 27.3.1) on arm64, 12 processors, APFS, the ordinary user 502, 200 000 calls a line, always with `--no-delete`; three runs, one for each shape of the probe.

- *The path crosses the link two times.* The walk of design 1 gave a third file as `Ok`: on ext4 74 207 times in 4 000 000 calls with a pause between two moves, 994 178 in 4 000 000 without it, 1 572 422 in 4 000 000 with absolute texts; on tmpfs 950 563 in 2 000 000; on overlayfs 74 775 in 2 000 000; on macOS 9 225 and 8 639 in 200 000 without the pause, 1 124 with it, 24 605 with absolute texts. The walk of the specification: only the two files in 34 000 000 calls on ext4, 12 000 000 on tmpfs, 4 000 000 on overlayfs and 1 800 000 on macOS, in 25 runs of the probe (28 000 000 of the calls on Linux in run 7). `open_regular` with `Follow` gave a third file too: 11 261 in 2 000 000 on ext4 with 20 `NotFound`, 19 901 in 2 000 000 on tmpfs, 2 714 and 1 810 in 200 000 on macOS.
- *A file and a link in turn, with the pause.* The walk: only the two files, in 2 000 000 calls each on ext4 and tmpfs and 200 000 on macOS, with 12 681, 357 485 and 268 second attempts; and in 12 000 000 calls more on Linux and 400 000 on macOS. A look that files a link under “not a file”: that refusal 12 860, 49 466 and 144 times. An open step that takes a link for “not a file”: 2 972, 319 108 and 150 times. No second attempt: a refusal 16 507, 314 095 and 277 times. `Follow` at the open of the walked path: no wrong answer. Without the pause, 6 000 000 calls on ext4 and 4 000 000 on tmpfs: the two files, the error of X8 50 and 857 times, and the error of the system for a link that was not to be followed 112 and 105 times (the second exception of G5).
- *The walk where that of design 1 ran* (a link above the file with decoys, a link at the last part, the old target moved away, hard links, a pipe): only the two files, and with the pipe the file or a refusal, in 92 000 000 calls on ext4, 26 000 000 on tmpfs, 8 000 000 on overlayfs and 3 200 000 on macOS; 60 000 000 of the calls on Linux in run 7. In 8 000 000 of the calls on Linux and 600 000 on macOS the link lay in a folder of the mode 1777 of the user of the probe.
- *A link of the user 1002 in a folder of the mode 1777 of the user 0, on tmpfs, 13 paths, one call each* (run 9). As the last part of a path, to a file or a folder, also with `/` behind it, at the end of the text of a link of the reader, and as the last part after the path had crossed it once as a folder: the system `PermissionDenied`, the walk of design 1 the file or “a folder”, the walk the refusal of X13. As a folder above a file, also inside a link text: the file from all. A link of the reader, a link of the user 0, and a link of the user 1002 in a folder of the mode 0777: the file from all. With `/.` behind it: the system “a folder”, the walk the refusal. The same for 12 of 13 paths. The walk that asks for every link refused four paths more that the system reads.
- *A link with the mode 000* (`chmod -h`). macOS: `read_link` fails with `PermissionDenied`, the system gives the file, the walk of design 1 says `PermissionDenied`, the walk the error of X14. Linux, ext4: the command changes nothing and all give the file.
- *67 fixed paths, the system against the walk,* on ext4, tmpfs, overlayfs and macOS: 62 the same; 5 differ, the same five everywhere: the two of the link in a circle, and three for a closed folder with a `/` at its end (directly, through a link, by a link text that ends with `/`).
- *The cost of one read, nothing moved* (run 8; 2 000 000 calls, 200 000 on macOS). A link above the file, on ext4, tmpfs, overlayfs and macOS: `open_regular` alone 1.3, 1.3, 1.8 and 19.2 µs; the walk of design 1 4.2, 3.8, 4.5 and 28.1; the walk 4.2, 3.9, 4.6 and 26.7; the rule for every link 4.5, 4.1, 4.9 and 30.0. A link at the last part, on ext4 and macOS: 1.4 and 16.8; 5.4 and 33.2; the walk 5.8 and 34.3; in a folder of the mode 1777 6.2 and 35.3.
- *The fault of Linux by the number of processors* (`taskset`, `open_regular` with `Follow`, ext4; a link above the file with a folder as the decoy in 8 000 000 calls, and a link at the last part in 4 000 000): one processor 0 and 0 wrong answers; two 36 and 26; four 99 and 189; all twelve 46 and 44. The walk on two processors: only the two files in 8 000 000.
- An ordinary user can give an own folder the mode 1777 on APFS, ext4 and tmpfs: the flag `--sticky` of the probe checks the mode that it reads back.

Not run in iteration 2: anything as the user 0; a mount with `nosymfollow`; two links replaced within one read; a link crossed in two spellings on a volume that ignores case; `ln` and `mv` as commands; the refusal of X13 on macOS (no second user there) and with the setting of Linux at 0; a link that another user made under `umask 077` on macOS; the cases as tests; `scripts/check.sh`. No test with a named pipe ran on the Mac.

### A model for case 63, corrected (finding 16)

As the model of “Design 1”, with a folder of the task on the ext4 volume in the place of the volume’s own top folder, whose owner is left alone:

```bash
#!/bin/bash
set -u
exec > /out/run.log 2>&1
uname -sr; nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
E=/e/136-config-open-case63
mkdir "$E" || { echo "SETUP FAILED: $E is there already"; exit 3; }
chown pero "$E" /tgt
findmnt -n -T "$E" -o TARGET,FSTYPE,SOURCE
cat > /home/pero/go.sh <<'INNER'
set -u
E=/e/136-config-open-case63
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd /src
rustc --version; id -u; nproc
cargo test -p pero-acceptance --test config_open --locked --no-run >/out/build.log 2>&1 || { echo "BUILD FAILED"; tail -30 /out/build.log; exit 4; }
BIN=$(sed -n 's/.*Executable tests\/config_open\/main.rs (\(.*\))$/\1/p' /out/build.log | tail -1)
[ -x "$BIN" ] || { echo "NO BINARY"; exit 5; }
for i in 1 2 3 4 5 6 7 8 9 10; do
  TMPDIR=$E timeout 900 "$BIN" >/out/e-$i.out 2>/out/e-$i.err
  echo "run $i exit $?"
  grep "^test result" /out/e-$i.out
  grep -F "config_open: " /out/e-$i.err
done
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
# The tests remove their own temporary folders, so the folder of the run is empty here.
rmdir "$E" && echo "the folder of the run on the volume is removed"
```

The container is started as in “Design 1”. The script was not run: there is no target `config_open` yet.

### The next steps

1. Read `spec.md` and `test-cases.md` once as a whole and make them agree where they do not. The places that changed last and were read least: X13 and its scope (D19, X3, G2 (3), T9, the cases 16, 47 and 52); the rows M27 to M36 against the numbers above; T5 and T6 against those rows; the sections 13 to 16.
2. Consider one addition, not made: ask in section 4 that “is this link at the last part” be a function of the parts that are still to go, and give unit case 47 a part for it. No test that runs as an ordinary user can see the scope of X13 otherwise; today the reading of case 52 and the probe hold it (T9).
3. Write the final section “Design 2” in the place of this one: one line for each finding, the measurements, what did not run, the corrected model, the leftovers. Add to the model of “Design 1” the sentence that it is replaced.
4. Run the checks again: `build_spec.py`; `git apply --check --unidiff-zero` of the diff; the count of cases and the coverage of every statement; `cargo metadata --no-deps --locked` for packages below `tasks/`; `git status` for files outside the task folder and `docs/open-questions.md`.
5. Remove the build output of the scratch probe with `cargo clean --manifest-path target/design2-136/probe/Cargo.toml`, commit, and hand back with the tasks in the form of the board.

### Leftovers at the stop

No container of this design runs, and none is left: the three of iteration 2 ran with `--rm` and ended by themselves. No image was built or pulled, nothing was deleted on the Mac, and no process was ended with a signal.

- `target/design2-136/` in the task worktree, ignored by git, 95 MB, of which 93 MB are the build output of the scratch probe (`probe/target/`): the parts of the specification and the program that builds it (`spec/`), the scripts that made the changes (`tools/`), the scripts and the output of the runs (`out/`), and `mac-tmp/`, 61 folders that the runs on the Mac kept, some with a link of the mode 000 and one folder of the mode 1777. **The resumed session needs `spec/`.**
- `target/design1-136/`, 2.4 MB, from iteration 1.
- The Docker volume `pero-linux-target-136`, made by design 1: the build output of the probe on Linux.
- The volumes `pero-linux-cargo` and `pero-linux-ext4` were used and hold nothing of this design: each run removed its own folder on `/e`, and `/e` was empty after the last one.
