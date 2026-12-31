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

## Acceptance tests

Step 2a. Written from `spec.md` and `test-cases.md` of design 2, as `design-review-2.md` approved them, before any code of the task and without reading one. The branch first took main `76c2cb5` by a local merge, so the target is written on the check with `--no-fail-fast`. The target cannot compile on the branch until development adds the interface of section 4 of the specification; `scripts/check.sh` was therefore not run in the worktree.

### Files

Added, and nothing else under `tests/acceptance/` was added or changed: no manifest (Cargo finds the target by its folder), no other test file, nothing in `tests/acceptance/src/`. The freeze of this task is the folder `tests/acceptance/tests/platform_walk/`.

While the step ran, main moved from `76c2cb5` to `355e126` (034-platform-open-macos-26). The branch has not taken that commit: no merge beyond the first was asked of this step. So `git diff origin/main -- tests/acceptance` also shows three files of the target `platform_open` that 034 changed on main, while `git diff origin/main...HEAD -- tests/acceptance` and `git diff 76c2cb5 HEAD -- tests/acceptance` show the ten files below and nothing else. In `crates/pero-platform`, 034 changed the comment of `open_regular` alone, so nothing that these tests call changed.

| File | Lines | What it holds |
| --- | --- | --- |
| `tests/acceptance/tests/platform_walk/main.rs` | 94 | The rules of the target (T1 to T5) and its modules |
| `tests/acceptance/tests/platform_walk/support.rs` | 549 | The lines `did not run` and `did not check`, the temporary folder as `<t>` and as `<c>`, the layout helpers, `read`, and one `expect_…` function for every answer of the conventions |
| `tests/acceptance/tests/platform_walk/support/mounts.rs` | 168 | `/proc/self/mountinfo` read as text, the mount of a path, and the second path of a folder for case 24 |
| `tests/acceptance/tests/platform_walk/support/swap.rs` | 757 | The swap: the rounds, the two threads, the floors, the paced swapper, the one lock, the guard, the line of a case and the line of the system |
| `tests/acceptance/tests/platform_walk/at_rest.rs` | 333 | Cases 1, 2, 6, 12 |
| `tests/acceptance/tests/platform_walk/bounds.rs` | 159 | Cases 3, 4 |
| `tests/acceptance/tests/platform_walk/kinds.rs` | 189 | Cases 5, 15 |
| `tests/acceptance/tests/platform_walk/permissions.rs` | 473 | Cases 7, 8, 9, 13, 14 |
| `tests/acceptance/tests/platform_walk/texts.rs` | 124 | Cases 10, 11 |
| `tests/acceptance/tests/platform_walk/swapped.rs` | 363 | Cases 20 to 28 |

### The tests by case

24 tests, one for each of the 24 acceptance cases of `test-cases.md` (1 to 15 and 20 to 28).

| Case | Test |
| --- | --- |
| 1 | `at_rest::case_01_a_path_without_a_link_reads_as_an_open_does` |
| 2 | `at_rest::case_02_links_on_the_path_are_read_as_the_system_follows_them` |
| 3 | `bounds::case_03_forty_links_are_read_and_one_more_is_refused` |
| 4 | `bounds::case_04_paths_that_are_refused_before_or_without_a_walk` |
| 5 | `kinds::case_05_what_is_no_regular_file_is_named_and_a_named_pipe_is_not_opened` |
| 6 | `at_rest::case_06_walk_path_gives_the_path_without_links_and_what_it_names` |
| 7 | `permissions::case_07_a_folder_that_may_not_be_searched_is_named_and_not_entered` |
| 8 | `permissions::case_08_a_link_of_the_user_in_a_sticky_folder_that_everybody_may_write_is_followed` |
| 9 | `permissions::case_09_a_link_that_may_not_be_read_is_refused_with_an_error_that_names_it` |
| 10 | `texts::case_10_a_link_text_that_is_not_utf_8_is_followed_as_the_system_follows_it` |
| 11 | `texts::case_11_a_link_with_an_empty_text_leads_nowhere` |
| 12 | `at_rest::case_12_nothing_is_kept_from_one_call_to_the_next` |
| 13 | `permissions::case_13_a_link_of_another_user_in_a_sticky_folder_is_refused_at_the_last_part` |
| 14 | `permissions::case_14_a_link_on_a_mount_with_nosymfollow_is_refused_with_an_error_that_names_it` |
| 15 | `kinds::case_15_the_messages_their_sources_and_the_three_types_that_are_send` |
| 20 | `swapped::case_20_a_link_above_the_file_gives_one_file_with_its_own_values` |
| 21 | `swapped::case_21_a_link_as_the_last_part_gives_one_of_its_two_files` |
| 22 | `swapped::case_22_a_path_that_crosses_the_link_twice_has_one_text_for_it` |
| 23 | `swapped::case_23_one_link_under_two_spellings_is_one_link` |
| 24 | `swapped::case_24_one_link_under_two_paths_of_its_folder_is_one_link` |
| 25 | `swapped::case_25_a_second_link_in_the_folder_of_the_name_is_not_taken_for_the_first` |
| 26 | `swapped::case_26_a_name_that_is_a_file_and_a_link_in_turn_gives_one_of_the_two_files` |
| 27 | `swapped::case_27_an_old_target_that_is_gone_at_once_is_walked_again` |
| 28 | `swapped::case_28_walk_path_leads_into_the_old_target_or_into_the_new_one` |

### Where a test follows a finding, and where a row left a choice

- **Case 10 follows F20 of `design-review-2.md`.** In the branch “the file could not be made”, when the test's own `std::fs::read(<c>/l)` fails with the kind `InvalidInput`, the expected answer of both calls is `Changed` (G1, point 12). With every other kind both calls are an `Io` of that kind, as the row has it. No other row was read with a finding: F17 and F18 change no expected value of an acceptance case.
- Nothing is written for Appendix A. Cases 20, 21, 22, 25 and 28 do not allow `Changed`, as their rows say.
- Cases 13 and 14: a variable that is set to the empty text counts as not set. `S` must be written as a walked path is written (no empty part, no part `.` or `..`, no `/` at its end), because the case builds the walked path of a link from it and compares it with the field `link` byte for byte; another spelling fails the case with a message that says so. Case 13 fails when the two links have two owners, and when the tests run as the user id 0 (the row has “`me` is not 0” among what the layout promises).
- Case 1 also asks `into_path()` and compares the two answers of `walk_path` for one path with `==`, which the derived `PartialEq` of section 4 gives.
- Case 7, the user who is stopped: “the same `path()`” is asserted as `<c>/locked` for both.
- Cases 23 and 24 decide once, in a folder of their own before the first round, whether they can run, and write `did not run` there. A round whose folder then answers otherwise fails the case.
- Case 24 on Linux takes a second path from the lines of `/proc/self/mountinfo` that name the same device and the same root as the mount of `c`; when that file cannot be read there is no second path. On macOS the second path is `/System/Volumes/Data` in front of `c`. Either is used only when it differs from `c`, has no symbolic link on it and names the same device and file number as `c`.
- The line for the user id 0 is written with the user id that the test reads, which is 0 whenever the line is written.
- The line of the system holds the folder of a round, so a log of a run holds a path of the machine that ran it. No verdict depends on the line.

Nothing in the specification was too inexact to write a test from, and no row was bent.

### How the target was verified

The function under test does not exist, so the target ran against a stand-in in a scratch copy of the branch (`target/acc-028/copy`, an export of the head after the merge, with the new target copied in). The stand-in is the test author's own, written from sections 5 and 6 of the specification: a module `src/walk.rs` of the copy's `pero-platform` with the walk, and the hold of a link in the copy's `src/sys/` (`freadlink` on macOS; `readlinkat` on the handle and `fstatvfs` on Linux). It is not committed and is handed to nobody. A variable of its own, `PERO_STANDIN_FAULT`, switches one deliberate fault on.

