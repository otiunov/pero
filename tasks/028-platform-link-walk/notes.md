# 028-platform-link-walk: notes

## Design 1

Written: `spec.md`, `test-cases.md`, this file, the record of the probe in `probe/`, and the section `## 028-platform-link-walk` of `docs/open-questions.md`. No product code and no test was written; nothing under `crates/` or `tests/` of the worktree changed.

### The verdict of the design in short

- The board line is split. This task is the walk of one path (`open_walked`, `walk_path`, `WalkError`, the hold of a link in `src/sys/`). The attempt of many walks is proposed as `033-platform-link-attempt` (`spec.md`, section 12).
- No new dependency. Three foreign calls on Linux (`readlinkat`, `fstatvfs`, and the read of what the second filled) and one on macOS (`freadlink`).
- A mount with `nosymfollow` was not met by any call (below).

### The record in `probe/`

- `probe/Cargo.toml`, `probe/src/main.rs`: the probe, a program of its own with one dependency, `libc`. It is no part of the workspace and the check does not build it. Its commands: `sys <folder>` (what a handle on a link gives, file numbers that come back, the flags of mounts, a link that may not be read; with `PROBE_FOREIGN` set to a link of another user it also asks that link), `fixed <folder>` (25 paths, the walk of 136 beside the walk of the design), `swap <folder> <layout> <reader> <calls> <paced>` and `cost <folder> <layout> <reader> <calls>`. Layouts: `above`, `last`, `twice`, `twice-case`, `twice-alt` (needs `PROBE_ALT`, a second path of the folder), `pair`, `scan-plain`, `scan-two`, `scan-case`, `scan-alt`, `scan-100`, `scan-100links`. Readers: `sys-open` (the system follows), `old-open` (the walk of 136), `id-open` (a link known by its number, no folder rule), `loose-open` (the folder rule without its last question), `new-open` (the design), `old-scan` (the scan of 137), `number-scan` (the end check by number, nothing held), `new-scan` (the end check by number, 40 links held).
- `probe/prototype/held.rs` and `probe/prototype/links.rs.diff`: the prototype. `held.rs` was a scratch module of `pero-platform` with the hold of a link; the diff is the walk of the design put into `crates/pero-config/src/links.rs` of a scratch copy of main `3499369`, so that the frozen targets `config_open`, `config_links` and `config_sources` ran against it. One line more was added to `crates/pero-platform/src/lib.rs` of the copy (`pub mod held;`). The crate `pero` of the copy was not changed, and no `pero` binary was started by hand.
- `probe/run/outer.sh` and `probe/run/inner.sh`: the run in the container. `outer.sh` is the setup as the root of the container; `inner.sh` is everything else, as the ordinary user `pero`.
- `probe/out/`: the outputs.

### Which output belongs to which form of the probe

The probe grew while the design was made, and the source in the record is its last form. The outputs of the Mac were written by these forms:

| File | Form |
| --- | --- |
| `mac-sys.txt`, `mac-fixed.txt` | The first form |
| `mac-fixed-last.txt` | The 25 paths again, with the last form: the walk of 136 and the design agree on 25 of 25. `out/linux2/fixed-*.txt` are the same run on Linux |
| `m-tc-sys.txt`, `m-tc-old.txt`, `m-tc-id.txt` | `twice-case`, 400 000 reads each: the system (11 805 third files), the walk of 136 (35 332), by number alone (352 581). These three readers did not change |
| `m-tc-new.txt` | `twice-case`. The reader named `new-open` was then the sketch of design review 2 of 136: every kept link is asked again by its path for every new link. 146 third files |
| `m2-tc-loose.txt` | The same rule under the name `loose-open`, restricted to the kept links of the same folder. 308 third files |
| `m2-tc-new.txt`, `m2-pair-new.txt`, `m2-pair-old.txt` | The first form of the folder rule, which ended an attempt whenever a kept link had left its name. `twice-case`: no third file, no refusal. `pair`: 107 994 refusals in 400 000 reads; the walk of 136 beside it |
| `m3-tc-new.txt`, `m3-pair-new.txt`, `m3-alt-new.txt`, `m3-alt-old.txt` | The folder rule as the specification has it (L4), with its last question. `twice-case` 1 000 000 reads: no third file, 18 refusals. `pair`: none of either. `twice-alt` through `/System/Volumes/Data`: the design none of either, the walk of 136 47 971 third files |
| `m4-two-old.txt`, `m4-two-number.txt`, `m4-two-new.txt`, `m4-case-old.txt` | The scans, for 033 |
| `m5-above-new.txt`, `m5-last-new.txt`, `m5-twice-new.txt` | The last form, 400 000 reads each: no third file, no refusal |
| `mac-cost-1.txt` to `mac-cost-9.txt` | The last form: `above`, `twice`, `pair`, each with the system, the walk of 136 and the design |
| `nsf-mount-try.txt` | The second refusal of the container tool (below) |

