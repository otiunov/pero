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

**This model is replaced by the one in “Design 2” below and is not to be used** (design review 1, finding 16): it gives the top folder of the shared ext4 volume to the user of the run and puts the temporary folders of the tests directly into it, while other tasks use the volume. It stays here as the record of iteration 1.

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

## Design 2

Design iteration 2, by the designer, on 2026-12-30. Design review 1 (`design-review-1.md`) asked for changes: one P0, three P2, fourteen P3. This iteration changed `spec.md`, `test-cases.md`, `amendments.diff`, the folder `probe/`, this file and the section `## 136-config-open` of `docs/open-questions.md`. No file under `crates/` or `tests/` was changed, and no word of another section of `docs/open-questions.md`.

The person paused the loop in the middle of the iteration. The state at the pause is commit 777ff86, whose section of this file was marked as work in progress and not ready for review; this section takes its place. After the resume the two files were read as a whole, three changes of the board were written in (see “After the resume”), and the runs 10 and 11 on Linux and a fourth run on the Mac were made.

### The findings of design review 1

| # | Level | What was done | Where |
| --- | --- | --- | --- |
| 1 | P0 | Closed. One attempt keeps the text of every link that the system gave it, by the bytes of the walked path of the link, and uses it again; a text that is used again counts toward the bound of 40; a second attempt starts with nothing kept. The swap cases 20 and 21 and the unit case 48 fail on the walk of design 1. What remains is stated as two limits: two different links that are both replaced within one read, and one link under two walked paths | X12, D18, G3, X2, X3, X9; section 14; cases 20, 21, 48; M27 to M29 |
| 2 | P2 | Closed, both halves decided. (a) macOS, a link that may not be read: refused with an error that names the link. (b) `fs.protected_symlinks`: the walk keeps the rule of Linux, where Linux has it, which is the last part of a path. Beside them: a mount with `nosymfollow` is not honoured, stated as a difference and a limit. All three are points for the person | X14, D20, case 17; X13, D19, cases 16 and 47, T9, M32; D21; G2 (3) to (5); section 15, points 9 to 11 |
| 3 | P2 | Closed. X4 stays; the difference from `open_regular` with `Follow` for a closed folder named with a `/` is named, the unit case has the exception, and a fixed case is new | G2 (8), cases 18 and 41, M34 |
| 4 | P2 | Closed. Two swap cases with a file and a link in turn under one name, paced, and a unit case that calls the look and the open step on a link | Cases 22, 23, 49; T5; M31 |
| 5 | P3 | Done. The swap cases take turns by one lock of the support; T6 says for what load its rates hold; case 63 asks for the line with the file system and at least 2 processors | T4, D16, the convention “The swap”, T6, M36 |
| 6 | P3 | Done. Whether `ln -sfn` renames depends on the program; the words for the operator give a command of two steps | G6, A10, section 13 (232 and 302, item 3), section 15 point 6, `docs/open-questions.md` |
| 7 | P3 | Done. The two-scan rule for 222 and 210 stays after 137 | Section 13, 222 and 210, item 3 |
| 8 | P3 | Done. No run tells `Refuse` from `Follow` at the open; a search and a reading hold it | T5, cases 52 and 64; D4 left the Checks of the cases 30 and 35 |
| 9 | P3 | Done. What a fixed case sees of a look that follows links depends on what becomes of its error | T5, a row of T6 |
| 10 | P3 | Done. The second attempt alone decides | The second row of the table in section 4, X8, two rows more in case 43 |
| 11 | P3 | Done. The second exception of G5: the error of the system for a link that was not to be followed, after two moves in one call | G5, M31 |
| 12 | P3 | Done | Case 70 |
| 13 | P3 | Done. The limit of two links says what it can give; not measured | Section 14 |
| 14 | P3 | Done. The texts of 026 that the review named | Section 8.3 (A9 of 026), section 8.6 (`test-cases.md` of 026) |
| 15 | P3 | Done. “Within one attempt of a step” | Section 13, 200, item 1 |
| 16 | P3 | Done. Case 63 names a folder of the task on the volume; the corrected model is below, and the model of “Design 1” says that it is replaced | Case 63; this file |
| 17 | P3 | Done. The folder `probe/` is the record and nothing else: `Cargo.lock`, `extra/k.rs`, `extra/w.rs`, `extra/w2.rs` and the four `run/mac-*.sh` left the tree with `git rm` (commit 93e4bda has them, and “Design 1” above still names them). `cargo metadata --no-deps --locked` lists 15 packages and none below `tasks/` | Section 10 |
| 18 | P3 | Done, by the ruling: the walk stays in `pero-config` for 136 and moves into `pero-platform` with its first user outside `pero-config` | D2, section 12 (028, 125, 138), section 13 |

The rulings of the main session that came with the review: 137 stays a task of its own, and 222 and 210 depend on it; there is no 027, and the text for the comment of `open_regular` stands in section 8.5, to be taken as it stands by the next task of `pero-platform` that is published after 136 is merged; no frozen line changes.

### After the resume

- **The id 124 is taken.** The board gave it to `124-wrapper-links`. The task of the wrapper for the working directory is `125-wrapper-workdir-links`, in every place. **124 and 125 stay two tasks** (section 12): 124 is about names in the attempt folder, where a link is never right; 125 about the working directory of a step, where a link is right and must be followed without letting the system go astray. They share no code. 124 depends on 123 alone; 125 on 028, which depends on 136 and runs after 018, so one task would make a fix that a code review asked for wait for three tasks it does not need. They run one after the other, 124 first.
- **The tasks in the form of the board** are in section 12, each with what it depends on and who waits: `137-config-scan-links` (on the board; 136; 222, 210 and 138 wait), `028-platform-link-walk` (new; 136, after 018; 125 and 138 wait), `125-wrapper-workdir-links` (new; 028, after 124), `138-config-links-platform` (new; 028 and 137). **136 waits for none of them** and for no change of `pero-platform`. Whether 300 waits for 125 and 138 is the main session’s decision; section 12 recommends it and says what the assembly lacks without them.
- **X14 and `nosymfollow` are points for the person,** and so is X13: section 15, points 9 to 11, each with what an operator meets, the way out, the task that lifts it and what is asked.
- **“At the last part” is a function of the parts that are still to go,** which a unit test calls (section 4, case 47 (d)): an ordinary user can stage no link of another user, so no test that runs could otherwise tell a walk that asks in the wrong place. Thinking it through found one more path: a path and a link text that both end with `/` leave two folder marks behind the last link of the text. Linux takes that link for the last part; the probe of the runs 8 to 10 did not, and said “a folder” where Linux says `PermissionDenied`. X13 now says “no part but folder marks”, the probe has the one line, and run 11 shows both (M32).