In the scratch copy, with the stand-in:

- `cargo fmt --all -- --check`, `cargo clippy -p pero-acceptance --test platform_walk --locked -- -D warnings` and `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone and first: 1 passed. Then `scripts/check.sh`, once, whole: `==> all checks passed`, 79 result lines, none failed; the target `platform_walk` 24 passed.
- The target alone on the Mac (macOS 27.3.1, build 26C91, APFS that ignores case, 12 processors): 24 passed at its first run.
- The target in a container of `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors, the user `pero` with the id 1001), with `TMPDIR` on ext4 (`/e/acc-028`, the volume mounted a second time at `/e2`) and on tmpfs (`/t/tmp`): 24 passed on each, at the first run.

No swap case failed in any run without a seeded fault, so nothing was run again for a verdict.

What did not run, as the rows say, without a seeded fault:

| System | `did not run` | `did not check` |
| --- | --- | --- |
| macOS, APFS | 13, 14 | 10: a walked path that is not UTF-8 |
| Linux, ext4 | 9, 11, 13, 14, 23 | none |
| Linux, tmpfs | 9, 11, 13, 14, 23, 24 | none |

**Case 13 with its folder.** In the container only, the root of the container made the folder of the row at `/t/foreign` (mode `1777`, owner 0; `file` and `dir/file` with the bytes `foreign`) and a second user, `other` with the id 1002, made the two links. With `PERO_TEST_FOREIGN_LINKS=/t/foreign` the case ran as the user `pero` and passed, alone and within the whole target on ext4. `/proc/sys/fs/protected_symlinks` was 1.

**Case 14 with a folder that keeps no promise.** In the container, with `PERO_TEST_NOSYMFOLLOW=/t/tmp`, which lies on a mount without the option, the case failed as it must and wrote no `did not run`: `case 14: PERO_TEST_NOSYMFOLLOW is set to "/t/tmp", and its mount has not the option nosymfollow`. The case never ran against a mount with `nosymfollow`: there is none here (the four refusals of design 1 stand, and nothing new was tried).

Neither variable was set on the Mac.

### What every swap case printed against the stand-in

The lines are those of the first run on each file system, word for word. The line of the system is shortened where it holds a path of the machine.

APFS, 5 rounds (`platform_walk: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round …`):

```
platform_walk: case 20: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 53771 moves, 49873 times the mode 0600, the size 2 and the bytes r1, 50127 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 52054 moves, 50028 times Bytes(x), 49972 times Bytes(y)
platform_walk: case 22: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 68428 moves, 49910 times Bytes(r1a), 50090 times Bytes(r2b)
platform_walk: case 23: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 93604 moves, 50078 times Bytes(r1a), 49922 times Bytes(r2b), 0 times Changed
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 89133 moves, 50037 times Bytes(r1a), 49963 times Bytes(r2b), 0 times Changed
platform_walk: case 25: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 88828 moves, 50126 times Bytes(sa), 49874 times Bytes(sb)
platform_walk: case 26: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 21287 moves, 51638 times Bytes(file), 48362 times Bytes(two)
platform_walk: case 27: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 17876 moves, 50044 times Bytes(r1), 49956 times Bytes(r2)
platform_walk: case 28: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 38422 moves, 50063 times an Ok with is_folder() whose path() is <c>/r1/app, 49937 times an Ok with is_folder() whose path() is <c>/r2/app
```

The run of the target inside `scripts/check.sh` gave 5 of 5 rounds for the nine cases again, with 0 times `Changed` in cases 23 and 24.

ext4, 20 rounds (`platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/acc-028/.tmp9bgDOX; its mount /e, type ext4, source /dev/vda1, options rw,relatime`):

```
platform_walk: case 23 did not run: the volume of the temporary folder tells case apart
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 886676 moves, 197704 times the mode 0600, the size 2 and the bytes r1, 202296 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 879942 moves, 200181 times Bytes(x), 199819 times Bytes(y)
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1290192 moves, 202256 times Bytes(r1a), 197744 times Bytes(r2b)
platform_walk: case 24: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1737706 moves, 205349 times Bytes(r1a), 194651 times Bytes(r2b), 0 times Changed
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1566684 moves, 203092 times Bytes(sa), 196908 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 93498 moves, 107530 times Bytes(file), 292470 times Bytes(two)
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 133611 moves, 200293 times Bytes(r1), 199707 times Bytes(r2)
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 720608 moves, 200573 times an Ok with is_folder() whose path() is <c>/r1/app, 199427 times an Ok with is_folder() whose path() is <c>/r2/app
```

tmpfs, 20 rounds (`platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /t/tmp/.tmpC9W3gK; its mount /t, type tmpfs, source tmpfs, options rw,nosuid,nodev,relatime`):

```
platform_walk: case 23 did not run: the volume of the temporary folder tells case apart
platform_walk: case 24 did not run: no second path to the temporary folder
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1780984 moves, 201222 times the mode 0600, the size 2 and the bytes r1, 198778 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1763610 moves, 207527 times Bytes(x), 192473 times Bytes(y)
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 2759679 moves, 201637 times Bytes(r1a), 198363 times Bytes(r2b)
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 3360378 moves, 200322 times Bytes(sa), 199678 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 199180 moves, 104707 times Bytes(file), 295293 times Bytes(two)
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 198539 moves, 199984 times Bytes(r1), 200016 times Bytes(r2)
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1448721 moves, 203651 times an Ok with is_folder() whose path() is <c>/r1/app, 196349 times an Ok with is_folder() whose path() is <c>/r2/app
```

### The faults seeded in the stand-in

33 faults, each switched on alone, in the scratch copy only. On Linux every fault ran against the whole target on ext4, with the folder of case 13 set (two container runs, each with a first pass without a fault: 24 passed). On the Mac a fault that touches the walk under a swap ran against the whole target; a fault that can only show at rest ran with `--skip swapped`, and those rows are marked *(at rest)*. “none” means that the target passed.