Four logs of the Mac are not in the record, because they hold paths of the machine: the build of the scratch copy and the runs of the frozen targets against the prototype and against main. Their result lines:

- Prototype: `config_open` `test result: ok. 31 passed; 0 failed`; `config_sources` `60 passed; 0 failed`; `config_links` `20 passed; 0 failed`. Every swap case 2 of 2 rounds.
- `config_links`, the refusals of the prototype and, behind it, of main on the same machine: case 20: 4 161 and 1 785 of 6 000; case 21: 4 396 and 1 685; case 22: 3 509 and 1 089; case 23: 944 and 175; case 24: 326 and 745; case 27: 108 and 1 of 100 000; case 28: 6 and 0. The paced cases 25, 26 and 29: none.

### The container

Two runs, `linux1` and `linux2`, each one `docker run --rm` of the image `ubuntu:26.04` under a name that starts with `pero-linux-design1-028`, without privileges, with these mounts: the volume `pero-linux-cargo` at `/cargo`; the volume `pero-linux-ext4` at `/e` and a second time at `/e2`; the volume `pero-linux-target-137` at `/tgt`; `--tmpfs /t:exec,mode=1777`; and the scratch folder `target/design1-028` of the worktree at `/w`, which held the probe, the two scripts, the scratch copy with the prototype (`copy`) and an unchanged export of main (`base`). The command was `bash /w/linux/outer.sh <run>`. Everything was built into the one folder `/tgt/028` with `CARGO_INCREMENTAL=0`.

- `linux1` stopped at the build of the probe: `libc` 0.2.192 does not show the field `f_flags` of `statfs` on aarch64. The probe then asked `fstatvfs`, which the specification uses (section 6).
- `linux2` ran to its end with the exit code 0: the kernel 7.0.12-linuxkit, 12 processors, the user `pero` with the id 1001. Its outputs are `out/linux2/`: `sys-*`, `fixed-*`, `swap-*`, `cost-*` for ext4 (`e`), tmpfs (`t`) and the file system of the container, overlayfs (`tmp`); `copy-*.out` are the frozen targets against the prototype and `base-*.out` against main.

The second mount of the ext4 volume is what gave the layout `twice-alt` its second path. The integration tester needs the same for case 24 (case 72 of `test-cases.md`).

### A mount with `nosymfollow`: what was tried

Nothing gave one, so the rule of L2 was never run against a real mount.

1. `docker run --tmpfs /n:nosymfollow …`: refused by the tool, `invalid tmpfs option "nosymfollow"`.
2. `docker run --mount type=tmpfs,destination=/n,tmpfs-mode=1777,tmpfs-options=nosymfollow …`: refused by the tool, `unknown option 'tmpfs-options'` (`out/nsf-mount-try.txt`). No container was made.
3. `mount -t tmpfs -o nosymfollow none /mnt/nsf` as the root of the container: `permission denied` (`out/linux2/outer.log`). The container has no privileges, as the rules of the loop ask.
4. `unshare -Urm` as the ordinary user: `Operation not permitted` (`out/linux2/inner.log`).

Not tried: a volume of the container tool of the type tmpfs with the option `nosymfollow`. It would be a new volume, and this loop may not remove one. `spec.md`, section 12, asks the main session for one step in the check workflow instead; section 15 names both for the person.

### Checked on the Mac for case 24