### What was decided

- **Finding 1.** *One attempt has one text for one link.* The walk of design 1 asked the system for a link every time its path came to it. A path can cross one link more than once (a link inside a release whose text leads back through `current`), and one rename between two questions then gave the old text once and the new text once: a file that the path named at no moment, as `Ok`. “The same link” is the same walked path, byte for byte. Rejected: to narrow G3 to a path that crosses the link once; to ask every link again after the walk (under a link that is replaced again and again it turns right answers into the refusal of X8); to know a link by device and file number (two questions more for every part of every path).
- **Finding 2 (b), decided in steps.** First the walk asked for every link whether it lies in a folder that every user may write and that has the sticky bit, and whose it is (run 7). Run 7 showed what Linux itself does: with `fs.protected_symlinks` at 1 it refuses such a link of another user only as the last part of a path, and follows it as a folder above a file. So the first shape was stricter than both systems and cost a question for every link. **The rule as measured, and as X13 keeps it:** a symbolic link in a folder that every user may write and that has the sticky bit is not followed when it belongs neither to the caller nor to the owner of the folder, and only where the link is at the last part: nothing is still to go behind it but folder marks. That holds again for the last part of the text of such a link, and also when the text of the link was kept from an earlier part of the same walk (run 9). It is applied on both systems and whatever the setting of the system is. One corner differs from Linux: with `/.` behind such a link Linux follows it and the walk refuses; both reads refuse such a path anyway, because it asks for a folder.
- **Finding 2 (a).** On macOS `readlink` needs the read permission of the link and the system’s own walk does not. No remedy exists with `std` alone that keeps G3. So the walk refuses, with an error of the kind `PermissionDenied` that names the link (X14); following such a link by a handle is in the scope of 028.
- **A mount with `nosymfollow`** is the one place where the walk gives a file that a rule of the system refuses (D21). `std` has no question for it; the remedy is a foreign call, in 028. Not run.
- **Finding 3.** X4 stays: for a closed folder named with a `/` the walk says `PermissionDenied`, which is what an open of the system gives for a path into such a folder.
- **Finding 5.** The swap cases run one at a time, because the fault of Linux needs a processor for each of the two threads (M36).

### How the files are made

`spec.md` is built, not edited: its three parts and the program that joins them are scratch files, `target/design2-136/spec/part1.md`, `part2.md`, `part3.md` and `build_spec.py`, which git ignores. A change is made in a part, and `python3 target/design2-136/spec/build_spec.py`, run from the worktree, writes `spec.md` and `amendments.diff`. The program takes every old text of the sections 7 and 8 from the files of the other tasks and stops when one does not stand exactly once. If the scratch folder is gone, `spec.md` is the whole text and can be edited directly, but `amendments.diff` then has to be made again from the sections 7 and 8.

### What was measured, and how

The probe, `probe/src/main.rs`, as “Design 1” describes it, with these additions: the layout `twice` (the path `cur/s` crosses the replaced link `cur` two times; right are `r1/a` and `r2/b`, and `r1/b` and `r2/a` are third files); `hard --link` (the name is a file by a hard link and a symbolic link in turn); the modes `sticky <path> 0` (one path that the script laid out, asked of the system and of every shape of the walk) and `unreadable`; the readers `walk` (the walk of the specification), `walk-d1` (the walk of design 1), `walk-rule-all` (the rule of X13 for every link), `walk-look-other`, `walk-open-other` and `walk-open-follow` (one fault each); the flag `--sticky` (the folder of the link gets the mode `1777`).

**Linux:** Docker Desktop on arm64, kernel 7.0.12-linuxkit, 12 processors, image `ubuntu:26.04`, rustc 1.101.0, as the ordinary user 1001, with a second user 1002 for the sticky folder; `fs.protected_symlinks` 1 and `fs.protected_hardlinks` 1; ext4 (the volume `pero-linux-ext4`, in a folder of the run that the run removed with `rmdir` at its end), tmpfs, overlayfs. Five containers, `pero-linux-136-run7` to `-run11`, each started as

```text
docker run -d --rm --name pero-linux-136-runN \
  -v <worktree>:/src:ro -v <worktree>/target/design2-136:/src/target/design2-136 \
  -v pero-linux-cargo:/cargo -v pero-linux-ext4:/e -v pero-linux-target-136:/tgt \
  --tmpfs /t:exec,mode=1777 ubuntu:26.04 timeout <seconds> bash /src/target/design2-136/linux-runN.sh
```

and waited for by polling `docker ps`. The setup runs as the root of the container, the build and every call of the probe as the user `pero`. Each run ended with `runner exit 0`, every call of the probe with exit 0, and the folder of the run on `/e` was removed. The scripts are in `probe/run/` as they ran and the output in `probe/out/` (`linux-runN.txt` one line for every call, `linux-runN.log` the system).

| Run | Where the walk asks the question of X13 | Calls of the probe | What |
| --- | --- | --- | --- |
| 7 | For every link | 66 | Everything of iteration 2 once: `twice`, a file and a link in turn with one fault each, the layouts of design 1, the fixed paths, five paths in the sticky folder, a link with the mode 000, the cost, `taskset` |
| 8 | For a link at the last part, not for a kept text | 54 | The swaps again for the walk, without the faults and without `taskset`; eleven paths in the sticky folder; the fixed paths; the cost of each shape, with the walk of design 1 and the walk with the rule for every link beside the walk |
| 9 | As the specification has it, with one folder mark at most behind the link | 32 | Thirteen paths in the sticky folder, among them one that crosses the link of the other user two times; a shorter repeat of the swaps |
| 10 | The same | 42 | Calls for that shape: `twice`, a file and a link in turn, the layouts of design 1; controls beside them: the walk of design 1 in `twice`, and `open_regular` with `Follow` in the two layouts of the fault of Linux |
| 11 | As the specification has it: any number of folder marks behind the link | 48 | Seventeen paths in the sticky folder, with the question of the runs 8 to 10 beside the final one; the swaps again; the fixed paths; the cost |

Run 10 began at 19:07 UTC and ended at 19:20, run 11 from 19:21 to 19:28; the load was 2.0 at most (the first field of `/proc/loadavg`, at the start and at the end of each: 0.23 and 2.00, 0.87 and 1.34), so the two threads of a call of the probe had a processor each.

