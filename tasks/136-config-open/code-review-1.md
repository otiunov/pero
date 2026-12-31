Verdict: approved

# Code review 1 of 136-config-open

Reviewed: the local diff `origin/main...HEAD` of the branch `task/136-config-open` at `7bfa27d` (main `a3b1d79`, merged as `2737d3c`). I changed no tracked file; every seeded fault was restored with `git checkout -- <file>` and `git status --porcelain` was empty before the next one and at the end.

In short. No P0, no P1 and no P2. The code does what X1 to X14, S1 to S7 and Y1 to Y3 say, statement by statement. On Linux, ext4, the branch gave only the old file or the new one in 100 000 000 calls of a probe of my own and in 8 runs of `config_open`, where main's code gave 522 102 wrong answers in 44 000 000 calls of the same probe. With a real link of a second user the walk refuses what the system refuses, on 13 of 13 paths. Of 23 seeded faults, 22 fail a test on macOS and one survives there; that one fails two acceptance cases on Linux. Six P3 findings for the backlog.

## Findings

No P0, P1 or P2 finding.

**1. P3. No test that runs on every system holds the second attempt for a `NotFound` that the look or the open meets.**
`crates/pero-config/src/links.rs:388` (`links: walked.links` in `attempt`); the tests at `links.rs:800` (case 43) and `links.rs:1222`. Specification X8 (“or it ended with an error of the kind `NotFound` after its walk had read at least one link”), G4; `notes.md`, “Development 1”, “Point 1”.
With `links: 0` in the arm of a walk that reached its end, all 99 unit tests pass on both systems and `config_open` passes on macOS (31 of 31). On Linux, ext4, the cases 32 and 37 fail at once (call 3 465 and call 814 of the first round, `NotFound`; 0 of 20 rounds). The test at line 1222 moves the target right after the link was read, so its `NotFound` comes inside the walk; case 43 drives `twice` with built attempts. The note of the developer that this test holds X8 (b) “for certain on every system” is true for the walk and not for the look and the open, which are the last part of the window of G4. One more part of that test closes it: the hook after the question for the last part (`<c>/r1/f`) replaces the link and moves `r1` away, and the read must give `two`.

**2. P3. No test tells the owner of the opened file from the owner of what the path names.**
`crates/pero-config/src/secrets.rs:231-239`; `tests/acceptance/tests/config_open/swapped.rs` (the cases 30, 33 and 34 alternate modes and kinds, never owners). Specification S2, G1, D8; T5, second point; test cases 50 and 64.
With the owner taken from `std::fs::metadata(file)` no unit test fails, and the acceptance cases fail only by the error of that extra question: case 7 on macOS (the system refuses 40 links), the cases 20 and 32 on Linux (`NotFound` while the link moves). With that error dropped nothing that runs would notice, because every file of every test has one owner but `/bin/sh`. What holds it today is the search of case 64 and the reading of case 50. A swap case whose link leads in turn to a file of the user and to `/bin/sh` would hold it by a run. For the designer; the tests are frozen.

**3. P3. The row of T6 “No second attempt after `NotFound` | 32, 37 | both” does not hold on macOS.**
`tasks/136-config-open/spec.md:290`; `notes.md`, “For the designer”, point 1.
With the real code and that fault (`twice` never tries again after `NotFound`), `config_open` passes on macOS, 31 of 31; on Linux the cases 32 and 37 fail. The unit tests catch the fault on every system (case 43 and the test at `links.rs:1222`), so the statement is guarded; the row should say Linux.

**4. P3. The walk keeps the text of a forty-first link for a moment.**
`crates/pero-config/src/links.rs:292` against `links.rs:328-334`. Specification X12 (“at most 40 texts are kept”), section 11 (“the kept texts of at most 40 links”).
The text is pushed before the count is compared with the bound, so a walk that ends with the error of X9 holds 41. Nothing can be observed of it, and the memory of a read stays bounded.

**5. P3. The comment of the field `source` says “The error of the system” where four causes are built by the crate.**
`crates/pero-config/src/error.rs:441`, `crates/pero-config/src/sources.rs:157`. Specification W5 (“That of the two `Read` variants names the questions about the path and the two built errors”).
The comments of the two variants name the built causes; the comments of their fields still say that the cause is of the system.