`stat -f "%d %i"` gave the same device and file number for `/private/var/folders` and `/System/Volumes/Data/private/var/folders`, and for `/private/tmp` and `/System/Volumes/Data/private/tmp`. So a temporary folder has a second path there, and case 24 can run on the Mac.

### Other checks

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `df -h /System/Volumes/Data` before every build of a workspace and before every container run: 118 GB free at the last of them.
- At the end: `cargo clean` for the scratch copy, for the scratch probe and for the baseline build (2.4 GiB removed). `docker ps -a` with the name of this design as its filter shows no container.

### Leftovers

Nothing in the source tree. What follows is scratch that this session made and that only `rm` or a command of the container tool can remove; none of it is tracked by git.

- In the worktree, `target/design1-028/` (48 MB after the clean): `probe/` (the probe), `copy/` and `base/` (two exports of the tree, the first with the prototype), `base-target/` (empty after the clean), `linux/` (the two scripts), `out/` (every output), `work/` (the folders of the layouts on the Mac; `work/raw1` holds a symbolic link whose text is not UTF-8 and one whose text is empty).
- On the volume `pero-linux-ext4`: the folder `design1-028` with the layouts of the runs `linux1` and `linux2`.
- On the volume `pero-linux-target-137`: the folder `028` with the Linux builds of the probe and of the test targets.
- No container, no new volume, no new image. The image `ubuntu:26.04` was there before.

## Design 2

Written again: `spec.md`, `test-cases.md`, the section `## 028-platform-link-walk` of `docs/open-questions.md`, this section, and the record of iteration 2 in `probe/` (`src/main.rs` in its last form, `run2/`, `prototype2/`, `out2/`). No product code and no test was written; nothing under `crates/` or `tests/` of the worktree changed, and no workflow file was touched. No workflow of GitHub was started.

### How each finding of `design-review-1.md` was resolved