| Fault | What the stand-in does wrong | Cases that failed on the Mac (APFS) | Cases that failed on Linux (ext4) |
| --- | --- | --- | --- |
| `follow` | No walk: the system follows the links (`open_regular` with `LastLink::Follow`; `canonicalize` for `walk_path`) | 3, 4, 6, 7, 8, 9, 15, 22, 23, 24 | 3, 4, 6, 7, 8, 13, 15, 20, 21, 22, 24, 25, 26, 27 |
| `no-kept-text` | A text is read again at every crossing of a link | 22, 23, 24 | 22, 24 |
| `path-only` | A kept link is known by its walked path alone (no L3, no L4) | 23, 24 | 24 |
| `number-only` | A kept link is known by device and file number, without the folder rule (no L4) | 23, 24 | 24 |
| `loose-folder` | The folder rule without its last question | 23 | none |
| `strict-folder` | The folder rule ends the attempt whenever a kept link has left its name | 25 | 25 |
| `no-link-count` | The folder rule does not look at the link counts (L4, step 2) | none | none |
| `recheck` | Every kept link is asked again at the end of the walk, and a change ends the attempt | 20, 21, 22, 25, 28 | 20, 21, 22, 25, 28 |
| `one-attempt` | No second attempt | 26, 27 | 26, 27 |
| `out-of-date-no-retry` | No second attempt after an attempt that is out of date | 26 | 26 |
| `not-found-no-retry` | No second attempt after `NotFound` behind a link | 27 | 27 |
| `cache` | Texts are kept from one call to the next | 12, 20, 21, 22, 23, 24, 25, 27, 28 | 12, 13, 20, 21, 22, 24, 25, 26, 27, 28 |
| `last-part-not-walked` | A link at the last part is left to the open | 16 cases: 2, 3, 5 to 12, 21 to 26 | 14 cases, among them 10, 13, 21 and 26 |
| `mark-not-asked` | The folder mark asks nothing (W4) | 2, 6, 7 *(at rest)* | 2, 6, 7 |
| `absolute-not-reset` | A text that starts with `/` is walked from where the link lies | 2, 6, 8 *(at rest)* | 2, 6, 8, 20, 21, 24, 28 |
| `empty-text-is-dot` | An empty text names the folder of the link | 11 *(at rest)* | none: case 11 does not run |
| `lossy-text` | A text that is not UTF-8 is repaired | none *(at rest)*: APFS holds no such name | 10 |
| `bound-41` | 41 links are read | 3 *(at rest)* | 3 |
| `bound-39` | 40 links are refused | 3 *(at rest)* | 3 |
| `count-once` | A text that is used again is not counted | 6; case 3 never returned and the run was stopped *(at rest)* | 6; case 3 never returned and the run ended by its time limit |
| `links-plus-one` | `links()` is one too large | 1, 3, 6, 8 *(at rest)* | 1, 3, 6, 8 |
| `mode-raw` | `mode()` holds the bits of the file type | 1, 7 *(at rest)* | 1, 7 |
| `fifo-as-other` | A named pipe is named `Other` | 5 *(at rest)* | 5 |
| `walked-in-error` | The field `path` of an error after the walk is the walked path | 2, 5 *(at rest)* | 2, 5 |
| `relative-walked` | A path without `/` at its start is walked | 4, 15 *(at rest)* | 4, 15 |
| `nul-walked` | A path with a NUL byte is walked | 4 | 4 |
| `unreadable-as-io` | A link that may not be read is an `Io` | 9 *(at rest)* | none: case 9 does not run |
| `no-sticky-rule` | No rule L6 | none *(at rest)*: case 13 does not run | 13 |
| `sticky-every-part` | L6 at every part and not only at the last | none *(at rest)*: case 13 does not run | 13 |
| `sticky-any-owner` | L6 refuses the link of the user of the process too | 8 *(at rest)* | 8 |
| `sticky-no-folder-owner` | L6 refuses a link of the owner of the folder | none *(at rest)* | none |
| `no-follow-ignored` | The flag of the mount is not looked at (L2) | none *(at rest)* | none |
| `invalid-input-is-io` | An answer of the kind `InvalidInput` to a question about an entry is an `Io` and is not asked again (W6) | none | none |

Every acceptance case failed under at least one fault, except case 14, which ran nowhere: 1 (`mode-raw`, `links-plus-one`), 2, 3, 4, 5, 6, 7, 8, 9 (on the Mac), 10 (`lossy-text` on Linux), 11 (on the Mac), 12 (`cache`), 13 (in the container, with its folder), 15, 20 and 28 (`recheck`, `cache`), 21, 22, 23 (on the Mac), 24, 25 (`strict-folder`, `recheck`), 26, 27.

**The faults that survived everywhere here**, for which the unit tests of the developer are the only hold:

- `no-follow-ignored`: L2. Acceptance case 14 runs only with `PERO_TEST_NOSYMFOLLOW`; unit cases 45 and 54 hold the rule.
- `invalid-input-is-io`: W6, and with it the no-answer rule of L1 and A2. Neither system here gives that answer; unit cases 85 to 89 hold it.
- `no-link-count`: L4, step 2. No acceptance case has a hard link to a link; the specification puts that outside the premise (M24).
- `sticky-no-folder-owner`: L6, the owner of the folder. No acceptance case has a link of the owner of a sticky folder who is not the user of the process; it needs a second user.

**Survived on one system:** `loose-folder` on Linux (only case 23 catches it, and it runs only where the volume ignores case); `path-only` and `number-only` are caught on tmpfs by nothing, because there case 24 does not run either (not run with a fault on tmpfs; it follows from what runs there); `empty-text-is-dot` and `unreadable-as-io` on Linux; `lossy-text`, `no-sticky-rule` and `sticky-every-part` on the Mac.

**Not seeded:** a handle on a link that stays open after the walk (A6); a wrong message text or a missing `Send` (case 15 compares the texts with those of section 4 and would not compile without the bounds); anything of Appendix A.

Two of the runs with a fault did not end by themselves, as the brief of the step foresaw: with `count-once` a circle of two links is never counted out, and case 3 does not return. On the Mac the background command was stopped with the task tool of the session; in the container the run ended by its time limit of 1500 seconds.

### What was not run

- Anything on macOS 26, and anything on a macOS before 13. The Mac of the loop has macOS 27.3.1.
- Case 14 against a mount with `nosymfollow`, on any system.
- Case 13 with its folder on the Mac, and on ext4 as the place of the folder (the folder lay on tmpfs).
- Case 9 and case 11 on Linux, case 23 on Linux, case 24 on tmpfs: the rows say that they do not run there.
- Case 10 in its branch of F20: on APFS the test's own read did not fail with the kind `InvalidInput`, so the branch that expects `Changed` was compiled and never taken.
- The line for the user id 0 of cases 7, 9 and 13: nothing ran as the user id 0, on the Mac or as the test user of the container.
- `scripts/check.sh` in the worktree itself, and the whole check on Linux; on Linux only the target `platform_walk` ran, and the Linux lint ran on the Mac for the target `x86_64-unknown-linux-gnu`.
- The faults at rest against the swap cases on the Mac (the rows marked above).

### The container

Three runs, each one `docker run --rm` of `ubuntu:26.04` under a name that starts with `pero-linux-acc-028`, without privileges and on the default network: the volume `pero-linux-cargo` at `/cargo`, the volume `pero-linux-ext4` at `/e` and a second time at `/e2`, the volume `pero-linux-target-137` at `/tgt`, `--tmpfs /t:exec,mode=1777`, and the scratch copy read-only at `/src`. No `mount` and no `unshare` inside. The root of the container installed the compiler tools, made the users `pero` and `other` and the folder of case 13, and started everything else as `pero`. The build went into `/tgt/u028/t`, which cargo made itself, with `CARGO_INCREMENTAL=0`; that folder is kept for the later steps of this task.

### Other checks

- `ls -d ~/.pero` at the start and at the end: no such folder. No `pero` binary was started by hand.
- `df -h /System/Volumes/Data` before the builds and before every container run: 116 GB free at the start, 75 GB before the last container run (other programs wrote on the volume meanwhile).
- At the end: `cargo clean` in the scratch copy. `docker ps -a` with the name of this step as its filter shows no container.
- Said plainly: one message of this session held two test runs (two faults at rest, one after the other), and the heading of this section was first appended with a shell command and not with a file tool. Neither changed a result.

### Leftovers

Nothing in the source tree. Scratch that this step made and that only `rm` or a command of the container tool can remove; none of it is tracked by git.

- In the worktree, `target/acc-028/` (203 MB after the clean): `head.tar` (the export), `copy/` (the scratch copy with the stand-in, the two scripts of the container in `copy/acc-linux/`, and what the dashboard build of the check installed and built there), `out/` (every output).
- On the volume `pero-linux-ext4`: the empty folder `acc-028`.
- On the volume `pero-linux-target-137`: the build folder `u028/t`, kept on purpose; `cargo clean` with `CARGO_TARGET_DIR=/tgt/u028/t` clears it.
- No container, no new volume, no new image.

## Development 1

Development, iteration 1: the specification of design 2 built in `pero-platform`. The branch first took main `355e126` (task 034) with a clean merge. Nothing of Appendix A was built.

### What was built