**6. P3. `docs/open-questions.md:954`: the line “Added by development 1 of 136:” follows a list item without an empty line,** so it is rendered as a part of the entry above it. `CLAUDE.md`, “Source of truth”. That the file is changed at all is by the instruction of the main session and is no finding.

## What was asked in particular

### 1. Can a read give a third file, or the content of a file that the rules refuse?

Not within what the specification promises. I read `links.rs` (lines 1 to 413) against X1 to X14:

- *The key of a kept text* is the bytes of the walked path with the part added (`links.rs:283-287`, `292`), as X12 says. A key that is the last name alone fails `two_links_of_one_name_in_two_folders_have_a_text_each` on both systems.
- *`..` and the folder mark* ask `read_link` for the walked path followed by `/.`, end the walk with every error but `InvalidInput`, and take the last name of the walked path away, never of the text (`links.rs:267-281`; X4). At the root nothing is asked.
- *The bound*: the count goes up for a text that is read and for one that is used again, and the forty-first ends the walk with the built text (`links.rs:328-334`; X9). No loop or recursion is left without it: every round of the loop takes a part away, and parts are added only together with a count.
- *The order of X3*: X13, the count, the bound, the empty text, the root for a text that starts with `/`, the parts in front (`links.rs:312-346`).
- *X13* asks the walked path, which is the folder that holds the link, and the link only in a folder with both bits; a kept text is asked as a fresh one; the user is read only there (`links.rs:312-327`). *X14*: `links.rs:299-307`.
- *The look and the open* take the walked path and nothing else (`links.rs:387`); the open is `open_regular(…, LastLink::Refuse)` (`links.rs:366`); a link at either is “out of date” (`links.rs:358`, `368-371`).
- *The second attempt* calls `walk` anew, and what is kept is a local of `walk` (`links.rs:260`), so it starts with nothing. There is no third (`links.rs:399-413`).
- *The secrets read* takes the owner and the mode from the opened file and reads from that same file (`secrets.rs:230-254`); the workflow read takes the size and the bytes from it (`sources.rs:289-298`). The path as given reaches no call but the walk.

The one way to a third file that I met is the third limit of section 14, which G3 excludes and design review 2 ruled P3 (its finding 1): one link that the path reaches under two walked paths. With the code as built, on APFS, with the second crossing spelled `CUR` where the link is `cur`: a third file as `Ok` in 22 160 of 200 000 calls (8 661 of 200 000 with a paced swapper), and 0 of 200 000 with the same layout spelled `cur`. The code is as specified there, so it is no finding against this change; it stays with 028. The other two limits that can give a third file (a folder that gives way to a link which is replaced again; two different links that are both replaced within one read) follow from the specification as written and were not run.

### 2. The fault on Linux

Container `ubuntu:26.04`, kernel 7.0.12-linuxkit on arm64, 12 processors, rustc 1.101.0, the user `pero` (1001), temporary folder on the ext4 volume. The probe is a program of my own that calls only the public `pero_config` (`scan_space`, `WorkflowFile::read`): one thread replaces a link by a rename as fast as it can, one reads. Layouts: the link above the file with a regular file as the decoy (`once`); the link as the last part (`last`), also in a folder of the mode `1777` (`sticky`); the path crossing the link twice in eight spellings of the second crossing (`../../../../cur/…`, with `//` and `/./`, through `pad/..`, through a link to `.`, absolute, through an absolute link to the folder, through a link to `../..`, and with the given path spelled `/./cur//`); the old target moved away at once (`gone`). Relative and absolute link texts.

| Code | File system | Calls | Wrong answers |
| --- | --- | --- | --- |
| main (control) | ext4 | 44 000 000 | 522 102 |
| main (control) | tmpfs | 4 000 000 | 47 742 |
| the branch | ext4 | 100 000 000 | 0 |
| the branch | tmpfs | 12 000 000 | 0 |

