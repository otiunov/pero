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