- `crates/pero-platform/src/walk.rs` (new): `open_walked`, `walk_path`, `WalkedPath` and `WalkError` with the eight messages of section 4, and the private walk: the parts of a text (W1), one question per part (W3, W4), the no-answer rule with at most 16 questions in place (W6), the hold of a link (L1), the refusal on a mount with nosymfollow before the record is looked up (L2), one record per link by device and number (L3), the folder rule with the link counts (L4), the sticky-folder rule at the last part with the owner from the handle (L6), the count of 40 and the empty text (L7), the link that may not be read (L8), the look (A1), the open through `open_regular` with `LastLink::Refuse` and its own loop (A2), two attempts and never a third (A3), `NotAbsolute` and the NUL byte before anything is asked (A5). The system is reached through one private trait, `Ask`, so the unit tests replace it. The file holds no `unsafe`, no `cfg` and no call of `libc`.
- `crates/pero-platform/src/sys/mod.rs`: `hold_link`, the values `Hold`, `HeldLink` and `NoAnswer`, the text buffer that doubles from 1024 bytes to 1 MiB, and, for tests only, the module `premise` that the premise cases share.
- `crates/pero-platform/src/sys/linux.rs`: the open flags of a link, the text through `readlinkat` with an empty path, the mount flags through `fstatvfs` with the bit `ST_NOSYMFOLLOW` (0x2000) and `EBADF` read as "no such option".
- `crates/pero-platform/src/sys/macos.rs`: the open flags of a link and the text through `freadlink`.
- `crates/pero-platform/src/lib.rs`: the module and the four public names. `crates/pero-platform/src/open.rs`: the three comment lines of section 8, found by their text; the fourth limit of task 034 is as main has it.
- No manifest and no lock file changed. No dependency was added.

### Every `unsafe` block added

| File | Call | Reason written next to it |
| --- | --- | --- |
| `sys/linux.rs` | `libc::readlinkat` | the text of a link is read through its handle, which `std` does not offer; the buffer is a live slice and the system writes at most its length |
| `sys/linux.rs` | `libc::fstatvfs` | the mount flags of a handle; the answer is a local value that lives until the call has returned |
| `sys/linux.rs` | `assume_init` of that answer | read only after the call reported success; the structure holds only integers |
| `sys/macos.rs` | `libc::freadlink` | the text of a link is read through its handle; the buffer is a live slice and the system writes at most its length |

### The unit tests by case

All in `pero-platform`. 113 unit tests run on macOS and 110 on Linux (the counts differ by the tests that exist on one system only).

| Case | Test | Where |
| --- | --- | --- |
| 40 | `case_40_the_parts_of_a_text`, `a_walked_path_gets_a_name_and_loses_its_last_one` | `walk.rs` |
| 41 | `case_41_a_second_attempt_is_made_in_two_cases_and_never_a_third` | `walk.rs` |
| 42 | `case_42_a_link_that_is_crossed_twice_is_asked_and_held_once` | `walk.rs` |
| 43 | `case_43_one_link_under_two_walked_paths_is_one_record` | `walk.rs` |
| 44 | `case_44_the_folder_rule_compares_a_new_link_with_the_kept_links_of_its_folder`, `the_folder_of_a_record_is_asked_once_in_an_attempt` | `walk.rs` |
| 45 | `case_45_a_link_on_a_mount_with_nosymfollow_is_refused_and_nothing_is_followed` | `walk.rs` |
| 46 | `case_46_a_link_at_the_last_part_of_a_sticky_folder_is_judged_by_the_owner_of_its_handle` | `walk.rs` |
| 47 | `case_47_the_ends_of_a_hold_that_gives_no_link` | `walk.rs` |
| 48 | `case_48_a_file_that_takes_the_name_of_a_link_before_the_hold_is_read_by_the_second_attempt` | `walk.rs` |
| 49 | `case_49_a_link_at_the_look_is_out_of_date` | `walk.rs` |
| 50 | `case_50_not_found_behind_a_link_gives_a_second_attempt` | `walk.rs` |
| 51 | `case_51_forty_links_are_read_and_the_walk_ends_when_the_count_passes_forty` | `walk.rs` |
| 52 | `case_52_at_most_41_links_are_held_and_none_after_the_walk` | `walk.rs` |
| 53 | `case_53_a_hold_gives_what_the_handle_says_and_a_held_number_does_not_come_back`, `a_hold_counts_the_names_of_a_link_with_a_hard_link` | `sys/mod.rs` |
| 54 | `case_54a_…`, `case_54b_…`, `case_54c_…` (Linux only) | `sys/linux.rs` |
| 55 | `case_55_walk_path_asks_about_entries_and_holds_links_and_opens_nothing` | `walk.rs` |
| 56 | `case_56_the_eight_messages_and_the_one_source` | `walk.rs` |
| 57 | `case_57_the_buffer_for_a_text_doubles_up_to_one_mebibyte`, `the_text_buffer_doubles_up_to_one_mebibyte_and_then_fails` | `sys/mod.rs` |
| 85 | `case_85_premise_1_the_question_about_an_entry_whose_link_is_replaced` | `sys/mod.rs` |
| 86 | `case_86_premise_2_one_hold_of_a_link_that_is_replaced` | `sys/mod.rs` |
| 87 | `case_87_premise_3_a_link_that_is_held_keeps_its_number_and_its_text` | `sys/mod.rs` |
| 88 | `case_88_premise_4_a_regular_file_whose_name_is_replaced` | `walk.rs` |
| 89 | `case_89_no_answer_is_asked_again_in_place_and_is_never_no_link` | `walk.rs` |

Also: `a_link_text_that_is_not_utf_8_is_followed_byte_for_byte`, `a_path_that_is_not_absolute_asks_nothing`, `the_public_functions_read_through_a_link_and_refuse_what_is_no_file`.

- F19: the premise cases 85, 86 and 88 run their rounds through `premise::rounds`, which fails the test at once when the second thread has ended before its flag was set, so a thread that dies with an error ends the test.
- The premise cases share one lock, so one swap runs at a time, and they print their lines to the standard error themselves.
- No unit test asks the system about a replaced link above the last part.

### The survivor faults and the unit test that catches each