**The rule of X13, and how to repeat it.** Part (1) of `probe/run/linux-run11.sh` lays out, on the tmpfs `/t`, a folder `/t/pub` of the mode `1777` that belongs to the user 0, with links of the user 1002 in it to a file and to a folder of the user 1001, and asks seventeen paths as the user 1001, each with `probe136 sticky <path> 0`. One line of the output gives, for one path, the answer of the system (`open_regular` with `Follow`), of the walk of design 1, of the walk with the rule for every link, of the walk with one folder mark at most, and of the walk. What it shows (`probe/out/linux-run11.txt`, the lines that start with `mode=sticky`):

- `/t/pub/foreign`, `/t/pub/foreign-dir`, `/t/pub/foreign-dir/`: the link of the other user is the last part. The system: `PermissionDenied`. The walk: the refusal of X13. The walk of design 1: the file, or “a folder”.
- `/t/pub/foreign-dir/f`: the same link stands for a folder above the file. The system gives the file, and so does the walk. The walk with the rule for every link refuses it.
- `/t/links/to-foreign`, `/t/links/to-foreign-dir/`, `/t/links/tfd-slash`, `/t/links/tfd-slash/`: the link of the other user is the last part of the text of a link of the reader. The system: `PermissionDenied`. The walk: the refusal. For the last path, where the path and the text both end with `/`, the walk with one folder mark at most says “a folder”.
- `/t/links/to-foreign-dir/f`, `/t/links/via`, `/t/links/tfd-slash/f`: above the file, inside a text. The file from the system and from the walk.
- `/t/pub/foreign-dir/back`, where `back` is a link of the reader to `/t/pub/foreign-dir`: the path crosses the link of the other user first as a folder above and then as its last part. The system: `PermissionDenied`. The walk: the refusal, for the text that it had kept. `/t/pub/foreign-dir/back/f`: the file.
- `/t/pub/mine`, `/t/pub/of-root` (a link of the owner of the folder) and `/t/open/foreign` (a folder of the mode `0777` without the sticky bit): the file from all.
- `/t/pub/foreign-dir/.`: the system “a folder”, the walk the refusal. The one path of the seventeen where they differ.

To repeat it: copy `tasks/136-config-open/probe/` to a scratch folder `target/<name>/probe` of the worktree (the path to `crates/pero-platform` in its manifest then still holds), make `target/<name>/out`, copy the script there, and start the container as above with `target/<name>` mounted at `/src/target/design2-136`, which is the path that the script names. The tracked probe has no lock file, and the script builds with `--locked`: write one first with `cargo generate-lockfile --manifest-path target/<name>/probe/Cargo.toml`. Part (1) alone takes a second; the whole run took seven minutes. The runs 9 and 10 have the first thirteen paths with the same answers.

**The numbers on Linux.** “The walk as it stands” is that of the runs 9 to 11; the one line that changed before run 11 touches only a path with two folder marks, and no layout with a swap has a folder mark.

- *The path crosses the link two times* (`twice`). The walk of design 1 gave a third file as `Ok`: on ext4 74 207 times in 4 000 000 calls with a pause between two moves, 994 178 in 4 000 000 without it, 1 572 422 in 4 000 000 with absolute texts; on tmpfs 950 563 in 2 000 000; on overlayfs 74 775 in 2 000 000 (run 7); and again in run 10, beside the walk: 78 286 in 2 000 000 on ext4 and 938 315 in 2 000 000 on tmpfs. The walk: only the two files in 68 000 000 calls on ext4, 28 000 000 on tmpfs and 8 000 000 on overlayfs. Of these, run 7 made 28 000 000 and run 8 16 000 000; **the walk as it stands made 60 000 000: 38 000 000 on ext4, 18 000 000 on tmpfs and 4 000 000 on overlayfs** (run 9: 4, 2 and 0 million; run 10: 24, 10 and 2; run 11: 10, 6 and 2), with and without the pause and with relative and absolute texts. `open_regular` with `Follow` gave a third file too: 11 261 in 2 000 000 on ext4 with 20 `NotFound`, 19 901 in 2 000 000 on tmpfs.
- *A file and a link in turn, with the pause.* The walk: only the two files in 2 000 000 calls each on ext4 and tmpfs (run 7, with 12 681 and 357 485 second attempts), and in 28 000 000 calls more, 20 000 000 of them by the walk as it stands: 12 000 000 on ext4, of which 4 000 000 in a folder of the mode `1777`, and 8 000 000 on tmpfs. A look that files a link under “not a file”: that refusal 12 860 and 49 466 times in 2 000 000. An open step that takes a link for “not a file”: 2 972 and 319 108 times. No second attempt: a refusal 16 507 and 314 095 times. `Follow` at the open of the walked path: no wrong answer. Without the pause, 6 000 000 calls on ext4 and 4 000 000 on tmpfs: the two files, the error of X8 50 and 857 times, and the error of the system for a link that was not to be followed 112 and 105 times (the second exception of G5).
- *The walk where that of design 1 ran* (a link above the file with decoys, a link at the last part, the old target moved away, hard links, a pipe): only the two files, and with the pipe the file or a refusal, in 164 000 000 calls on ext4, 56 000 000 on tmpfs and 14 000 000 on overlayfs. Of these, run 7 made 60 000 000 and run 8 50 000 000; **the walk as it stands made 124 000 000: 84 000 000 on ext4, 34 000 000 on tmpfs and 6 000 000 on overlayfs** (run 9: 12, 4 and 0 million; run 10: 50, 20 and 4; run 11: 22, 10 and 2). In 18 000 000 of all these calls the link lay in a folder of the mode `1777` of the user of the probe. The control of run 10, `open_regular` with `Follow` on ext4: a refusal for a folder 27 times in 8 000 000 calls with the link above the file and 38 times in 4 000 000 with the link at the last part, so the fault of Linux was there to be met while the walk ran.
- *67 fixed paths, the system against the walk,* on ext4, tmpfs and overlayfs (runs 7, 8, 9 and 11): 62 the same; 5 differ, the same five everywhere: the two of the link in a circle, and three for a closed folder with a `/` at its end (directly, through a link, by a link text that ends with `/`).
- *A link with the mode 000* (`chmod -h`), on ext4: the command changes nothing and all readers give the file.
- *The cost of one read, nothing moved* (2 000 000 calls). A link above the file, on ext4, tmpfs and overlayfs: `open_regular` alone 1.3, 1.3 and 1.8 µs; the walk of design 1 4.2, 3.8 and 4.5; the walk 4.2, 3.9 and 4.6 (run 8) and 4.5, 3.9 and 4.5 (run 11); the rule for every link 4.5, 4.1 and 4.9. A link at the last part, on ext4: 1.4; 5.4; the walk 5.8; in a folder of the mode `1777` 6.2.
- *The fault of Linux by the number of processors* (`taskset`, `open_regular` with `Follow`, ext4; a link above the file with a folder as the decoy in 8 000 000 calls, and a link at the last part in 4 000 000): one processor 0 and 0 wrong answers; two 36 and 26; four 99 and 189; all twelve 46 and 44. The walk on two processors: only the two files in 8 000 000.