Main's wrong answers, by layout: `once`, 12 000 000 calls: 66 times the decoy as `Ok` and 7 times `NotFound`; `last` and `sticky`, 10 000 000 calls: 106 times `NotAFile`; `gone`, 2 000 000 calls: 5 times `NotFound`; the path that crosses the link twice, 20 000 000 calls: 521 918 times a third file as `Ok`. On tmpfs main was wrong only where the path crosses the link twice, which is no fault of a system (T6, M29). The branch gave only `one` and `two` in every line.

`config_open` on ext4, clean branch: 8 runs, each `31 passed`, each with the line of the system (`type ext4`, `processors 12`) and 13 lines `20 of 20 rounds passed`, in 66 to 71 seconds; no line `did not run` or `did not check`. That is 6 400 000 calls of the swap cases in a run.

*X13 with a real link of a second user* (reader 1001, links of the user 1002, folders of the mode `1777` of the user 0 on tmpfs and on ext4, `fs.protected_symlinks` 1): 13 secrets paths, read through `EnvFileSecrets` of the branch and with `cat` as the same user. The link as the last part, also with a `/` behind it, also behind a link of the reader, also as a kept text that was first crossed as a folder above, also in a sticky folder of the reader: refused by both, the branch with the text of section 4 and the walked path of the link. The link as a folder above, a link of the reader, a link of the owner of the folder, a folder of the mode `0777` without the sticky bit, a sticky folder of the link's owner: read by both. The path with `/.` behind the link: refused by both, with another kind (the corner that G2 (3) names). The branch agreed with the system on all 13.

### 3. Seeded faults

One at a time, in the real code, against the 99 unit tests of the crate and the frozen `config_open`. “-” is no failure. All 23 ran on macOS; the five rows with a Linux column ran there too (ext4, one run of `config_open` each).

| Fault | Unit tests that fail | `config_open`, macOS | `config_open`, Linux |
| --- | --- | --- | --- |
| No kept texts (the walk of design 1) | `one_walk_has_one_text_for_one_link`, `a_link_of_another_user_at_the_last_part_…` | 20, 21 | |
| The key is the last name alone | `two_links_of_one_name_in_two_folders_have_a_text_each` and 10 more on macOS; that test and `a_file_of_another_owner_is_refused_before_its_mode` on Linux | 25 of 31 | 2, 3, 14, 16 |
| No second attempt after `NotFound` | case 43, `a_target_that_is_removed_after_its_link_was_read_is_walked_again` | - | 32, 37 |
| **The count of links is lost when the walk reaches its end** | **-** | **-** | 32, 37 |
| X13 is never asked | `a_link_of_another_user_at_the_last_part_…`, `an_own_link_in_a_shared_folder_is_followed` | - | |
| X13 asks the folder above the folder of the link | the same two | - | |
| X13 is asked for every link | the same two | - | |
| X13 is not asked for a kept text | `a_link_of_another_user_at_the_last_part_…` | - | |
| X13 does not know the owner of the folder | that test and `a_link_of_another_user_is_not_followed_in_a_shared_folder_only` | - | |
| X13 does not end as out of date for an entry that is no link any more | `a_link_of_another_user_at_the_last_part_…` | - | |
| No owner check | `a_file_of_another_owner_is_refused_before_its_mode` | 2, 3 | |
| The owner of the path, with the error of that question returned | - | 7 | 20, 32 |
| No mode check | `the_three_bits_above_the_nine_…`, `a_file_is_refused_by_its_kind_then_its_mode_…` | 5, 22, 30, 33 | |
| The mode of the path | - | 7, 22, 30, 33 | |
| `LastLink::Follow` at the open | case 49 | - | |
| No look | - | 8, 15 | |
| The look takes a link for no file | case 49, `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again` | 22, 23 | |
| The open step takes a link for no file | case 49 | 22, 23 | |
| No second attempt after out of date | case 43, `a_link_that_takes_the_place_…` | 22, 23 | |
| The bound is 41 | `forty_links_are_walked_and_forty_one_are_not` | 7, 12 | |
| No question of X4 | case 41 | 6, 13, 18 | |
| No X14 | `a_link_that_may_not_be_read_is_named_and_a_closed_folder_is_not` | 17 | |
| A look with links followed in front, its error dropped | case 41 | 18 | 18, 23, 30, 31, 36 |