Each fault was seeded in a scratch copy of the head (`target/dev1-028/copy`, never in the worktree's own files) and the unit tests of `walk` were run without the premise cases; the unchanged copy passed. Run on the Mac only: the tests that catch them use the test double of the system and do not depend on the system below.

| Fault | Fails |
| --- | --- |
| `no-follow-ignored` | case 45 |
| `invalid-input-is-io` | case 89 |
| `no-link-count` | case 44 |
| `sticky-no-folder-owner` | case 46 |
| `loose-folder` | case 44 |
| `path-only` | cases 43, 44, `the_folder_of_a_record_is_asked_once_in_an_attempt` |
| `number-only` | case 44, `the_folder_of_a_record_is_asked_once_in_an_attempt` |
| `empty-text-is-dot` | case 51 |
| `unreadable-as-io` | case 47 |
| `lossy-text` | `a_link_text_that_is_not_utf_8_is_followed_byte_for_byte` |
| `no-sticky-rule` | case 46 |
| `sticky-every-part` | cases 43, 44, 45, 46, 51, `the_folder_of_a_record_is_asked_once_in_an_attempt` |

The real bit of a real mount with nosymfollow (case 54b with `PERO_TEST_NOSYMFOLLOW`) was not seen: no such mount can be had within the rules of this step. Case 54a compares the flags of the handle with the mount options of `/proc/self` for `nosuid`, `nodev` and `noexec`, and 54c checks the reading of the answer.

### The counts

On the Mac (macOS 27.3.1, build 26C91, 12 processors, APFS):

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole: "all checks passed", no target with a failure. `platform_walk` 24 passed (cases 13 and 14 did not run; case 10 did not check a walked path that is not UTF-8), `platform_open` 31 passed, the unit tests of `pero-platform` 113 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean. `cargo doc -p pero-platform --no-deps`: no warning.
- `git diff --exit-code eaad36b HEAD -- tests/acceptance/tests/platform_walk/`: exit 0.

On Linux (one `docker run --rm` of `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0, the user `pero` with the id 1001):

| | ext4 | tmpfs |
| --- | --- | --- |
| unit tests of `pero-platform` | 110 passed | 110 passed |
| `platform_walk` | 24 passed; did not run: 9, 11, 13, 14, 23 | 24 passed; did not run: 9, 11, 13, 14, 23, 24 |
| `platform_open` | 31 passed | 31 passed |

Case 13 alone with `PERO_TEST_FOREIGN_LINKS` naming the sticky folder with the links of a second user (on tmpfs): 1 passed, and it ran.

### What the swap cases printed

Every swap case passed all its rounds on every system: 5 of 5 with 100000 calls on APFS, 20 of 20 with 400000 calls on ext4 and on tmpfs. No case named an answer outside its list. The numbers are moves, then the two answers.

| Case | APFS | ext4 | tmpfs |
| --- | --- | --- | --- |
| 20 | 48166; 49865 `r1`, 50135 `r2-longer` | 872168; 200792, 199208 | 1796520; 201711, 198289 |
| 21 | 47612; 50069 `x`, 49931 `y` | 863386; 200743, 199257 | 1745974; 203415, 196585 |
| 22 | 62481; 49966 `r1a`, 50034 `r2b` | 1271615; 200276, 199724 | 2661738; 199163, 200837 |
| 23 | 85317; 49904, 50096, 0 `Changed` | did not run | did not run |
| 24 | 79818; 49941, 50059, 0 `Changed` | 1704410; 204884, 195116, 0 `Changed` | did not run |
| 25 | 80342; 49817 `sa`, 50183 `sb` | 1556001; 200740, 199260 | 3251713; 200716, 199284 |
| 26 | 22191; 50128 `file`, 49872 `two` | 102702; 115467, 284533 | 194906; 108885, 291115 |
| 27 | 17074; 49947 `r1`, 50053 `r2` | 132885; 200328, 199672 | 189670; 200703, 199297 |
| 28 | 36204; 49749 `r1/app`, 50251 `r2/app` | 705556; 200784, 199216 | 1442943; 205670, 194330 |

### What the premise cases printed

Every premise passed 4 of 4 rounds on every system, and no question, hold or open gave "no answer" (0 times, at most 0 in a row, everywhere).

| Premise | APFS | ext4 | tmpfs |
| --- | --- | --- | --- |
| 1 (case 85): 1000000 questions | 11063 moves; 1000000 times a symbolic link | 67655 moves; 1000000 | 154413 moves; 1000000 |
| 2 (case 86): 400000 holds | 49361 moves; 200159 text a, 199841 text b | 257926 moves; 198153, 201847 | 387490 moves; 201924, 198076 |
| 3 (case 87): 20000 replacements | 0 new links with the held number, 0 changes, 0 no answer | the same | the same |
| 4 (case 88): 400000 calls | 48940 moves; 400000 times a regular file; open 199963 `x`, 200037 `yy` | 55960 moves; 400000; 194076, 205924 | 317659 moves; 400000; 200096, 199904 |

Case 54 on Linux printed, on both file systems: `pero-platform: unit case 54 did not see a mount with nosymfollow: PERO_TEST_NOSYMFOLLOW is not set`.

### What was not run

- macOS 26 and every macOS before 27: nothing here runs one. The floor macOS 13 of the hold through the handle rests on the specification, not on a run of this step.
- A mount with nosymfollow: acceptance case 14 and the real mount of unit case 54b.
- Acceptance case 13 on the Mac (no second user, nothing as root). Cases 9 and 11 on Linux and case 23 on Linux are not for that system; case 24 did not run on tmpfs (one path only).
- The seeded faults on Linux.
- The check on GitHub: nothing was pushed.

### Departures from the specification, and choices it left

None changes a rule or an expected value.

- A record made after the folder rule keeps the identity of the folder that the rule has just asked for, so the folder of a record is asked once in an attempt, and that question is the one counted.
- The walk does not keep which of the four calls of a hold gave no answer: `sys` reports it (`NoAnswer`) and premise 2 counts it, the walk only knows "no answer".
- The error for a NUL byte is built here, of the kind `InvalidInput` with the text "the path holds a NUL byte"; it is not the error object of `std`.
- In the tests on a real tree an attempt is counted as a question about the first part of the canonical temporary path.

### The container

Two runs, each one `docker run --rm` of `ubuntu:26.04` under a name that starts with `pero-linux-dev1-028`, without privileges and on the default network: the volume `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` and a second time at `/e2`, `pero-linux-target-137` at `/tgt`, `--tmpfs /t:exec,mode=1777`, the worktree read-only at `/src`. No `mount` and no `unshare` inside. The root of the container installed the compiler tools, made the users `pero` and `other` and the folder of case 13; everything else ran as `pero`, into the build folder `/tgt/u028/t`.

The first run ended in the build: the build folder still held the generated list of dashboard pages of the acceptance step's copy, and the worktree had no built pages yet. The second run was made after the whole check on the Mac had built the pages, and it cleared `pero-dashboard` as well as `pero-platform` and `pero-acceptance` from the build folder first. Its results are the ones above.

### Said plainly

- Against "one simple command per call": several calls of this session joined commands (formatting with the lint, staging with the commit, a few look-ups joined with `;`), and the seeded faults were run by one script with a loop, thirteen test runs in one message.
- One call used a shell heredoc that appended nothing to `crates/pero-platform/src/sys/linux.rs`; the file was not changed by it.
- `df -h /System/Volumes/Data` before the whole check and before each container run: 85, 83 and 79 GB free.
- `ls -d ~/.pero` at the start and at the end: it does not exist.

### Leftovers

Nothing in the source tree. None of this is tracked by git, and only `rm` or a command of the container tool can remove it.

- In the worktree, `target/dev1-028/` (50 MB after `cargo clean` in the copy): `head.tar`, `copy/` (the export with the seeded faults), `faults.sh`, `linux/` (the two scripts of the container), `out/` (every output).
- In the worktree, what the dashboard build of the check installed and built, ignored by git: `crates/pero-dashboard/ui/node_modules` and `crates/pero-dashboard/pages/dist`.
- On the volume `pero-linux-ext4`: the empty folder `dev1-028`.
- On the volume `pero-linux-target-137`: the build folder `u028/t`, now with the build of this head.
- No container, no new volume, no new image.

## Publish

Publish, attempt 1. No code and no test was changed. This section is the last commit before the push; what happens after it (the push, the pull request, the check on Linux, the run of `check-macos`) is in the report of the publish session to the main session and not in this file, because nothing is committed after the push.

### Steps and results, before the push

All on the Mac of the loop (macOS 27.3.1, build 26C91, 12 processors, APFS), in the worktree. The outputs are in `target/publish-028/` of the worktree, which git does not track.

| Step | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero`; `df -h /System/Volumes/Data` | No such folder. 64 GiB free |
| 2 | `git fetch origin`; `git merge --no-edit origin/main` | The branch was at `3897ce2`, main at `723da82` (two commits ahead of the `355e126` that the branch held: tasks 139 and 032). The merge was clean, made by the strategy `ort`, with one file merged by git itself (`docs/open-questions.md`). The merge commit is `cbea3eb` |
| 3 | `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and first | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out` |
| 4 | `scripts/check.sh`, once, whole (`check.log`) | Exit code 0, `==> all checks passed`. 81 lines that start with `test result: `; in all 4041 passed, 0 failed, 0 ignored. The unit tests of `pero-platform`: `test result: ok. 113 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.46s`. The target `platform_walk`: `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 77.65s` |
| 5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.log`) | Exit code 0, no line that starts with `warning` or `error` |
| 6 | Reading `scripts/check.sh` (case 76, V1) | The test step is `cargo test --workspace --locked --no-fail-fast` |
| 7 | `git diff --exit-code eaad36b66cd6225a7aefaca0b6dea804bc50e8aa HEAD -- tests/acceptance/tests/platform_walk/` | Exit code 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` names the ten added files of `tests/acceptance/tests/platform_walk/` that the section “Acceptance tests” lists, and nothing else |
| 8 | `git diff origin/main...HEAD`, written to `branch.diff` (15716 lines) and searched | No added line holds a home folder, a path of the worktree or of the checkout, a temporary folder of a user of this machine, a user or account name, or an email address. So no file was changed for this step and there is no commit of it. What the search did find and what stays: system paths that every Mac has (`/System/Volumes/Data`, `/private/tmp`, `/private/var/folders` without what follows), `~/.pero` as the name of what was checked, and the paths inside the containers (`/e`, `/e2`, `/t`, `/tgt`, and the name of the volume in the mount lines of the probe outputs) |

The 81 result lines against the 79 of integration 1, and 4041 tests against 3982: main brought the two acceptance targets `config_link_premise` (139) and `contracts_run_source_root` (032) and their tests.

### The lines of this task in the check

Word for word, but for the folder of a round, which is a path of this machine and is left out.

```text
platform_walk: case 13 did not run: PERO_TEST_FOREIGN_LINKS names no folder with links of another user
platform_walk: case 14 did not run: PERO_TEST_NOSYMFOLLOW names no folder on a mount with nosymfollow
platform_walk: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round <the temporary folder of the user>/.tmpx8IKgq
platform_walk: case 10 did not check: a walked path that is not UTF-8
platform_walk: case 20: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 47691 moves, 49990 times the mode 0600, the size 2 and the bytes r1, 50010 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 47555 moves, 50098 times Bytes(x), 49902 times Bytes(y)
platform_walk: case 22: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 62164 moves, 50085 times Bytes(r1a), 49915 times Bytes(r2b)
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 79359 moves, 49967 times Bytes(r1a), 50033 times Bytes(r2b), 0 times Changed
platform_walk: case 23: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 85115 moves, 49997 times Bytes(r1a), 50003 times Bytes(r2b), 0 times Changed
platform_walk: case 25: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 79982 moves, 50009 times Bytes(sa), 49991 times Bytes(sb)
platform_walk: case 26: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 22014 moves, 49079 times Bytes(file), 50921 times Bytes(two)
platform_walk: case 27: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 17115 moves, 49975 times Bytes(r1), 50025 times Bytes(r2)
platform_walk: case 28: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 36044 moves, 49979 times an Ok with is_folder() whose path() is <c>/r1/app, 50021 times an Ok with is_folder() whose path() is <c>/r2/app
pero-platform: system macos, version 27.3.1, build 26C91, 12 processors
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 49782 moves, 199987 times the text a, 200013 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 10969 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 48498 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 199077 times the file x, 200923 times the file yy, 0 times no answer, at most 0 in a row
```

No line names an answer outside the list of its case, and nothing was run a second time.

### What follows this commit

1. One push, without force: `git push -u origin HEAD`.
2. The pull request against main, with `gh pr create`.
3. The check `check (ubuntu-latest)` of the pull request, watched to its end.
4. One run of `check-macos` for the pushed branch (V2 of the specification), at most three starts, a new one only when the one before did not run. Its log goes to `target/publish-028/`, and its lines (V3) go to the main session in the report, word for word. They are not in this file: nothing is committed after the push.

### What was not run

- Nothing on Linux locally in this step: no container. The Linux lint ran on the Mac for the target `x86_64-unknown-linux-gnu`; the tests on Linux are those of integration 1 and of the check of the pull request.
- No mount with `nosymfollow`, no second user, no macOS other than 27.3.1.
- The `pero` binary was never started by hand.

### Said plainly

- The cargo commands of steps 3 and 5 were given as `cd <worktree> && cargo …`, as the role file asks, so each of those two calls joined two commands. The check was started by the path of its script, which changes into the worktree itself.
- Three calls of this step that read `check.log` used `awk` or `grep` on the file. None wrote anything.

### Leftovers

Nothing in the source tree. In the worktree, not tracked by git and removable only with `rm`: `target/publish-028/` (`case67.log`, `check.log`, `clippy-linux.log`, `branch.diff`, and after the push the body of the pull request and the log of the macOS run). The build output under `target/` is the worktree's own and goes with `cargo clean`. No container, no volume, no image was made or used.

## Development 2

Development, iteration 2. The task was published at `5dbc296` (pull request 59), and the one run of `check-macos` on that head, run 53032967790, ran on macOS 26 and failed in the unit tests of `pero-platform`. By V4 and V5 of the specification that is no merge and a finding, P1. This section closes it within the approved specification. Neither `spec.md`, nor `test-cases.md`, nor a frozen acceptance test, nor a line of product code was changed: the change is in the unit tests of `crates/pero-platform/src/sys/mod.rs` and `crates/pero-platform/src/walk.rs`.

### The lines of the macOS run (V3)

From the log of run 53032967790, job `check (macos-latest)`, step `Build, formatting, linter and tests`, word for word, without the prefix of the job and the time of each line, and without the folder of a round, which is a path of the runner.

The system, as the target `platform_walk` and as the unit cases wrote it:

```text
platform_walk: the system: macos, version 26.7.3, build 25G342; processors 3; the folder of a round <the temporary folder of the runner>/.tmpM8Mxcc
pero-platform: system macos, version 26.7.3, build 25G342, 3 processors
```

The four result lines of the unit cases 85 to 88:

```text
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 34035 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 58239 moves, 179552 times the text a, 180445 times the text b; no answer: 0 times the open, 0 times the handle about itself, 40003 times the text, 0 times the flags, at most 14 holds in a row
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 20000 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 62016 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row; the open: 200301 times the file x, 199699 times the file yy, 0 times no answer, at most 0 in a row
```

The two `test result` lines, of the unit tests of `pero-platform` and of `platform_walk`:

```text
test result: FAILED. 112 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.65s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 124.16s
```

The lines of `platform_walk`:

```text
platform_walk: case 13 did not run: PERO_TEST_FOREIGN_LINKS names no folder with links of another user
platform_walk: case 14 did not run: PERO_TEST_NOSYMFOLLOW names no folder on a mount with nosymfollow
platform_walk: case 10 did not check: a walked path that is not UTF-8
platform_walk: case 20: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 82658 moves, 49539 times the mode 0600, the size 2 and the bytes r1, 50461 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 81962 moves, 49580 times Bytes(x), 50420 times Bytes(y)
platform_walk: case 22: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 97909 moves, 49858 times Bytes(r1a), 50142 times Bytes(r2b)
platform_walk: case 23: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 133978 moves, 49681 times Bytes(r1a), 49935 times Bytes(r2b), 384 times Changed
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 142702 moves, 49986 times Bytes(r1a), 50014 times Bytes(r2b), 0 times Changed
platform_walk: case 25: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 124657 moves, 50064 times Bytes(sa), 49936 times Bytes(sb)
platform_walk: case 26: 5 of 5 rounds passed; the numbers of the reader: 105236 calls returned, 17029 moves, 53690 times Bytes(file), 51546 times Bytes(two)
platform_walk: case 27: 5 of 5 rounds passed; the numbers of the reader: 130580 calls returned, 11307 moves, 65235 times Bytes(r1), 65345 times Bytes(r2)
platform_walk: case 28: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 70166 moves, 50283 times an Ok with is_folder() whose path() is <c>/r1/app, 49717 times an Ok with is_folder() whose path() is <c>/r2/app
```

The lines that name the answer, of the one failed unit test:

```text
test sys::tests::case_53_a_hold_gives_what_the_handle_says_and_a_held_number_does_not_come_back ... FAILED
thread 'sys::tests::case_53_a_hold_gives_what_the_handle_says_and_a_held_number_does_not_come_back' (42657) panicked at crates/pero-platform/src/sys/mod.rs:854:42:
called `Result::unwrap()` on an `Err` value: Os { code: 22, kind: InvalidInput, message: "Invalid argument" }
```

The targets that failed, as Cargo printed them at the end:

```text
error: 2 targets failed:
    `-p pero-acceptance --test platform_open`
    `-p pero-platform --lib`
```

`platform_open` failed in `links::case_15_a_link_to_a_regular_file_is_followed_or_refused` (`test result: FAILED. 30 passed; 1 failed`). That is `open_regular`, merged code of another task, and by V4 no part of the condition of this one; it was not touched.

### The finding, and what the failure is

The failure is a unit test that asked more than the specification states. It is not a fault of the product code, and it does not show a statement of the specification to be false.

- Line 854 was the last line of unit case 53: after the name of the kept link had got 1 000 new links, the test asked the kept handle for its text a second time and unwrapped the answer. The row of case 53 in `test-cases.md` asks no such thing: it ends with "each of the 1 000 later holds gives the text `y`, and none has the device and file number of the kept hold", and all of that passed on macOS 26 (the panic is behind the loop).
- The specification says what that second question may answer. D18: "a handle on a link whose name has gone to another may refuse its text for as long as it is held", and `InvalidInput` is no answer, whichever question it comes from. S3: the handle gives the text of its own link, or gives no answer. The row of case 87: the kept handle gives "the text `first` or no answer (`InvalidInput`), which is counted and fails nothing: the walk asks a handle for its text once, at the hold".
- Premise 3 of the same run counted exactly this and passed: 20 000 times of 20 000 no answer for the text of the held link, 0 new links with the held number, 0 changes of the held link. So on macOS 26 the text of a handle is not given at all once the name of its link went to another link, while the handle still answers about itself with its own number. The assertion of line 854 was written on macOS 27 and on Linux, where the handle gives its text for as long as it is held.

### Every place of the product code that asks a handle for the text of a link

There is one: `hold_link` in `src/sys/mod.rs`, which calls `link_text` once on the handle that it has just opened (`freadlink` on macOS, `readlinkat` with an empty path on Linux). No other product code calls `link_text`: the two other calls are in the unit cases 53 and 87. The walk has no way to ask a kept handle anything: the trait `Ask` has no question that takes a handle, and a record keeps the handle in a field that is never read (`_handle`), only to keep the file number.

What it does when the text of a handle whose name was replaced is `InvalidInput` every time:

| Where | What happens | The answer of the call |
| --- | --- | --- |
| A hold, and the name is replaced between its open and its question for the text | `Hold::Nothing(NoAnswer::Text)`, the handle is closed, and the walk opens the entry again by its name (L1): the new hold has the link that the name holds now, and that link gives its text unless it is replaced in the same window again | The file behind the link that the name holds at the hold that gave a text: the old or the new target of H2, whole. Never a third file: a text is only ever taken together with the number and the owner of the same handle, in one hold |
| The same, sixteen holds in a row | The attempt is out of date; the second attempt starts with no record and makes at most sixteen holds again | `Changed`, when the second attempt loses sixteen in a row too; otherwise the file of the second attempt. At most 32 holds of one step in a call (N2): nothing loops |
| A record that is used again (a link crossed twice, L3, L4, L6, L9), after its name was replaced | The kept handle is not asked. The text of the record answers | The old target, as H2 allows; one hold of that link in the attempt |
| A link at rest whose handle never gives a text (G1, 12) | Sixteen holds in each attempt | `Changed` |

So on a system that never gives the text of a held link after its name was replaced, the walk still gives the old file, the new file or `Changed`, and it cannot loop or give a third file. What changes there is how often a hold has to be made again: on macOS 26 one hold in ten under the swapper of premise 2 (40 003 of 400 000).

### What was changed, and why

Tests only, in the crate of the task.

- `src/sys/mod.rs`, unit case 53. The last assertion now asks what the specification states: the kept handle, asked about itself, has the device and the file number that the hold took; the text that the hold took is `x`; and the handle, asked for its text again, gives `x` or no answer, never another text and never another error. Everything that the row of case 53 lists is asserted as before.
- `src/sys/mod.rs`, a new test `a_text_that_does_not_come_is_not_asked_of_the_same_handle_again`: through the stand-in of case 57 for the call of the system (`grown_text` with a built call), an answer `EINVAL` is asked once, comes back as the kind `InvalidInput`, and is "no answer"; `ENOENT` is not.
- `src/walk.rs`, a new test `a_handle_that_gives_no_text_after_its_name_was_replaced_is_never_asked_again`, through the double of the walk (`Double`), on a real tree, on every system. Its double makes a hold go as it goes on macOS 26 under a swapper: the link is really opened, the name gets a new link by a rename, and the hold gives nothing. (a) Once: the call gives the file behind the new link, with two holds, one question about the entry, one attempt, and the decoy never asked. (b) Fifteen times in a row: the same, with sixteen holds. (c) Every time: `Changed` from `open_with` and from `walk_with`, with 32 holds, two attempts, nothing opened and no handle left. (d) A link crossed twice and replaced after its one hold: the old file, whole, from the text of the record, with one hold.

No product code was changed, because none contradicts the specification: the hold asks its handle for the text once, takes `InvalidInput` as "gave nothing", and the walk opens the entry again by its name, which is L1 and D18 as written.

### "At most 14 holds in a row" against the bound of 16

A fact for the reviewer and the main session. The bound was not changed.

- Premise 2 failed nothing in that run: S6 ("no question, no hold and no open gives no answer sixteen times in a row") held, and by the table of V5 the run is the second row for this premise (counts of no answer, carried by the loop of L1).
- It held by a margin of two. 14 holds in a row gave nothing, in one run of 400 000 holds with 40 003 without an answer. If each hold lost its text independently with one chance in ten, 14 in a row would not be seen in any run. So the losses come in bursts: the reader and the swapper fall into step for a while, on a runner with 3 processors. Nothing in the run says how long such a burst can get, and a longer run, or a busier runner, can reach 16.
- What 16 means, by the specification as it is. For the unit case 86: it fails with "sixteen holds in a row gave nothing", which is the fourth row of V5: no merge, a finding P1 against D18 and the bound, never rerun. For the walk: an attempt that loses sixteen holds in a row is out of date; a call answers `Changed` only when its second attempt loses sixteen in a row as well, and then H2 ("it does not answer `Changed`") and T5 (the swap cases 20 to 22, 25 and 28 allow no refusal) do not hold on that system. In the run at hand those five cases returned 500 000 calls with no `Changed`.
- So the next run on macOS 26 can be red in unit case 86 by the bound alone, with the walk and this change as they are. Whether 16 is the right bound for a system that answers so is a question of D18, W6, L1 and S6, and belongs to the designer. It is not needed to close this finding.

### What the change rests on, and what the next run can show

Nothing here was run on macOS 26: the Mac of the loop is macOS 27.3.1, where a held handle gives its text every time, and the container is Linux.

- The change rests on three lines of the run above: the panic at line 854 with `InvalidInput`; premise 3 with 20 000 of 20 000; and that the loop of case 53 in front of line 854 passed, so that the 1 000 new holds gave `y` and none had the held number. And on reading the product code for callers of `link_text`.
- The next run of `check-macos` on the branch shows the finding closed when it prints, on macOS 26: `test sys::tests::case_53_a_hold_gives_what_the_handle_says_and_a_held_number_does_not_come_back ... ok`; the two new tests `... ok`; `test result: ok. 115 passed; 0 failed` for the unit tests of `pero-platform`; `test result: ok. 24 passed; 0 failed` for `platform_walk`; and the four premise lines with `4 of 4 rounds passed` where they have rounds. `-p pero-platform --lib` must not be in the list of failed targets. `platform_open` may be there: it is task 035.
- What it cannot show: that sixteen in a row never comes on that system (one run is 400 000 holds); that the kept handle of case 53 refuses for the reason that D18 reads into it; anything about a macOS before 26; and, if the label `macos-latest` has moved, anything about macOS 26 at all. The new tests of the walk do not show what macOS 26 does: they show what the walk does when a system answers so.

### What was run

On the Mac of the loop (macOS 27.3.1, build 26C91, 12 processors, APFS), in the worktree. The outputs are in `target/dev2-028/`, which git does not track.

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out` |
| `cargo test -p pero-platform --lib -- --nocapture --test-threads 4`, three times | Each `test result: ok. 115 passed; 0 failed; 0 ignored` (113 before, and the two new tests). Every premise line: 4 of 4 rounds, every count of no answer 0, premise 3 with 0 times no answer for its text |
| `cargo test -p pero-acceptance --test platform_walk -- --nocapture`, three times | Each `test result: ok. 24 passed; 0 failed; 0 ignored`. Every swap case 5 of 5 rounds. `Changed` only in case 23, twice in one of the three runs, which the case allows. Cases 13 and 14 did not run, with their lines |
| `scripts/check.sh`, once, whole | Exit code 0, `==> all checks passed`. 81 lines that start with `test result: `, 4043 passed, 0 failed, 0 ignored. The unit tests of `pero-platform`: `test result: ok. 115 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.99s`. `platform_walk`: `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 81.45s`, every swap case 5 of 5 rounds, 0 times `Changed` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0, no line that starts with `warning` or `error` |
| On Linux, in a container (below), on ext4: `cargo test -p pero-platform --lib --locked --offline -- --nocapture` | `pero-platform: system linux, version 7.0.12-linuxkit, build -, 12 processors`. `test result: ok. 112 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.65s`, with case 53 and the two new tests `ok`. Premise 1: 4 of 4 rounds, 1000000 calls, 65550 moves; premise 2: 4 of 4 rounds, 400000 holds, 261487 moves; premise 3: 20000 replacements; premise 4: 4 of 4 rounds, 400000 calls, 58337 moves; every count of no answer 0 |
| The same, `cargo test -p pero-acceptance --test platform_walk --locked --offline -- --nocapture` | `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 38.63s`. The swap cases 20, 21, 22, 25, 26, 27 and 28 each 20 of 20 rounds with 400000 calls, two answers each and no refusal. Cases 9, 11, 13, 14, 23 and 24 did not run, each with its line |

The container: one `docker run --rm` of `ubuntu:26.04` under the name `pero-linux-dev2-028`, without privileges and on the default network, with a time limit inside: the volume `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e`, `pero-linux-target-137` at `/tgt`, `--tmpfs /t:exec,mode=1777`, the worktree read-only at `/src`. The root of the container installed the compiler tools and made the user `pero`; the build and the tests ran as that user, into `/tgt/u028/t`, with the temporary folders of the tests in `/e/dev2-028`. The build folder was emptied with `cargo clean` before and after (`Removed 1514 files, 1.0GiB total`).

No line named an answer outside the list of its case, and nothing was run again to make it pass.

### What was not run

- macOS 26, and every macOS but 27.3.1.
- No fault was seeded for the new tests: that the new form of case 53 fails for another text, and that the new test of the walk fails for a walk that reads "no link" from a hold without a text, is read from the code and not shown by a run.
- A mount with `nosymfollow`, a second user, the check on GitHub. Nothing was pushed, and no workflow was started, rerun or cancelled.
- The `pero` binary was never started by hand.

### Said plainly

- The first call of this session, the run of case 67, joined `cd`, the test and two commands that showed its result with `&&` and `;`, and wrote its log to `target/dev2-028-case67.log`, outside the scratch folder of this session. Every later call was one command.
- One call summed the result lines of `check.log` with `awk`. It wrote nothing.
- The Linux lint and the container run were started in one message, so they ran at the same time for a moment.
- `df -h /System/Volumes/Data`: 56 GiB free before the whole check and before the container run.
- `ls -d ~/.pero` at the start and at the end: it does not exist.

### Leftovers

Nothing in the source tree. Not tracked by git, and removable only with `rm` or a command of the container tool:

- In the worktree: `target/dev2-028/` (the logs of the runs and `linux/` with the two scripts of the container) and `target/dev2-028-case67.log`.
- On the volume `pero-linux-ext4`: the empty folder `dev2-028`.
- On the volume `pero-linux-target-137`: the folder `u028/t`, emptied by `cargo clean`.
- No container, no new volume, no new image.

## Publish 2

Publish, attempt 2: the second push of this task. No code and no test was changed. This section is the last commit before the push; what happens after it (the push, the check on Linux, the run of `check-macos`) is in the report of the publish session to the main session and not in this file, because nothing is committed after the push.

### What is pushed, and why

The pull request 59 is open with the pushed head `5dbc296`. The one run of `check-macos` on that head, run 53032967790, ran on macOS 26.7.3 and failed in unit case 53 of `pero-platform` (the section "Development 2"). By V4 and V5 of the specification that was no merge. "A fix after the push is a new commit and one more push without force" (`CLAUDE.md`, "Push once per task"). The push adds to `5dbc296`, which stays an ancestor of the head, so nothing pushed is rewritten:

| Commit | What |
| --- | --- |
| `b530a5c` | Development 2: unit tests only, in `crates/pero-platform/src/sys/mod.rs` and `crates/pero-platform/src/walk.rs` |
| `c6a1cd3` | Code review 2, approved |
| `b1a320e` | The merge of main `5390cdd` (030-contracts-reload-open-points), made by the integration tester |
| `977796b` | Integration 2, approved |
| This commit | This section |

### Steps and results, before the push

On the Mac of the loop, in the worktree. The outputs are in `target/publish2-028/` of the worktree, which git does not track.

| Step | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero`; `df -h /System/Volumes/Data` | No such folder. 103 GiB free |
| 2 | `git fetch origin`; `git rev-parse origin/main HEAD origin/task/028-platform-link-walk` | Main is still `5390cdd`, which the branch holds by the merge `b1a320e`. The head was `977796b`, the pushed head `5dbc296`, the branch 5 commits ahead of it and none behind. Nothing to merge |
| 3 | `git diff --exit-code eaad36b66cd6225a7aefaca0b6dea804bc50e8aa HEAD -- tests/acceptance/tests/platform_walk/` | Exit code 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` names the ten added files of `tests/acceptance/tests/platform_walk/` and nothing else |
| 4 | `git diff origin/main...HEAD`, written to `branch.diff` (16398 lines) and searched | No added line holds a home folder, a path of the worktree or of the checkout, a temporary folder of a user of this machine, a user or account name, or an email address. No file was changed for this step and there is no commit of it |

### What follows this commit

1. One push, without force: `git push origin HEAD`. The pull request 59 takes the new head by itself; no second pull request is opened.
2. The check `check (ubuntu-latest)` on the new head, watched to its end.
3. One run of `check-macos` for the pushed branch (V2 of the specification), at most three starts, a new one only when the one before did not run. Its log goes to `target/publish2-028/`, and its lines (V3; point 5 of `code-review-2.md` says what they must be for V4) go to the main session in the report, word for word. They are not in this file: nothing is committed after the push.

### What was not run

- `scripts/check.sh`, case 67 alone and the Linux lint were not run in this step: main has not moved, and integration 2 ran all three on the merge `b1a320e`. The head `977796b` is that tree plus `integration-2.md`, and this commit adds this section only.
- Nothing on Linux locally: no container. No macOS other than that of the loop, no mount with `nosymfollow`, no second user.
- The `pero` binary was never started by hand.

### Said plainly

- Two calls of this step searched or counted `branch.diff` with `grep`, and one listed the headings of this file with `grep`. None wrote anything.
- No command was refused before this commit.

### Leftovers

Nothing in the source tree. In the worktree, not tracked by git and removable only with `rm`: `target/publish2-028/` (`branch.diff`, and after the push the log of the macOS run). No container, no volume, no image was made or used.