**macOS:** Darwin 27.3.0 (macOS 27.3.1) on arm64, 12 processors, APFS, the ordinary user 502, 200 000 calls a line, always with `--no-delete`, so that a run removes nothing; four runs, of 25, 23, 12 and 12 calls of the probe, all with exit 0 (`probe/out/mac-design2-run1.txt` to `-run4.txt`, with the path of the worktree written `<worktree>`). Run 1 had the rule of X13 for every link, run 2 for the last part, run 3 also for a kept text, run 4 the walk as it stands. The scripts of these runs are not kept in the tree: they named the build of a scratch copy.

- `twice`: the walk of design 1 gave a third file 9 225 and 8 639 times in 200 000 calls without the pause, 1 124 times with it, 24 605 times with absolute texts; `open_regular` with `Follow` 2 714 and 1 810 times. The walk: only the two files in 2 400 000 calls, 1 200 000 of them by the walk as it stands.
- A file and a link in turn: the walk only the two files, in 800 000 calls with the pause over the four runs (268, 244, 255 and 307 second attempts) and in 400 000 without it; the faults as on Linux, with the pause: a look that takes a link for “not a file” 144 times in 200 000, an open step 150, no second attempt 277.
- The layouts of design 1: only the two files in 4 000 000 calls, 800 000 of them in a folder of the mode `1777` of the user.
- A link with the mode 000: `read_link` fails with `PermissionDenied`, the system gives the file, the walk of design 1 says `PermissionDenied`, the walk gives the error of X14.
- 67 fixed paths: 62 the same, and the same five differ as on Linux.
- The cost, nothing moved: a link above the file, `open_regular` alone 19.2 µs, the walk of design 1 28.1, the walk 26.7 (run 2) and 28.9 (run 4), the rule for every link 30.0; a link at the last part 16.8, 33.2, 34.3 and, in a folder of the mode `1777`, 35.3.
- An ordinary user can give an own folder the mode `1777` on APFS, ext4 and tmpfs: the flag `--sticky` of the probe checks the mode that it reads back.

### What was not run

- Anything as the user 0, on either system.
- A mount with `nosymfollow`.
- Two different links of one path that are both replaced within one read; a link that a path crosses in two spellings on a volume that ignores case.
- `ln` and `mv` as commands, on either system.
- The refusal of X13 on macOS, where no second user was at hand, and on a Linux whose setting is 0.
- A link that another user made under `umask 077` on macOS: the link of the probe had its mode taken away by its owner.
- The cases of `test-cases.md` as tests, and `scripts/check.sh`: the design changes no code.
- A named pipe on the Mac, in iteration 2.
- The controls of run 10 were not repeated in run 11.

### A model for case 63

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

The container is started as the model of “Design 1” says, with the worktree read-only at `/src`, one scratch folder at `/out`, and the three volumes. The script was not run: there is no target `config_open` yet.

### The checks at the end

- `python3 target/design2-136/spec/build_spec.py`: it wrote `spec.md` and `amendments.diff`, 58 changes in ten files (35 of section 7, 23 of section 8), and every old text stood exactly once in its file.
- `git apply --check --unidiff-zero tasks/136-config-open/amendments.diff` passes on the branch. The diff names files of task folders only, so no frozen line of a test changes.
- 54 cases, no number twice: A 31, U 10, R 6, C 6, I 1. Every statement X1 to X14, S1 to S7, Y1 to Y3, G1 to G7, W1 to W6 and T1 to T9 has a row in the coverage table of `test-cases.md`.
- `cargo metadata --no-deps --locked --format-version 1` of the workspace: 15 packages, none below `tasks/`.
- `git status`: only files below `tasks/136-config-open/` and `docs/open-questions.md`. No tracked file of the task names a path of this machine; the text `/Users/` in `spec.md`, in `docs/open-questions.md` and here is the folder `/Users/Shared` of macOS.

### Leftovers

No container of this design runs, and none is left: the five of iteration 2 ran with `--rm` and ended by themselves. No image was built or pulled, nothing was deleted on the Mac but build output with `cargo clean`, and no process was ended with a signal.

- `target/design2-136/` in the task worktree, ignored by git, 1.6 MB after the build output of the scratch probe was removed with `cargo clean` (92 MB): the parts of the specification and the program that builds it (`spec/`), the scripts that made the changes (`tools/`), the scripts and the output of the runs (`out/`), the scratch copy of the probe with its lock file, and `mac-tmp/`, 73 folders that the runs on the Mac kept, some with a link of the mode 000 and some of the mode `1777`. **A third iteration needs `spec/`.**
- `target/design1-136/`, 2.4 MB, from iteration 1.
- The Docker volume `pero-linux-target-136`, made by design 1: the build output of the probe on Linux, about 100 MB. The integration tester can use it for case 63. It is the person’s to remove.
- The volumes `pero-linux-cargo` and `pero-linux-ext4` were used and hold nothing of this design: each run made a folder of its own on `/e` and removed it with `rmdir` at its end, and the listing at the end of run 11 shows `/e` empty.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 2 approved them, before the code. The branch was first updated with main `6f11752` (merge commit `3907454`, no conflict). The implementation code of `pero-config` and the folder `probe/` were not read.

### Files

All nine are new, in the new target `config_open`. No file under `tests/acceptance/` that existed on main was changed, the manifest `tests/acceptance/Cargo.toml` included (W2): Cargo finds the target by its folder. No frozen test of another task was changed, and none has to change.