Read from it:

- *The walk of design 1 and the key by the last name* are caught on every system, by unit tests and by fixed and swap cases (findings 1 and 5 of design review 2).
- *X8 (b)*: the unit tests hold it on every system for a `NotFound` inside the walk. For one at the look or at the open nothing holds it on macOS (finding 1 above).
- *X13*: every faulty wiring that I seeded fails the unit test that stages a folder of the mode `0o1777` of the user 0 with links of the user 1002. No acceptance case can see any of them, as T9 says.
- *The owner and the mode*: skipped, both are caught on every system. Taken from the path, the mode is caught by the swap cases and the owner only by accident (finding 2 above).
- *`Follow` at the open* now fails a test (case 49 calls the open step on a link), which T5 said no test tells.
- *No look* is caught by the two pipe cases alone, on every system and for certain.
- Not seeded, because the test program would not end and I may stop no process: a kept text that is not counted. Case 42 expects the error of X9 from a loop of two links, and case 48 the number 3 for a walk that uses one text again.

### 4. The ten open points

The five of the acceptance test author (`notes.md`, “For the designer”):

| Point | State |
| --- | --- |
| 1. T6, “No second attempt after `NotFound`”, on macOS | Confirmed with the real code: the cases 32 and 37 do not catch it on macOS and do on Linux. The unit tests guard the walk on every system; the look and the open are finding 1. The row is finding 3. Keep both on the backlog |
| 2. `hard` and `pipe` do not say that they make the folders above | A wording of the conventions; the helpers make them and nothing in the code depends on it. Close |
| 3. The cases 4, 6 and 18 for a user of another id whom a mode does not stop | Not touched by the code. No run of mine was such a user. Keep as a wording point of the test cases |
| 4. What the tests add to the conventions | Stated in the support of the target; nothing to settle in the code. Close |
| 5. The text of X8 is expected by no case of kind A | Held through `open_with` by `a_link_that_takes_the_place_of_the_file_after_the_walk_is_walked_again` (`links.rs:1264`), with its text and two questions, beside the cases 43 and 46. Close |

The five P3 of design review 2:

| Finding | State |
| --- | --- |
| 1. One link under two walked paths | Not settled, and not asked of this task. The code as built: 22 160 of 200 000 calls a third file on APFS in that layout. Keep, for 028 |
| 2. `nosymfollow` | Not honoured, as D21 says; not run. Keep, for 028 and 138 and their texts |
| 3. No test holds the wiring of X13 | Settled: the unit test at `links.rs:967` fails under six faulty wirings, and a real second user on Linux agrees with the system. Close |
| 4. X3 against X8 when a question of X13 fails with `NotFound` | Settled as an assumption in `docs/open-questions.md`, and the unit test pins the number 0 for the refusal of a first link. One sentence in X8 is still the designer's. Close for the code |
| 5. A key that is the last name alone | Settled: `two_links_of_one_name_in_two_folders_have_a_text_each` fails under that fault on both systems. Close |

### 5. The amendments

`f6a4948` changes ten files and nothing else: `spec.md` and `test-cases.md` of 132, 133, 134, 135 and 026. `git apply --unidiff-zero --check -R tasks/136-config-open/amendments.diff` succeeds. A script of mine took every “Old” and “New” text of the sections 7 and 8 of the specification and checked that main's file with exactly those changes is the file of the branch: 58 changes (35 of section 7, 23 of section 8), no difference.

### 6. Code rules