| Finding | Resolved by | What was left |
| --- | --- | --- |
| F1 (P1), macOS 26 | The walk never asks for a text by a path: whether an entry is a link is asked of the entry itself with `std::fs::symlink_metadata` (W3, W4, W5), and the text comes from the handle of the hold (L1). An answer of the kind `InvalidInput` is *no answer*, whichever call gives it: a question about an entry (W6), the open or a question of a hold (L1, end 1), the open of the file (A2). It is never read as a property of the entry; the call is made again in place, at most 16 times (`MAX_ASKS`), and then the attempt is out of date. No new variant of `WalkError`: a caller sees `Changed`. D18 and D19 are the decisions; S1 to S6 name what the walk needs of the system; unit cases 85 to 88 ask exactly that, alone, under a swap, on the machine that runs the tests, and print what every question and every open answered; unit case 89 holds W6, L1 and A2 by built answers. One run of `check-macos` on the pushed branch that really ran is a condition of the merge (V1 to V5; integration case 81; section 12, point 4). Section 2 has a table of the system on which each statement was seen | Nothing was run on macOS 26: no machine of the loop has it. Every statement of macOS in the specification was seen on macOS 27 alone, and the specification says so in its second paragraph and in that table |
| F2 (P2), `nosymfollow` | T7 holds either way. *With the step:* section 12, point 1, gives the step of the pull request check word for word (a tmpfs with the option at `/mnt/pero-nosymfollow`, the variable `PERO_TEST_NOSYMFOLLOW` in the environment of the job); with the variable set, acceptance case 14 and part (b) of unit case 54 must run, and a `did not run` from them is a failure. *Without it:* L2 is held by built answers (unit case 45) and by the route of the question for the flags on mounts that exist (unit case 54, part (a)); the refusal against a real mount stays unverified, and that is written in A11, in section 14, in section 15, point 2, in `docs/open-questions.md` and, by integration case 80, in the integration report | The workflow was not changed: the step needs the word of the person, and the file is the main session's |
| F3 (P2), the floor of macOS | Section 6 describes the failure that the built binary has: built for 11.0 it binds `_freadlink` when the name is first called, so on macOS 11 and 12 it starts and dies with signal 11 at the first hold (M28, the review's). The floor macOS 13 is assumption A4. Section 12, point 2, names the task that sets it for the workspace (`006-macos-deployment-target`, 13.0; 300 waits for it). Appendix A is the other way, ready to be taken: the text by the path, taken when the name still holds the link of the handle, with the statements and the cases that change (AA1 to AA4) and its numbers (M25) | Not run on a macOS before 13 |
| F4 (P3, for the person) | The numbers are kept: M23 with the review's counts and with those of the walk as it is now; section 14; section 15, point 6 | The limit stays, as A8 said |
| F5 (P3) | L4, step 2, looks at the link count, in the answer about the name and in the answer of the handle, and asks the entry once more (D5). M24 has the numbers for each form | Not closed: 40 third files in 2 000 000 reads on ext4, 67 on tmpfs and on overlayfs, none in 600 000 on APFS. Section 14 says so |
| F6 (P3) | H3a names the second cause of `Changed`; N5 lists both; M22 has the counts | |
| F7 (P3) | L1, end 2: after every open of a hold that fails, the entry is asked; “not a link” is out of date. H7 follows; unit case 47, parts (d) and (e) | |
| F8 (P3) | N4, G1, point 11, section 6 and the notes for 232 and 302 say that the question for the flags goes to the file system | |
| F9 (P3) | Section 14, “one link that has two identities” | |
| F10 (P3) | Unit case 44, parts (h) to (j); unit case 47; unit case 51, part (e); unit case 54; the `Send` check in acceptance case 15; reading 60 | |
| F11 (P3, for the person) | Section 11, ruling 7, section 12 and section 15, point 1, say “three tasks”, and name what stays beyond the fortieth link | |
| F12 (P3) | One line each in the notes for 125 and 225 of section 13, pointing to the premise and to section 14 | |
| F13 (P3) | `test-cases.md`, “The swap”: the paced swapper ends its wait when the stop flag is set | |
| F14 (P3) | Section 12, point 3: case 72 passed is a condition of publishing | It is the main session's to hold |
| F15 (P3) | Section 8: the new sentence of the comment sends a caller to `open_walked` and promises nothing by itself; what the walk rests on in the system stands in the comment of `open_walked` (reading 66), and neither comment names a version | |
| F16 (P3) | No change was asked. The record of iteration 2 lies beside that of iteration 1 | Two build logs of a few lines came with the outputs of the containers |

### The run of `check-macos` on main in which every target ran

The main session sent its result while this iteration was written: on the runner with macOS 26, `open_regular` itself answered `Io` of the kind `InvalidInput` for a regular file whose name is replaced (`platform_open`, cases 24 and 25; M18 quotes the two lines). So the rule of F1 was widened from the text question to every call of the walk that names an entry: W6 and A2 are that, case 88 is the premise case for a regular file and prints the opens, and A15 with section 12, point 7, says how this task meets the task that changes `open_regular` (the board may name it `034-platform-open-macos-26`). Nothing of that log is in a committed file but test output lines.

### What was measured, and how

The Mac of the loop (macOS 27.3, APFS that ignores case, 12 processors) and two container runs. Other sessions of the loop ran on the Mac at the same time, so its times are not used (M26); its counts do not depend on that.

- **The probe in three forms.** *new2*: the reader `new2-open` asks the entry itself, holds a link, makes a hold again that gave no text, and has the link count of the name in the folder rule. *path2*: the reader `path2-open` is Appendix A. *new3*, the last form and the source in the record: the link count of the handle is in the folder rule as well, and there is the command `premise-file`. With `PROBE_NO_HELD_NLINK` set, the last form leaves the count of the handle out again. New commands: `premise-entry`, `premise-readlink`, `premise-hold`, `premise-hold-path`, `premise-number`, `premise-file`, each `<folder> <calls>`. New layouts, taken from design review 1: `two-links`, `hard-case`, `exchange-case`, `exchange-alt`, `dir-link`, `case-pair`, `alt-pair`. `new2-scan` is the scan for 033 on the new walk.
- **`out2/` of the Mac.** `mac-fixed.txt`, `mac-premise-entry.txt`, `mac-premise-readlink.txt`, `mac-premise-hold.txt`, `mac-premise-hold-path.txt`, `mac-premise-number.txt` and every `m6-*-new2.txt` and `m6-*-path2.txt`: the forms *new2* and *path2*. `mac-premise-file.txt`, `m7-hard-new3.txt`, `m8-tc-new3.txt`, `m8-casepair-new3.txt`, `mac-cost.txt` and `mac-cost-2.txt`: the last form. `mac-copy-config_*.out`: the frozen targets `config_open`, `config_links` and `config_sources` against the prototype, 31, 20 and 60 passed, every swap case 2 of 2 rounds.
- **The container run `linux1`** (`out2/linux1/`, scripts `run2/outer.sh` and `run2/inner.sh`): the form *new2*. The 25 fixed paths, five premise commands, the swaps and the costs on ext4 (`e`), tmpfs (`t`) and overlayfs (`tmp`), then the frozen targets against the prototype on ext4 and on tmpfs (`copy-*.out`; every swap case 20 of 20 rounds). It ended with the exit code 0.
- **The container run `linux2`** (`out2/linux2/`, scripts `run2/outer2.sh` and `run2/inner2.sh`): the last form. The 25 fixed paths and `premise-file` on the three file systems; `hard-case` on the three; then, on ext4, `hard-case` with `PROBE_NO_HELD_NLINK=1` (the second block of `swap-e.txt`, 102 922 third files) and the four layouts inside the premise once more. It ended with the exit code 0.
- Both runs: one `docker run --rm` of `ubuntu:26.04` under a name that starts with `pero-linux-design2-028`, without privileges, with the mounts of iteration 1 (above) and the scratch folder `target/design2-028` at `/w`; no `mount` and no `unshare` inside; the kernel 7.0.12-linuxkit, 12 processors, the user `pero` with the id 1001; everything built into `/tgt/028` with `CARGO_INCREMENTAL=0`.
- **The prototype** (`prototype2/`): `links.rs.diff` is the walk of iteration 2 in the place of `crates/pero-config/src/links.rs` of a scratch copy of the branch, `held.rs` its scratch module in `pero-platform`, and one line in `crates/pero-platform/src/lib.rs` of the copy (`pub mod held;`) is the only other change. The crate `pero` of the copy was not changed, no `pero` binary was started by hand, and no test of the whole workspace was run. Section 16 of the specification lists where the probe and the prototype differ from section 5.

Said plainly:

- Two slips against the rules of the loop, both with the command `cost` on the Mac: four of them were once joined with `;` in one call, and four were once sent as four calls of one message, which may have run at the same time. The group that the specification quotes for the second layout was run again, one call at a time (`mac-cost-2.txt`). No time of the Mac of this iteration is used for a statement.
- `m8-alt-new3.txt` is not in the record: the layout `twice-alt` needs `PROBE_ALT`, it was started without it and wrote `did not run`. The two paths of one folder on APFS were therefore not run again with the last form (M22 says so).
- The build logs of the Mac are not in the record, because they hold paths of the machine.
- Not run in this iteration: anything on macOS 26; a mount with `nosymfollow` (nothing new was tried; the four refusals of iteration 1 stand); a macOS before 13; the unit tests of `src/links.rs` against the prototype.

### Other checks

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `df -h /System/Volumes/Data` before the build of the scratch copy and before each container run: 55 GB free before the second run, 47 GB at the end.
- At the end: `cargo clean` for the scratch probe and for the scratch copy (1.2 GiB removed). `docker ps -a` with the name of this design as its filter shows no container.

### Leftovers

Nothing in the source tree. Scratch that this session made and that only `rm` or a command of the container tool can remove; none of it is tracked by git.

- In the worktree, `target/design2-028/` (48 MB after the clean): `probe/`, `copy/` (an export of the tree with the prototype), `linux/` (the four scripts), `out/` (every output), `work/` (the folders of the layouts on the Mac).
- `target/design1-028/` of iteration 1 is still there (48 MB). `target/dr1-028/` is the design reviewer's.
- On the volume `pero-linux-ext4`: the folder `design2-028` with the layouts of the runs `linux1` and `linux2`, beside `design1-028`.
- On the volume `pero-linux-target-137`: the folder `028`, the same one as in iteration 1.
- No container, no new volume, no new image.