| File | What it holds |
| --- | --- |
| `tests/acceptance/tests/config_open/main.rs` | The rules T1 to T7 of the target and the list of modules |
| `tests/acceptance/tests/config_open/support.rs` | The conventions of `test-cases.md`: the folders `t` and `c`, the case folder, `named`, `file`, `link`, `hard`, `pipe`, `put`, the guard of a mode, `ready`, `scan`, `kept`, `threaded`, `as_user_0`, and the comparisons of the answers |
| `tests/acceptance/tests/config_open/support/pipe.rs` | “A writer on a pipe”: the tested pipe, the witness pipe, 2 000 calls and 2 000 calls of the control, and the `did not run` line |
| `tests/acceptance/tests/config_open/support/swap.rs` | “The swap”: the turn lock, the rounds by system, the swapper with its pause, the floors, the line of numbers of a case and the line of the system on Linux |
| `tests/acceptance/tests/config_open/owner.rs` | Cases 1 to 4. The only file that names `SecretsError::ForeignOwner` |
| `tests/acceptance/tests/config_open/secrets.rs` | Cases 5 to 9 |
| `tests/acceptance/tests/config_open/workflow.rs` | Cases 10 to 15 |
| `tests/acceptance/tests/config_open/refusals.rs` | Cases 16 to 18 |
| `tests/acceptance/tests/config_open/swapped.rs` | Cases 20 to 23 and 30 to 38 |

### Tests

31 tests, one for each case of kind A.

| Case | Test |
| --- | --- |
| 1 | `case_01_foreign_owner_has_the_fields_and_the_text_of_the_specification` |
| 2 | `case_02_a_file_of_another_owner_is_refused_although_the_user_can_read_it` |
| 3 | `case_03_the_owner_is_that_of_what_a_link_leads_to` |
| 4 | `case_04_a_secrets_file_that_its_owner_may_not_read_is_a_read_error` |
| 5 | `case_05_a_secrets_file_behind_links_is_read_as_the_one_file_behind_them` |
| 6 | `case_06_what_the_links_lead_to_decides_the_refusal` |
| 7 | `case_07_forty_links_are_read_and_forty_one_are_refused_on_both_systems` |
| 8 | `case_08_a_secrets_file_that_is_a_named_pipe_is_refused_and_not_opened` |
| 9 | `case_09_a_secrets_link_that_is_moved_is_followed_to_where_it_leads_now` |
| 10 | `case_10_a_workflow_file_behind_links_is_read_and_nothing_of_the_walk_shows` |
| 11 | `case_11_a_kept_workflow_file_walks_its_text_anew_at_every_call` |
| 12 | `case_12_a_workflow_file_that_became_a_link_is_read_by_what_the_link_leads_to` |
| 13 | `case_13_the_dots_in_the_text_of_a_path_are_walked` |
| 14 | `case_14_no_owner_and_no_mode_of_a_workflow_file_is_checked` |
| 15 | `case_15_a_workflow_file_that_became_a_named_pipe_is_refused_and_not_opened` |
| 16 | `case_16_a_link_of_the_user_in_a_sticky_folder_that_everybody_may_write_is_followed` |
| 17 | `case_17_a_link_that_may_not_be_read_is_refused_with_an_error_that_names_it` |
| 18 | `case_18_a_closed_folder_named_with_a_slash_at_its_end_may_not_be_searched` |
| 20 | `case_20_a_secrets_path_that_crosses_the_replaced_link_twice_names_no_third_file` |
| 21 | `case_21_a_workflow_path_that_crosses_the_replaced_link_twice_names_no_third_file` |
| 22 | `case_22_a_secrets_file_and_a_link_in_turn_are_read_as_one_of_the_two` |
| 23 | `case_23_a_workflow_file_and_a_link_in_turn_are_read_as_one_of_the_two` |
| 30 | `case_30_a_secrets_link_that_is_replaced_gives_the_bytes_and_the_mode_of_one_file` |
| 31 | `case_31_a_link_above_a_secrets_file_that_is_replaced_never_leads_to_the_decoy` |
| 32 | `case_32_a_secrets_folder_that_is_moved_away_at_once_is_never_missing` |
| 33 | `case_33_a_secrets_name_that_is_two_files_in_turn_gives_the_bytes_and_the_mode_of_one` |
| 34 | `case_34_a_secrets_name_that_is_a_file_and_a_named_pipe_in_turn_never_holds_the_call` |
| 35 | `case_35_a_workflow_link_that_is_replaced_gives_one_of_the_two_files` |
| 36 | `case_36_a_link_above_a_workflow_file_that_is_replaced_never_leads_to_the_decoy` |
| 37 | `case_37_a_workflow_folder_that_is_moved_away_at_once_is_never_missing` |
| 38 | `case_38_a_workflow_name_that_is_a_file_and_a_named_pipe_in_turn_never_holds_the_call` |

### The name the developer must provide

One: the variant `pero_config::SecretsError::ForeignOwner { space: SpaceName, file: String, owner: u32, daemon: u32 }`, as section 4 of the specification gives it. Until it exists the target does not compile, so `scripts/check.sh` is red on this branch, and that is the state the developer starts from.

`cargo clippy -p pero-acceptance --test config_open --locked -- -D warnings` in the worktree ends with exactly four errors and no warning, all four `error[E0599]: no variant named ForeignOwner found for enum pero_config::SecretsError`, at `owner.rs` lines 33, 79, 98 and 115. Everything else the target uses is on main already: the frozen surface of `pero-config` of 130 to 135, `pero_platform::{Platform, LastLink, open_regular, current_uid}` and the helper `pero_acceptance::wait::wait_for`.

### What was verified, and how

The tests could not run against the code of the task, so they ran against a throwaway model of the specification: a scratch workspace under `target/acc-136/model/`, never committed, with a package named `pero-config` that has the surface the tests use and the walk X1 to X14 as the specification words it, and with the real test files as its test target, by path. An environment variable makes the model faulty in one way at a time. A second scratch target has the same test files but `owner.rs`, against the merged `pero-config` of main.