- Above the test modules of `links.rs`, `secrets.rs`, `sources.rs` and in `error.rs`: no `unwrap`, `expect` or `panic` (only `unwrap_or_default` and `unwrap_or`), no `unsafe`, no printing, no clock, no environment, no current directory. No file below `crates/pero-config/src` holds `unsafe_code`, `target_os` or `libc` (W3). The searches of W4 print nothing.
- The errors: `ForeignOwner` stands after `NotAFile` and in front of `OpenToOthers`, with the text and the fields of section 4 and no source; the four built causes have the kinds and the texts of the table; messages start in lower case and have no full stop. No `match` outside the crate lists the variants of `SecretsError`.
- *No secret value:* the new `Debug` derives (`Refused`, `Stop`, `Stopped`, `Walked`, `About`, `Kind`, `Part`) hold paths, kinds, modes, owners and errors of the system. The built errors hold the walked path of one link and a user id. Nothing of the bytes of a file reaches an error that this change adds, and nothing is logged.
- *Dependencies:* one line in the manifest of the crate and one in `Cargo.lock`; `cargo tree -p pero-config --edges normal --depth 1` names `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror` and `toml`.
- *Cost.* One `WorkflowFile::read` with nothing moved, 2 000 000 calls each, a path of nine parts: on Linux, ext4, 5.2 µs with the link above the file, 6.5 µs with the link as the last part and 7.1 µs with that link in a sticky folder, against 1.7 µs of main; on tmpfs 4.8 against 1.6 µs. On macOS, with a path of 17 parts and 200 000 calls a run, about 31 to 40 µs against about 19 to 24 µs; the Mac was loaded by other sessions, and single runs of either code went up to 60 µs. That is the order that section 11 gives. A read holds at most 41 kept texts with their walked paths (finding 4) and one descriptor, and keeps nothing.
- The new unit tests work in temporary folders, name `/bin/sh` and `/dev/null` outside them and change neither, start `mkfifo` and nothing else, and wait for nothing.

### 7. The other frozen targets

Unchanged: `git diff --exit-code 2747507 HEAD -- tests/acceptance/tests/config_open/` is empty, and the branch changes nothing else under `tests/acceptance/`. They pass on both systems: `config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_access` 42, `config_sources` 60, `platform_open` 30; on macOS inside `scripts/check.sh`, on Linux each alone with the temporary folder on ext4.

## What I ran

- *macOS* (Darwin 27.3 on arm64, an ordinary user): `scripts/check.sh` on the clean branch: `all checks passed`, 3 378 tests in 68 lines, `config_open` with 13 lines `2 of 2 rounds passed`. The 23 seeded faults, each against the unit tests and `config_open`. The probe: 2 400 000 calls of the branch in 12 layouts, 0 wrong; main as the control, 15 525 times a third file in 1 600 000 calls of the eight layouts that cross the link twice, and nothing wrong in the other four; and the layout of the third limit (above). The checks of the cases 54, 55, 60, 64 and 65.
- *Linux* (three containers `pero-linux-136c-1` to `-3`, one at a time, each `--rm` with a time limit): the unit tests of the crate, 99 passed on ext4 (twice) and on tmpfs; `config_open` 8 times on ext4; the six other frozen targets; the probe, the control and X13 with a second user (above); five seeded faults; the cost of a read.

## What I did not run

- Nothing as the user 0. X13 with `fs.protected_symlinks` at 0, and on macOS with a second user.
- `scripts/check.sh` as a whole on Linux, and the linter for a Linux target. The pull request check is the first such run.
- The cases 62 and 63 in full (20 runs on the Mac, 10 on Linux): they are the integration tester's. I made 1 clean run on the Mac and 8 on Linux.
- 18 of the 23 seeded faults on Linux. No fault was seeded in `sources.rs`; its `read` was read (Y1 to Y3).
- xfs, btrfs, overlayfs, a network file system, a mount with `nosymfollow`.
- Two different links of one path that are both replaced within one read, and a folder that gives way to a link (the first two limits of section 14).

## Leftovers

- `target/cr1-136/` in the task worktree, ignored by git, 208 MB: the scripts and logs of every run, the probe, the fault driver with one folder for each fault, two extractions of main's `crates/pero-config` for the control (`linux/pm/`, `mac/pm/`), and 205 MB of build output of the probe (`mac/tgt-b`, `mac/tgt-m`). I ran no `cargo clean`.
- The Docker volume `pero-linux-target-136` holds one more folder, `cr1-136`: the build output of this review on Linux. It is the person's to remove with the volume.
- The volume `pero-linux-ext4` holds nothing of this review: each container emptied its folder `/e/cr1-136` and removed it with `rmdir`, and each log ends with that line.
- No container is left, no image was built or pulled, and no process was ended with a signal. Nothing was removed on the Mac but the folders that the probe and the tests made for a run and removed themselves.