- *Lints.* `cargo fmt --all -- --check` is clean. `cargo clippy --all-targets -- -D warnings` on the model workspace, with the `clippy.toml` of this worktree, passes on the same sources; on the real target it cannot pass before the variant exists (above).
- *The correct model on macOS* (Darwin 27.3 on arm64, 12 processors, APFS, an ordinary user): 13 runs, each `31 passed; 0 failed` in 22 to 29 seconds. Each run wrote the 13 lines of numbers, each with `2 of 2 rounds passed`, and no other line: no `did not run`, no `did not check`.
- *The correct model on Linux* (the container `pero-linux-136-acc1` of `ubuntu:26.04`, kernel 7.0.12-linuxkit on arm64, 12 processors, Rust 1.101.0, the user `pero` with the id 1001): three runs with the temporary folder on ext4 (62, 60 and 62 seconds), one on tmpfs (55 seconds) and one on overlayfs (60 seconds), each `31 passed; 0 failed`, each with the line of the system and 13 lines with `20 of 20 rounds passed`. On ext4 a run of case 20 was 400 000 calls and about 1 080 000 moves, and one of case 31 was 1 000 000 calls.
- *The merged crate of main, without `owner.rs`, on macOS:* 16 of 27 pass (5, 6, 8, 9, 10, 11, 13, 14, 15, 16, 23, 31, 32, 35, 36, 37), which shows that the configuration, the scan and the paths with `//`, `/./` and a `/` at the end work with the real interface. The 11 that fail are what 136 changes: 7 and 12 (the system’s own error at 40 links on macOS), 17 (the link is followed), 18 (`NotAFile` and not `PermissionDenied`), 20 and 21 (a third file, `made-up-three` and `three`), 22, 30 and 33 (`made-up-wide`), 34 and 38 (the watchdog of the reader: an open that waits).
- *The faulty models.* Each row is one run of the whole target, but the last two, which ran their two cases alone.

  | Fault of the model | Cases that failed on macOS | Cases that failed on Linux, ext4 |
  | --- | --- | --- |
  | The read lets the system follow the links (`open_regular(path, Follow)` on the path as given) | not run | 7, 8, 12, 15, 18, 20, 21, 22, 23, 30, 31, 32, 35, 36, 37 |
  | A walk that asks the system again for a link that it has read (no X12) | 20, 21 | 20, 21 |
  | No second attempt after “out of date” | 22, 23 | 22, 23 |
  | No second attempt after `NotFound` | **none**, in one run of the target and six more of the cases 32 and 37, about 560 000 calls | 32, 37 |
  | The look takes a link for something that is no file | 22, 23 | 22, 23 |
  | The open step takes a link for something that is no file | 22, 23 | 22, 23 |
  | The values of the look in the place of those of the handle | 33 | 33 |
  | The look follows a link and its error is returned | 7, 12, 18 | 7, 12, 18, 20, 21, 30, 31, 36, 37 |
  | The look follows a link and the read goes on | not run | 18, 31, 36 |
  | No rule X4 (a `/` at the end, a part after a file) | 6, 13, 18 | 6, 13, 18 |
  | No owner check | 2, 3 | 2, 3 |
  | `Follow` at the open of the walked path | none, as case 52 says | none |
  | No look before the open (cases 8 and 15 alone) | 8, 15, by the text of the wait for the witness | 8, 15 |
  | An open that waits (cases 34 and 38 alone) | 34, 38, by the watchdog of the reader | 34, 38 |

### What was not verified

- Nothing ran against the code of 136, which does not exist yet, and the real target was never linted as a whole.
- Nothing ran as the user 0: the branches of the cases 2, 3, 4, 6, 17 and 18 for that user were only read.
- Case 17 meets the refusal of X14 only on macOS; on Linux no link can be made unreadable, and the case checks there that both links are followed.
- The refusal of X13 for a link of another user cannot be staged without a second user; case 16 is the side that an ordinary user can stage.
- No xfs, no btrfs, and not the runner of the pull request check.
- The model is mine, written from the same specification as the tests. It shows that the tests agree with one reading of the specification and that they catch the faults above; it cannot show that the reading is the designer’s.

### For the designer: what the specification and the test cases leave open

None of these stopped the work, and none is settled here.

1. *T6, the row “No second attempt after `NotFound`”, on macOS.* The row gives about 3 in 40 000 calls. Against my model with that fault the cases 32 and 37 caught nothing on this Mac in about 560 000 calls; on Linux, ext4, one run caught it in both cases. So on macOS these two cases may not guard X8 (b) at all, and the rate of the row should be measured again or the row corrected: the row names M15, and the row M15 of section 2 lists ext4, tmpfs and overlayfs, and no macOS. It may also be my model: its three steps of a move and its pause are those of the rows 32 and 37.
2. *The conventions `hard(p, entry)` and `pipe(p)` do not say that the folders above `p` are made*, as `file` and `link` say it. The cases 8, 23 and 38 need it. The helpers make them.
3. *The cases 4, 6 and 18 and a user whom a mode does not stop.* The rows give the answers for the user 0, and `as_user_0` writes its line only for the id 0. A user of another id whom a mode does not stop, for example one with a capability in a container, gets the answers of the user 0 and no line. The tests follow the rows as written: they ask the file system whether the mode stops the user, and write the line by the id.
4. *What the tests add to the conventions,* because a test needed a decision: a writer of a pipe whose own open fails fails the case; the line of numbers of a case is written also when no round passed, with zeros; a move of three steps (cases 32 and 37) counts as one move, after its third step; the folder of a test must hold no single quote and no control character, because `named` writes it into a TOML text in single quotes, and the test fails with that reason if it does; the answers in a line of numbers hold no comma, so that the line can be split at its commas.
5. *The text `a symbolic link took the place of a part of the path while it was read` is expected by no case of kind A.* The swap cases name it in the message of a failure when they meet it, and that is all; only the unit cases 43 and 46 hold it.

### Leftovers

No container of this step runs, and none is left: the one container, `pero-linux-136-acc1`, ran with `--rm` and a time limit and ended by itself. No image was built or pulled, nothing was deleted on the Mac but build output with `cargo clean`, and no process was ended with a signal.

- `target/acc-136/` in the task worktree, ignored by git, 652 KB after `cargo clean` of the model workspace removed 440 MB: the model (`model/`, with symbolic links to seven of the test files in `model/tests-real/`), the scripts of the runs, and their output (`out/` of the Mac, `linux-out/` of the container).
- The Docker volume `pero-linux-target-136` holds one more folder, `acc-136`: the build output of the model on Linux. It is the person’s to remove with the volume.
- The volume `pero-linux-ext4` holds nothing of this step: the run emptied its folder `/e/acc-136` and removed it with `rmdir`, and its log ends with that line. The volume `pero-linux-cargo` gave the toolchain and the crates it already held: the build log names no download.
- The temporary folder of the Mac holds no folder of these runs: none there is newer than the merge commit of this step.

## Development 1

Development, iteration 1. The branch was first updated with main `a3b1d79` (merge commit `2737d3c`, no conflict).

### What was built, and where

- `crates/pero-config/src/links.rs`, new and private, `std` and `pero-platform` only: `open_file(path) -> Result<OpenedFile, Refused>` as section 4 names it. Inside: `parts` (X1), `walk` (X2 to X5 and X12 to X14), `look` (X6), `open_step` (X7), `attempt`, and `twice`, the decision on a second attempt (X8). The four built errors have the kinds and the texts of section 4.
- `crates/pero-config/src/secrets.rs`: the private `read` opens through `open_file`, then the owner of the handle against `pero_platform::current_uid()`, the mode of the handle, and the bounded read from the handle (S1). `not_opened` maps a refusal.
- `crates/pero-config/src/sources.rs`: `WorkflowFile::read` opens through `open_file`, then the size of the handle and the bounded read (Y1); the private `refused` maps a refusal.
- `crates/pero-config/src/error.rs`: `SecretsError::ForeignOwner`, after `NotAFile` and in front of `OpenToOthers`, with the fields and the text of section 4; the comments of `Read`, `NotAFile` and `OpenToOthers` (W5).
- `crates/pero-config/src/lib.rs`: `mod links;` and the paragraph of the crate comment. `Cargo.toml` of the crate and `Cargo.lock`: one line each (W2).
- The comment of `EnvFileSecrets` lost the times that it quoted from 132: they were not measured again (W5 allows either).
- `tasks/136-config-open/amendments.diff` was applied with `git apply --unidiff-zero` after the merge of main; it applied as it stands, and `git apply --unidiff-zero --check -R` succeeds afterwards. Nothing was changed by hand.

### The shape of the private module

Section 4 allows another shape than the one it sketches. What differs:

- The questions to the system are one private trait, `Ask`, with three methods: the text of a link (`std::fs::read_link`), what an entry is without following it (`std::fs::symlink_metadata`, as the kind, the mode and the owner), and the user of the process (`pero_platform::current_uid`). The crate has one implementation, `System`; the unit tests have one that wraps it, records every question, and can put an answer of its own in the place of any. This is the shape that finding 3 of design review 2 asked for: the question for the mode and the owner can be staged as the question for the text can.
- The decision of X13 is `followed(folder_mode, folder_owner, link_owner, user)`, a function of four values that asks nothing, and `at_last_part(rest)` is a function of the parts that are still to go. The walk asks the link only in a folder with both bits (`shared`), as X13 says, and reads the user only there.
- `twice` is generic over what an attempt gives, so case 43 drives it with built attempts.
- The kind of an entry comes from `std::fs::FileType`, not from bits of the mode, so the crate names no number of a system (W3). The two bits `0o1000` and `0o002` are the ones the specification names.

### The findings of design review 2

- *Finding 3 (the wiring of X13):* taken. The unit test `a_link_of_another_user_at_the_last_part_of_a_shared_folder_is_refused` stages a folder of the mode `0o1777` of the user 0 with links of the user 1002, for a reader 1001, and holds by a run: the refusal with the text of section 4 and the two questions it takes (the folder, then the link); the same with a folder mark behind the link, with one attempt only; no question at all for the link above a file; the refusal for a kept text, on a path that crosses the link first as a folder above and then as its last part, with one question for its text; that a link of the reader and a link of the owner of the folder are followed; and “out of date” for an entry that is no link any more when it is asked.
- *Finding 5 (a key that is the last name alone):* taken. `two_links_of_one_name_in_two_folders_have_a_text_each`: `link(<c>/a/x, "../b/x")`, `link(<c>/b/x, "f")`, and the walk of `<c>/a/x` gives `<c>/b/f` with the number 2.
- *Finding 4 (X3 against X8):* X3 as written, the count goes up after X13. Recorded in `docs/open-questions.md` as an assumption, with two more that the code had to take: a text that does not start with `/` is read from the root, and a text as the answer to the question of X4 counts as a folder.
- The findings 1 and 2 are about the texts of later tasks; nothing was done for them here.

### The points of the acceptance test author

- *Point 1 (X8 (b) on macOS):* the unit test `a_target_that_is_removed_after_its_link_was_read_is_walked_again` holds it for certain on every system, without a swap: right after the first question for the link, the link is replaced and its old target is moved away; the read answers for the new target and has asked for the link two times. The same test holds that a `NotFound` through a link whose target stays away is asked twice and returned, and that a `NotFound` without a link is asked once. Case 43 holds the decision with built attempts.
- *Point 5 (the text of X8):* beside the cases 43 and 46, `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again` holds it through `open_with`, and holds X8 (a) end to end.
- The points 2, 3 and 4 are for the designer; nothing in the code depends on them.

### Unit tests

In `src/links.rs` (17 tests): the cases 40, 41, 42, 43, 44, 47 (four tests, one for each part), 48 and 49; the three tests named above; X14 with staged answers (`a_link_that_may_not_be_read_is_named_and_a_closed_folder_is_not`), which holds the refusal on Linux too; and the empty text of a link (`an_empty_text_of_a_link_is_not_found`), which case 52 says no test can stage: with a staged answer it can. Case 46 is one test in `src/secrets.rs` and one in `src/sources.rs`. `src/secrets.rs` has one more, `a_file_of_another_owner_is_refused_before_its_mode`, with `/bin/sh`.

Case 41 compares 19 paths, and 24 for a user whom a mode stops, each in eight forms (as it is, with `//`, with `/./`, with a `/` at its end, with `x/../` in front for a folder, a file and nothing, and with `/..` at its start), against `open_regular` with `Follow`. The only difference met is the eighth of G2, and the test asserts it where it expects it.

*Case 45, the unit tests that main had:* none changed what it expects. In `src/secrets.rs` the constant `PERMISSION_BITS` and two imports moved into the test module, because the code above it no longer uses them (the mode comes from `OpenedFile`).

### Departures from the specification

None in behaviour. Two things a reviewer may ask about:

- `docs/open-questions.md` is changed by this step, and section 10 does not list it (8.4 says “the developer changes nothing in that file”, of the entries of 026 and 135). The main session asked for the assumptions of development to be recorded there; the three entries are appended to the section `## 136-config-open` under “Added by development 1 of 136”, and no word that stood there was changed. Case 65 will show the file.
- Test cases, “Unit tests”, says that case 52 holds the empty text by reading alone; there is now a test too.

### What ran

Counts are the sum of the numbers in the lines `test result: ok. N passed` and the count of those lines. Output is under `target/dev1-136/`.

- *macOS* (Darwin 27.3 on arm64, an ordinary user):
  - `cargo fmt --all -- --check`: clean.
  - `cargo test -p pero-config --locked`: 99 passed in 2 lines (99 unit tests and the empty doc test run); before this task the crate had 79.
  - The target `config_open`, the built test program under an alarm, 5 runs: each `31 passed`, each with the 13 lines `2 of 2 rounds passed` and no other line (no `did not run`, no `did not check`). A sixth run was inside `scripts/check.sh`, the same.
  - The other frozen targets of the crate and `platform_open`, each alone: `config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_access` 42, `config_sources` 60, `platform_open` 30, all passed.
  - `scripts/check.sh`: `all checks passed`; 3378 tests in 68 lines. It ran while the Linux container was building and running, so the machine was loaded.
  - `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
  - The searches of case 64: both print nothing. `cargo tree -p pero-config --edges normal --depth 1`: the six lines of case 60.
- *Linux* (one container `pero-linux-136-dev1` of `ubuntu:26.04`, `--rm`, kernel 7.0.12-linuxkit on arm64, 12 processors, rustc 1.101.0, the user `pero` with the id 1001; the worktree mounted read-only, the build in the folder `dev1-136` of the volume `pero-linux-target-136`; the script is `target/dev1-136/linux-out/run.sh` and its log `run.log` beside it):
  - `cargo test -p pero-config --locked` with `TMPDIR` on ext4 (`/e/dev1-136`): 99 passed. The same with `TMPDIR` on tmpfs: 99 passed.
  - The target `config_open` with `TMPDIR` on ext4, 5 runs: each `31 passed` in 70 to 75 seconds, each with the line of the system (`type ext4`, `processors 12`) and 13 lines `20 of 20 rounds passed`; no `did not run`, no `did not check`. One run of case 20 was 400 000 calls and about 1 280 000 moves, one of case 31 1 000 000 calls.

### What did not run

- Nothing as the user 0, on either system.
- No real link of another user: the refusal of X13 is held with staged answers only (T9).
- Case 62 asks for 20 runs on the Mac and case 63 for 10 on Linux; they are the integration tester’s. This step made 6 and 5.
- `scripts/check.sh` as a whole did not run on Linux, nor the other frozen targets there; the pull request check is the first such run.
- No faulty build was run against the frozen tests: what they catch was shown by the test author against a model.
- xfs, btrfs, a mount with `nosymfollow`.

### Acceptance test defects

None found. No file under `tests/acceptance/` was changed.

### Leftovers

- `target/dev1-136/` in the task worktree, ignored by git: logs, the script of the Linux run and its output, and `links-full.rs`, a copy made to split two commits.
- The Docker volume `pero-linux-target-136` holds one more folder, `dev1-136`: the build output of this step on Linux. It is the person’s to remove with the volume.
- The volume `pero-linux-ext4`: the run emptied its folder `/e/dev1-136` at its start and removed it with `rmdir` at its end; its log ends with that line.
- No container of this step is left, no image was built or pulled, nothing was removed on the Mac, and no process was ended with a signal.

## Code review 1

The findings, the runs and what was not run are in `code-review-1.md`. This section only lists what the step left behind, by the rule of “Cleanup” in `CLAUDE.md`.

### Leftovers

- `target/cr1-136/` in the task worktree, ignored by git, 208 MB. It can only be removed with `rm`, so it stays: the scripts and the logs of every run (`check-mac.log`, `linux/`, `mac/`), the probe (`linux/probe/main.rs`, and `mac/probe-case/main.rs` with one more spelling), the fault driver with one folder for each seeded fault (`faults/`), two extractions of main's `crates/pero-config` for the control runs (`linux/pm/crates/`, `mac/pm/crates/`), the committed text of four source files (`head/`), and 205 MB of build output of the probe on the Mac (`mac/tgt-b`, `mac/tgt-m`). No `cargo clean` was run in the worktree.
- The Docker volume `pero-linux-target-136` holds one more folder, `cr1-136`: the build output of this step on Linux. It is the person's to remove with the volume.
- The volume `pero-linux-ext4` holds nothing of this step: each of the three containers emptied its folder `/e/cr1-136` at its start and removed it with `rmdir` at its end, and each log (`target/cr1-136/linux/run1.log`, `run2.log`, `run3.log`) has that line.
- No container of this step is left (`pero-linux-136c-1`, `-2` and `-3` ran with `--rm` and a time limit and ended by themselves), no image was built or pulled, and no process was ended with a signal. No tracked file was changed: every seeded fault was put back with `git checkout -- <file>`.

## Integration 1

The runs and the verdict are in `integration-1.md`. This section only lists what the step left behind, by the rule of "Cleanup" in `CLAUDE.md`.

### Leftovers

- `target/it1-136/` in the task worktree, ignored by git: the logs and outputs of every run on macOS and in the container (`mac62/`, `linux/`). It can only be removed with `rm`, so it stays.
- The Docker volume `pero-linux-target-136` holds one more folder, `it1-136`: the build output of this step on Linux. It is the person's to remove with the volume.
- The volume `pero-linux-ext4` holds nothing of this step: the container removed `/e/it1-136` with `rmdir` at its end.
- No container of this step is left (`pero-linux-136i-1` ran with `--rm` and ended by itself), no image was built or pulled, and no process was ended with a signal.

## Publish

Publish, attempt 1, on 2026-12-31, in the task worktree at `71e7152` with a clean tree. No product code and no test was changed.

- `git fetch origin`, then `git merge origin/main`: “Already up to date” (`origin/main` is `a3b1d79`, which the branch holds through the merge `2737d3c`).
- `scripts/check.sh` on macOS: exit 0, `all checks passed`. 3 378 tests in 68 lines `test result: ok. N passed`, no line `test result: FAILED`. The only `did not run` lines are the two of merged code that main has too (case 26 of `config_sources` and the unit test of the scan of `pero-config`, for a name that is not UTF-8).
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning.
- `cargo build --workspace --locked`: exit 0.
- The freeze: `git diff --exit-code 2747507 HEAD -- tests/acceptance/tests/config_open/` prints nothing, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the nine added files of `config_open` and nothing else.

### Leftovers

- `target/publish-136/` in the task worktree, ignored by git: the output of the three commands and the text of the pull request. It can only be removed with `rm`, so it stays.
