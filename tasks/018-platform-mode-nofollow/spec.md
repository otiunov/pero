# 018-platform-mode-nofollow: specification

Design iteration 3. It answers design review 2 (`design-review-2.md`); `notes.md` lists each finding of both reviews and where it was resolved.

What changed against iteration 2, in short: nothing of the function, of its interface or of its errors. The words about *the place of the socket* changed: the specification no longer says that the place closes what stays open on macOS. It says where a place helps, where it does not, on what that rests, and what is a measurement (section 6, and with it S4, W5, E6 and the sections 12 to 16). One acceptance case and one unit case are new, 50 and 51, and the command cases 46 and 48 put a bound on the answer “not found”; the cases 1 to 49 keep their numbers.

What iteration 2 changed against iteration 1: on macOS the mode is no longer changed by the path but by the number of the entry that the look saw (D6, S3); the limit that stays on macOS is stated in full, with who could use it (S4, section 6); the error has a sixth value, `NoVol`; both swap cases check the file on both systems, and one acceptance case and three unit cases are new. The Linux way is unchanged.

Task 037-platform-mode-slash-macos-26 changed statements of this specification after a runner with macOS 26 had answered a question about the path of a symbolic link to a regular file followed by `/` with that file (run 53061345296 of the workflow `check-macos`, the lines of the target `platform_open_slash`). On macOS `set_socket_mode` judged its path by that question, so by reading it would have changed the mode of a socket behind a link for such a path; nothing of that was seen for a socket, and no code of the product called the function. The function changed: a path that asks for a folder changes no mode, whatever the system answers. No type and no signature changed. Changed: the comment of the variant `Io` and of its field `source` in section 4; M5; L2 and a new point L5; E2; W5; one new point in section 6; R1 and R6; and one new point in section 14. The old and the new text of each stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

The statements of section 5 carry letters: M (the call), K (kinds), L (links), P (the path), B (the mode), E (errors), S (a path that changes during the call) and W (the workspace). T is section 7, C section 8, R section 9, D section 3 and Q section 2. `test-cases.md` refers to them.

## 1. Scope

The line of the board: crate `pero-platform`. Proposed by code review 1 of 150 (finding 3) and by design review 1 of 140 (F4): a function of `pero-platform` that changes the mode of a file without following a link, on Linux and macOS, for the socket file. It is needed before 300 may bind the socket with `SocketAccess::Everyone`. By the design of 135 it shares no code with `open_regular`, may reuse `EntryKind` and the error form of that task, and will need `unsafe`.

In scope:

- One public function, `pero_platform::set_socket_mode`, and its error, `pero_platform::SocketModeError`.
- The private part of it in `src/sys/`, with its unit tests.
- The acceptance target `platform_mode`.
- One change of a comment that this task carries for 136: the third limit in the documentation comment of `pero_platform::open_regular` (section 8).

Out of scope, each with the task that has it:

- The call of the function in `Listener::bind` of `pero-api`. Design review 2 of 140 (F22) ruled that 018 offers the function and that the task which turns `Everyone` on changes the line. Section 12 proposes that task and says what it must call and check.
- The four conditions under which a daemon binds with `Everyone` (140, section 14), and the rule for where a socket may lie (section 6, “The place of the socket”). They are 300’s and 232’s. This task is condition 3 and no other.
- A change of the mode of a regular file or of a folder; a change of an owner or of a group. Nothing on the board asks for them (D1). A socket that is created with its mode was measured and is refused (D16).
- The link walk (`028-platform-link-walk`) and the new temporary file of `write_atomic` (`029-platform-write-atomic-new-file`). Section 13 says what this task leaves for them.
- Contracts. No contract type is changed or read.

## 2. What was measured

Nothing below is assumed: each row was run, by this design unless the text names design review 1 or design review 2, whose runs are cited as their findings give them. The programs, the scripts and their output are under `target/design1-018/` (sections 2.1 and 2.2), `target/design2-018/` (sections 2.3 to 2.6) and `target/design3-018/` (the end of section 2.6) of the task worktree and are not committed; `notes.md` says how each was run. Section 2.4 is the one part that was read and not run, and it says so.

Where it ran:

- **macOS**: macOS 27.3.1 (Darwin 27.3.0), arm64, APFS, an ordinary user. In iteration 2 also HFS+, exFAT and FAT, on disk images that were made and mounted for it without the user id 0.
- **Linux**: kernel 7.0.12 (linuxkit), arm64, in a container of Ubuntu 26.04 with glibc 2.43, as an ordinary user (uid 1001), on three file systems: ext4, tmpfs and overlayfs. The tables of the kinds were the same on all three.

Not run: Linux on x86_64, any kernel older than 7.0, any macOS but 27.3.1, the user id 0, a second user. Section 16 lists what follows from that.

### 2.1 What each system offers

| # | What was tried | macOS | Linux |
| --- | --- | --- | --- |
| Q1 | `std::fs::set_permissions(path, mode)`, which `Listener::bind` calls today, on a symbolic link | The mode of the target is changed | The mode of the target is changed |
| Q2 | An open of a socket file by its path | Fails with the error 102 for every set of flags that was tried: `O_SYMLINK`, `O_EVTONLY \| O_SYMLINK`, `O_NOFOLLOW`, `O_EXEC \| O_SYMLINK`. The system has no `O_PATH`. So there is no handle on a socket file | With `O_PATH \| O_NOFOLLOW` the open succeeds for every kind: a socket, a regular file, a folder, a named pipe, which it does not wait for, and a symbolic link, which it opens itself and does not follow |
| Q3 | `fchmodat(AT_FDCWD, path, mode, AT_SYMLINK_NOFOLLOW)` | A socket, a file, a folder, a named pipe: the mode is set. A symbolic link: the mode of the link itself is set (a link has a mode of its own on macOS) and the target is untouched, for a link to a file, to a socket, to a folder, to nothing and to itself. `lchmod` answers the same in every row | By glibc 2.43, and by the system call `fchmodat2` directly: a socket, a file, a folder, a named pipe: the mode is set. A symbolic link: the error 95 (`EOPNOTSUPP`), nothing is changed |
| Q4 | `fchmod` on the descriptor of the listening socket | The error 22; the file is unchanged | It returns 0 and changes the mode that `fstat` of the descriptor shows; the socket file keeps its mode. So the descriptor of a listener is no way to its file on either system |
| Q5 | The handle of Q2, asked with `File::metadata` | - | The kind of the entry that the handle holds, for every kind, the symbolic link included |
| Q6 | `fchmod`, and `File::set_permissions`, on the handle of Q2 | - | The error 9 (`EBADF`) |
| Q7 | `std::fs::set_permissions("/proc/self/fd/<n>", mode)` for the handle `<n>` of Q2 | - | A socket, a file, a folder, a named pipe: the mode of the entry that the handle holds is set. The handle of a symbolic link: the error 95, nothing is changed |
| Q8 | `fchmodat2(<n>, "", mode, AT_EMPTY_PATH)` for the handle of Q2 | - | The mode is set, without `/proc`. The call exists from Linux 6.6 |
| Q9 | Q7 in a root that has no `/proc` (a static program in a `chroot`, as an ordinary user) | - | The change fails with the error 2 (`NotFound`); nothing is changed. The open of the handle and the question to it work as before |
| Q10 | `fchmodat` with `AT_SYMLINK_NOFOLLOW \| AT_UNIQUE` (`0x8000`; in the SDKs 26.5 and 27.2, not in `libc` 0.2.192) | An entry with one name: the mode is set. An entry with two names (a second hard link): the error 107, nothing is changed, for a file and for a socket alike | - |
| Q11 | A connection to a socket file, by its mode, as the owner of the file | `0o600` and `0o200` connect; `0o400` and `0o000` are refused with `PermissionDenied` | `0o600` connects; `0o000` is refused with `PermissionDenied` |
| Q12 | A mode with bits beyond the nine permission bits, on a socket, as an ordinary user | `0o7777`, `0o1666`, `0o2666` and `0o4666` are kept as they are. `0o100600` is cut to `0o600` without an error | `0o7777`, `0o4755`, `0o1755` and `0o5777` are kept as they are |

### 2.2 A name that is given to another entry while the mode is changed

The name `p` is, in turn, a socket and another entry, replaced by `rename` in one step, while a second thread changes the mode of `p` to `0o600` again and again. The other entry is a symbolic link to a file `v` in the first column of numbers and a hard link of `v` in the second: the name is then the file itself. `v` has the mode `0o644`; a round counts as wrong when `v` ever has another mode. Every round made at least 20 000 calls and 1 000 moves and saw both entries.

| # | How the mode is changed | Where | `v` behind a symbolic link | `v` under the name itself |
| --- | --- | --- | --- | --- |
| Q13 | `std::fs::set_permissions`, as today | macOS | Changed in 5 of 5 rounds, at least 14 888 times in a round, first at call 7 | Changed in 5 of 5 rounds, at least 5 408 times in a round |
| | | ext4 | Changed in 20 of 20 rounds, at least 5 243 times in a round, first at call 31 | Changed in 20 of 20 rounds, at least 4 851 times in a round, first at call 23 |
| | | tmpfs; overlayfs | Changed in 5 of 5 rounds on each | Changed in 5 of 5 rounds on each |
| Q14 | A look at the path (`symlink_metadata`), then `std::fs::set_permissions` | macOS | Changed in 5 of 5 rounds, 106 times in 692 236 calls | Changed in 5 of 5 rounds, 110 times |
| | | ext4 | Changed in 10 of 20 rounds, 15 times in 400 000 calls | Changed in 12 of 20 rounds, 45 times |
| | | tmpfs; overlayfs | Changed in 5 of 5 rounds (1 463 times) and in 4 of 5 (6 times) | Changed in 5 of 5 rounds (1 103 times) and in 3 of 5 (4 times) |
| Q15 | `fchmodat` with `AT_SYMLINK_NOFOLLOW`, without a look | macOS | Never, in 16 261 888 calls | Changed in 5 of 5 rounds, 31 253 times |
| | | ext4 | Never, in 20 rounds | Changed in 20 of 20 rounds, at least 4 870 times in a round |
| | | tmpfs; overlayfs | Never, in 5 rounds on each | Changed in 5 of 5 rounds on each |
| Q16 | A look at the path, then `fchmodat` with `AT_SYMLINK_NOFOLLOW` | ext4 | Never, in 20 rounds | Changed in 11 of 20 rounds, 17 times in 400 000 calls |
| | | tmpfs; overlayfs | Never, in 5 rounds on each | Changed in 5 of 5 rounds (1 341 times) and in 1 of 5 (once) |
| Q17 | **Iteration 1 on macOS**, which is the way of Q16. Iteration 2 refuses it (D6) | macOS | Never: 0 of 25 rounds and 4 075 061 calls. In the 20 rounds of the second run the answers were `Ok` 59 678 times and the refusal of a link 3 317 924 times, and no other | Changed in 24 of 25 rounds: 110 times in 394 465 calls in the first run, and 442 times in 2 106 966 calls in the second. The answers were `Ok` and the refusal of a regular file, and no other |
| | | macOS, four copies at once | Never, in 5 rounds of each copy | Changed in 5 of 5 rounds of each copy, 84 to 98 times a copy |
| Q18 | **This specification on Linux**: the handle of Q2, the question of Q5, the change of Q7 | ext4 | Never: 0 of 220 rounds, 4 400 000 calls | Never: 0 of 220 rounds, 4 400 000 calls |
| | | tmpfs; overlayfs | Never: 0 of 55 rounds and 1 100 000 calls on each | Never: 0 of 55 rounds and 1 100 000 calls on each |
| | | ext4, four copies at once | Never, in 20 rounds of each copy | Never, in 20 rounds of each copy |
| Q19 | Q17 with `AT_UNIQUE` | macOS | Never: 0 of 20 rounds, 3 811 178 calls | Never: 0 of 20 rounds, 4 242 927 calls. The socket of the test has two names, so most calls were refused with the error 107 |

In all of Q18 the answers were `Ok`, the refusal of a link and the refusal of a regular file, and no other: no call failed with an error of the system. The longest round took 0.09 seconds on Linux and 0.59 on macOS, and 1.47 seconds on macOS with four copies at once.

What the two tables say:

- A symbolic link can be kept from being followed on both systems, by one call of the system and whatever is swapped (Q15, Q17, Q18).
- That is not enough. A name can also be given to another entry itself, by a hard link or by a move, and then a change that does not follow a link changes that entry (Q15, Q16). The kind has to be judged on the very entry that is changed.
- Linux can do that: a handle that opens nothing holds the entry, the handle is asked for the kind, and the change goes through the handle (Q18).
- macOS has no handle on a socket file (Q2), so a look and a change stay two calls there. Iteration 1 made both on the path, and the second then meets whatever the name has come to mean (Q17). Section 2.3 has what macOS offers in the place of a handle.

### 2.3 macOS: an entry that is found by its number

macOS answers a path of the form `/.vol/<device>/<number>` with the entry that has this number on the volume with this device number, whatever name the entry has. Both numbers are the ones that a look at the entry gives: `dev()` and `ino()` of `std::fs::symlink_metadata`. All rows are macOS; without a race.

| # | What was tried | What happened |
| --- | --- | --- |
| Q20 | A look at `/.vol/<device>/<number>` without following a link, and `fchmodat` with `AT_SYMLINK_NOFOLLOW` on that path, for an entry of each kind | A socket, a regular file, a folder, a named pipe: the look shows the entry with that number, and the mode is set on it. A symbolic link, also one that leads to nothing: the look shows the link, and the mode of the link itself is set; what it leads to is untouched. `/.vol/<device>/@` and `/.vol/<device>/2` show the root folder of the volume. `/.vol` itself is an empty folder of root, and `/.vol/<device>` alone names nothing |
| Q21 | The number is taken by a look at the name of a socket. Then the name is given to a file `v` of the same user. Then the mode is changed by the number | (1) The socket was moved to another name, and a hard link of `v` stands under the old one: the socket gets the mode, under its new name; `v` is untouched. (2) The socket has a second name, and the first is given to `v` by a `rename`, or to a symbolic link to `v`: the socket gets the mode; `v` and the link are untouched. (3) The socket lost its only name to `v` by a `rename`, or was removed, with its listener kept or dropped: the change fails with the error 2 (`NotFound`), and `v` is untouched |
| Q22 | Which volumes answer by number | APFS: yes, on the system volume, the data volume and two more. HFS+: yes, on a read-only image that happened to be mounted and on an image made for this design, where a socket was bound and changed by its number. Not, with the error 2 for the root of the volume too: devfs, autofs, and images with exFAT and with FAT. On none of these four could a socket be bound at all: the error 45 on exFAT, FAT and autofs, the error 1 on devfs. So on every volume that could hold a socket, the socket was found by its number |
| Q23 | A device number that no volume has: 999999999, and 0 | The error 2, for the look and for the change |
| Q24 | A folder above the socket that the process may not search, made so after the number was taken | The error 13 (`PermissionDenied`) for the look by number and for the change; the socket keeps its mode. The system reaches the entry by its real path, with the permissions of the process |
| Q25 | A socket deep below folders with long names, reached by a short relative path, so that the real path of its folder has 697, 929, 1 277 and 2 437 bytes; the limit of a path is 1 024 | The change by number works in all four |
| Q26 | The time of one call on a quiet socket, 300 000 calls | 10.9 µs with the change by the path, 11.8 µs with the change by the number. Most of it is the change itself |

Under swaps. The swaps *link* and *hard* are those of section 2.2: the name is in turn the socket and a symbolic link to `v`, or the socket and a hard link of `v`. Two are new. *Name:* the socket has one name at every moment, and that name and a second one, which is a hard link of `v`, are exchanged in one step (`renamex_np` with `RENAME_SWAP`; `renameat2` with `RENAME_EXCHANGE` on Linux). *Folder:* the folder of the socket and a second folder, which holds a hard link of `v` under the name of the socket, are exchanged in one step; both folders have the mode `0o555`, so that only the folder above them is written. The second is the swap of finding 1 of design review 1. The reader asks for `0o666`; `v` has `0o644` and is looked at after every call.

| # | How the mode is changed | Where | What happened to `v` |
| --- | --- | --- | --- |
| Q27 | Iteration 1: a look at the path, then the change by the path | macOS, APFS; 1 000 000 calls for each swap, in 5 rounds | *Link:* never. *Hard:* changed 227 times, in 5 of 5 rounds. *Name:* 263 times, in 5 of 5 rounds. *Folder:* 1 526 times, in 5 of 5 rounds, in one round at the call 7. Every time after the answer `Ok` |
| Q28 | **This specification on macOS**: a look at the path, then the change by the number | macOS, APFS; 16 000 000 calls for each swap in 8 rounds, 5 of them with the four swaps running at once | Never, in 64 000 000 calls. The answers: `Ok` 8 832 191 times (370 651, 2 445 627, 2 833 801 and 3 182 112 for the four swaps), the refusal of the other entry 55 167 809 times, and no other: no error of the system, and no “not found”. The swappers made 138 991, 232 726, 418 497 and 1 107 555 moves |
| Q29 | The same | macOS, HFS+ on an image; the swaps link and hard, 3 000 000 calls each. HFS+ has no exchange in one step (the error 45), so the other two cannot run there | Never. `Ok` 339 180 times. 871 times the change by number failed with the error 2 although the socket stood under its other name the whole time; nothing was changed by those calls. The way of Q27 changed `v` there 148 times in 400 000 calls |
| Q30 | **This specification on Linux**, under the two new swaps as well | ext4, tmpfs and overlayfs; 3 000 000 calls for each of the four swaps on each | Never, in 36 000 000 calls. `Ok` 16 427 653 times; no error of the system |
| | The runs of design review 1 (its finding 2), change by the number | macOS, APFS | Never, in 126 200 000 calls, 120 000 000 of them with four copies at once: 42 600 000 under the swap hard, 43 000 000 under name and 40 600 000 under folder; 4 000 000 of them with the socket 200 folders deep. 20 818 805 calls saw the socket and changed its mode, and no answer was another than `Ok` and the refusal |

### 2.4 What the sources of the kernel of macOS say

Read, not measured: the public sources of XNU, `bsd/vfs/vfs_lookup.c` and `bsd/vfs/vfs_cache.c` of the branch `main`, through a tool that answered questions about them and quoted identifiers; the first file also in the versions `xnu-1228` (Mac OS X 10.5, of 2007) and `xnu-3789.1.32` (macOS 10.12), which have the same code path.

1. In `namei`, a path that starts with `/.vol/` is turned into a real path by `vfs_getrealpath`: the volume is found by its number (`mount_lookupby_volfsid`), the entry by its number from the file system (`VFS_VGET`; `@` and the number 2 mean the root), its path at that moment is built (`build_path`), and the entry is let go. Then that path is looked up like any other path.
2. Nothing is held between the two steps, and the entry that the lookup finds is not compared with the entry that was found by number. So the sources do not exclude this: an entry that is put under that path between the two steps, inside the one call, is the entry that the call acts on.
3. When the lookup finds nothing, the number is turned into a path again, up to 5 times; a comment gives the reason, that the entry may have been renamed away.
4. When the number cannot be turned into a path (no such volume, no such number), the path is looked up as it is written, and `/.vol` is an empty folder: the error 2. This is Q23, and (3) of Q21.
5. A process whose root was changed gets such a path only for an entry below its root.
6. A comment calls these paths “legacy” and says that future versions of the system may not support them. The same comment stands in the version of 2007.

The measurements of section 2.3 never met what point 2 does not exclude. Two things are not known.

- *Whether these sources are the kernel that ran.* They are the branch `main` and two old versions. Nothing shows that the kernel of macOS 27.3.1 is built from them.
- *Why the moment is not met.* APFS is not public, and what ran did not behave as a plain reading of point 2 would have it. Design review 2 looked for the moment on a path of 990 bytes through 440 folders, beside a program that does in two calls what point 1 reads: `fsgetpath`, and then the change by that path. That program was led to the other file in 9 to 55 of 100 calls. The one call by number never was: 0 times in 13 140 657 calls on APFS that were made with no look before them, so that every call was a try, 6 524 440 of them on that deep path. A change by number took 45.9 µs there, against 42.0 µs for the change by the whole path and 36.2 µs for building the path alone, which is less than building a path and then looking it up would take. On HFS+, whose sources are public, the call answered “not found” where the two-step program changed the file.

This design claims what was measured and no more (S3, S4).

### 2.5 A socket that is created with its mode

The mode mask of the process (`umask`) is set to the complement of the mode, the socket is bound, and the mask is set back.

| # | What was tried | macOS | Linux |
| --- | --- | --- | --- |
| Q31 | The mask around `bind`, for `0o600`, `0o666`, `0o640` and `0o660`; then 3 000 binds each for `0o600` and `0o666` | The socket has exactly the mode, every time | The same, on ext4, tmpfs and overlayfs |
| Q32 | Q31 while a second thread of the process creates files and folders | Of about 1 430 files and as many folders that the thread created in a run, 1 197 to 1 283 files and 1 289 to 1 337 folders had the mode of the mask, `0o600` or `0o666`, in the place of `0o644` and `0o755` | For `0o600`: 115 of 153 files on ext4, 1 634 of 2 449 on tmpfs and 229 of 279 on overlayfs, and 119, 1 496 and 238 of as many folders. The runs for `0o666` were alike |

A folder with the mode `0o600` cannot be entered by the thread that made it: the first run of the probe ended there, with the error 13 on its own new folder.

Cited from design review 1 and not run again: `fchmod` on the descriptor of the socket before the `bind` gives the socket file its mode on Linux and is the error 22 on macOS. A handle on the folder of the socket, with the look and the change by the name below that handle: `v` changed 539 times in 1 000 000 calls under a swap inside the folder, and never in 1 000 000 under the swap of the folder. `/dev/fd/<n>/<name>` does not resolve on macOS.

### 2.6 The prototype

A prototype of the shape of section 9, with the cases 2 to 21, 23, 24 and 26 of `test-cases.md` as tests of its own and the unit cases 30 to 33, passed on macOS in 23 runs, 8 of them four at once and the last one with the cases in their final form, and in the container on each of ext4, tmpfs and overlayfs: once in an earlier form and three times in the final one. The lint of the workspace, with its `clippy.toml`, passed for both systems. On macOS the swap cases, which check `v` after every call there too, made 3 712 021 calls (case 23) and 3 114 686 calls (case 24) in 20 of those runs: `v` was never changed, the answer `Ok` came 119 777 and 490 516 times, and “not found” never. On Linux each swap case made 400 000 calls in every run, and `v` was never changed.

**Iteration 3.** The prototype got the swap of case 50, the unit case 51 and five faults, each switched on by a variable of the environment (`target/design3-018/`). The function as it is specified passed 40 runs on macOS, 20 of them four at once, and 17 runs in the container: 9 one after the other on ext4, tmpfs and overlayfs, and 8 four at once on ext4.

- *Case 50 on macOS, on APFS:* 80 rounds, 2 662 410 calls. `Ok` 1 299 237 times, the refusal 1 358 599 times, “not found” 4 574 times: at least 35 times in every round, and for the first time at call 7 138 at the latest. `v` never changed. A round took at most 0.87 seconds, and 3.01 with four copies at once.
- *Case 50 on Linux:* 340 rounds, 7 337 253 calls. `Ok` 2 000 031 times, the refusal 5 337 222 times, and no other answer. `v` never changed. A round took at most 0.17 seconds, and 0.66 with four copies at once.
- *The cases 23 and 24 in the same runs:* on macOS 7 834 520 and 6 222 404 calls, and “not found” never; on Linux 7 085 748 and 6 819 849 calls. The machine was loaded by other work: a round of these two took up to 1.29 seconds on macOS, 4.62 with four copies at once, and up to 0.71 on Linux.

The faults, against the cases as they stand in `test-cases.md`:

| The fault that was seeded | What failed it |
| --- | --- |
| macOS: a change by the path when the change by number found nothing | Case 50, in 11 of 11 runs, always in the first round, between call 31 and call 1 214, by the mode of `v` after an `Ok`. No other case and no unit case failed: before case 50 nothing but the reading of case 36 held it (design review 2, finding E) |
| macOS: `AT_SYMLINK_NOFOLLOW` left out of the call by number | The unit case 51, in 5 of 5 runs. No acceptance case can: all of them passed, case 50 included, in 4 of 4 runs. The function gives the call the number of a socket, so for the flag to matter a symbolic link has to stand where the call looks, which takes the moment of S4 or a number that is given twice (L-3) |
| macOS: “not found” for nine of ten calls that saw a socket | Seven or eight of the cases 3 to 9 and 26, in 3 of 3 runs. The three swap cases passed, with 22 532 to 25 276 such answers in the line of case 23 and 106 360 to 110 406 in that of case 24: the bound of case 46 fails those lines (finding F) |
| macOS: a second look at the path, and “not found” when the name has gone elsewhere | Nothing but the bound of case 46. Every acceptance case and every unit case passed in 3 of 3 runs, with 56 to 60 such answers in the line of case 23 and 52 to 71 in that of case 24 |
| Linux: the handle is judged, and the path is changed | The cases 23, 24 and 50, each in 6 of 6 runs on ext4 and tmpfs, in the first round |

## 3. Decisions

- **D1. The function changes the mode of a socket and of nothing else.** A regular file, a folder, a named pipe, a device and a symbolic link are refused, each with a named answer. *Why:* the one caller is the bind of the socket file (150, F1, step 5; 140, section 14, condition 3). A function that changed the mode of whatever the path names would give `0o666` to a file of the daemon’s user whose hard link stands in the place of the socket, which is the fault that the task exists to close, by another door (Q15). A regular file needs no such function: `open_regular(path, LastLink::Refuse)` and `set_permissions` on the file it hands out change a mode on a handle, without a race, with what the crate has. The board line says “a file” and “for the socket file”; this is the narrower reading, and it is assumption PM1.
- **D2. `set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError>`, a plain function.** It does not wait, takes no clock and reads no time. *Why:* `CLAUDE.md`, “Clock”: a function that needs no time gets none; “Async runtime”: reading and writing small state files is done in place, and this is three calls of the system.
- **D3. A symbolic link at the last component is refused and never followed, and the target of a link is never changed, whatever the path comes to name during the call.** The caller gets `NotASocket` with `EntryKind::Link`. *Why:* condition 3 of 140, section 14, and finding 3 of code review 1 of 150. Each system gives this by calls that follow no link: the open of the handle on Linux, and on macOS the look and the change, which goes to the number of a socket and follows no link either (Q2, Q3, Q7, Q20). So it holds without a look that could be late.
- **D4. Symbolic links in the folders above the last component are followed by the system.** *Why:* as `open_regular` does (135, L3). A data root may lie behind a link, and on macOS every path under `/var` and `/tmp` does. A caller that wants no link above walks the path first; that walk is 028. Assumption PM2.
- **D5. On Linux the entry is held by a handle that opens nothing, the handle is asked for its kind, and the mode is changed through the handle, by its name in `/proc/self/fd`.** *Why:* it is the only way of section 2 in which the entry that is judged is the entry that is changed (Q18 against Q16). It opens no entry, so a named pipe, a device and a socket are not touched. It needs no `unsafe`: `std` opens with the two flags and changes a mode by a path. It is also how the C libraries themselves build `fchmodat` with `AT_SYMLINK_NOFOLLOW` on kernels before 6.6: glibc from 2.32, and musl. That is known from their sources and was not measured for this design. `fchmodat2` is not used: it cannot judge the kind (Q15), and with the handle and `AT_EMPTY_PATH` (Q8) it would be a second way for kernels from 6.6 only, with an `unsafe` block, for no gain where `/proc` is there.
- **D6. On macOS the path is asked for its kind and its number without following a link, and the mode is then changed on the entry that has this number, through `/.vol/<device>/<number>`, with `fchmodat` and `AT_SYMLINK_NOFOLLOW`.** *Why:* macOS has no handle on a socket file (Q2), so the kind cannot be judged on a handle as on Linux. But one look gives the kind and the number of one entry together, and the system finds an entry by its number under whatever name it has (Q20, Q21). So what the name comes to mean after the look does not lead the change anywhere else: the change reaches the socket that the look saw, or finds nothing and fails. In the way of iteration 1, a change by the path, the name led it to the other entry in every round of three of the four swaps (Q27); by the number it never did, in 64 000 000 calls of this design and 126 200 000 of design review 1 (Q28). It is still one `unsafe` block and the same foreign call; only the path that is given to it differs. The ways that were weighed:

  | Way | What it gives | What it costs | |
  | --- | --- | --- | --- |
  | A look at the path, then the change by the path (iteration 1) | No link is followed | Another entry under the name gets the mode: Q17, Q27. Every promise beyond the link rests on who can write the folders | Refused |
  | A look at the path, then the change by the number | The entry that was judged is the one that is looked for. Never another entry in any measurement (Q28, Q29); a socket that is gone is an error and changes nothing (Q21) | By the sources of the kernel a moment inside the one call is not excluded (section 2.4, point 2; S4). The paths are called legacy by a comment of the kernel that has stood since 2007 (point 6): if a later macOS drops them, the function fails with `NoVol` and changes nothing. It needs a volume that answers by number: every volume on which a socket could be bound did (Q22) | **Taken** |
  | The socket is created with its mode | Exact on both systems, with no second call (Q31) | D16 | Refused |
  | A handle on the folder of the socket, and the look and the change by the name below it | A swap of a folder above changes nothing (design review 1) | A swap inside the folder still does (design review 1: 539 times in 1 000 000). A second foreign call | Refused |
  | The socket is bound in a new folder of the mode `0o700` that is held by a handle, changed there, and moved into its place | By construction: nobody else can put anything into that folder | It is another bind and not this function: three foreign calls on both systems (a change below a handle, and a move that replaces nothing), a new design of the bind of 150, and the place of the socket still decides where the socket lands and whose socket the clients reach (140, F19). Not measured | Refused, and not proposed as a task |
- **D7. Linux needs a kernel from 3.6 and a mounted `/proc`; where `/proc` is missing the function fails with the named error `NoProc` and changes nothing.** *Why:* the handle is `O_PATH`, from Linux 2.6.39, and the question to such a handle works from 3.6 (read from the manual of `open(2)`, not measured). The oldest kernel of a distribution in ordinary support is 4.18 (RHEL 8), and 3.10 of RHEL 7, which has extended support only, is above the floor too. Rust itself has asked for Linux 3.2 since its version 1.64, which was not looked up again for the pinned version; so the function raises the floor of the binary by the step from 3.2 to 3.6 at most, and by nothing that is in use. The crate already needs `/proc` on Linux: the start time of a process and the members of a process group are read there (014, 017). The floor of the workspace is written down nowhere; assumption PM3.
- **D8. A mode is the nine permission bits. Any other bit is refused before the system is asked.** *Why:* a socket file has no use for the three bits above. `SocketAccess::mode()` gives `0o600` and `0o666`. The refusal also catches most modes written without the `0o`: 600, 660 and 666 as decimal numbers all have the bit `0o1000`. And macOS cuts a value above `0o7777` without an error (Q12), so a caller would not learn of it. Assumption PM6.
- **D9. The error is `SocketModeError`, with the form of `OpenError`; `EntryKind` is reused and not changed.** `EntryKind` means “what a path names when it is not a regular file” (135) and has no value for a regular file. It gets none: a new value would change an approved type of 135 and every `match` on it. So a regular file has a variant of its own, `RegularFile`, and `NotASocket` carries an `EntryKind` that is never `Socket`. *Why:* `CLAUDE.md`, “Errors”; the board line.
- **D10. On success the function returns nothing.** *Why:* the bind looks at the socket file itself right after the change, for the identity that the stop and the check of every peer need (150, F1, step 6). An identity returned from here would be a second source of it, and it would be that of the socket at the time of the call, where the bind needs what the path names afterwards (S5). Assumption PM7.
- **D11. `AT_UNIQUE` is not used on macOS.** Iteration 1 weighed it against the hard link of Q17 and left it out, with a question for the person. With the change by the number the question is gone: a second name of a file is no way to that file any more (Q21, Q28), and the flag would still refuse a socket that has two names (Q10). Assumption PM5 carries no question now.
- **D12. No new dependency.** `libc` is in the manifest since 014; its constants `O_PATH`, `O_NOFOLLOW`, `AT_FDCWD` and `AT_SYMLINK_NOFOLLOW` and the function `fchmodat` are in the version of the lock file. *Why:* `CLAUDE.md`, “Dependencies”; the frozen case 76 of 014 fixes the manifest.
- **D13. The acceptance tests are a new target, `platform_mode`.** *Why:* a case added to `platform` or `platform_open` would change a frozen `main.rs`.
- **D14. The swap is tested by number, as 135 and 026 test theirs: 20 rounds on Linux and 2 on macOS, and on both systems the file that must not change is looked at after every call.** *Why:* a rule about two threads cannot be shown by one call. No case passes by counting what it does not check (T12). Section 7 has the rule; assumption PM9.
- **D15. The task carries the new text of the third limit of `open_regular`.** *Why:* design review 1 of 136 ruled that the next task of `pero-platform` that is published after 136 carries it (136, sections 8.5 and 13). 136 is merged. Section 8.
- **D16. The socket is not created with its mode.** Setting the mode mask of the process around the `bind` is the one way of section 2 that is exact by construction on macOS, so it is said plainly why it is refused. The mask belongs to the whole process, and every file and folder that another thread creates in that moment gets it (Q32).
  - *In the daemon, as it is built today, nothing would meet it.* The `bind` of `Listener::bind` is one call on the one thread of the runtime, with no point between the bind and the change at which another task runs. The daemon starts the wrapper of a step on that same thread (`crates/pero-wrapper/src/launcher.rs`; `Command::spawn` of Tokio 1.55 starts the process on the thread that calls it, read in its source), so no step can be started while the mask is changed, and none inherits it. The two places that use blocking threads, the state store (a list of runs, a log, a prune) and the user database of `pero-access`, create no file and start no process.
  - *Nothing keeps it so.* A later blocking task that writes a file, creates a folder or starts a process would get the mask in that moment: with `Everyone` a file that every user can write, with `Owner` a folder that its own maker cannot enter. No test would see it.
  - *The tests would meet it at once.* A test binary runs its tests on several threads. `Listener::bind` is called by name 26 times in four test files, 24 of them in the unit tests of `pero-api` and 2 in a frozen acceptance target, not counting the tests that reach it through a function that starts a server. Each call would change the mask of its test process, and a temporary folder that another test creates in that moment cannot be entered: tests of other tasks would fail now and then, for a reason outside their own code.
  - *It is another function.* It binds; it would move the bind of 150, with the listener of Tokio, into the platform module.

  Had it been taken, this task would offer a bind and no `set_socket_mode`, and the task of section 12 would replace the steps 4 and 5 of `Listener::bind` by one call. It is not taken. Assumption PM5.

## 4. Interface

Both names are public at the root of the crate, as everything of `pero-platform` is: `pero_platform::set_socket_mode` and `pero_platform::SocketModeError`. Derives and attributes are given in full.

```rust
use std::path::{Path, PathBuf};

use pero_platform::EntryKind;

/// Why `set_socket_mode` did not set the mode.
#[derive(Debug, thiserror::Error)]
pub enum SocketModeError {
    /// The mode has a bit beyond the nine permission bits. The system was not asked.
    #[error("cannot set the mode {mode:#o} on the socket {}: a mode holds only the nine permission bits", path.display())]
    Mode {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The mode that was given, unchanged.
        mode: u32,
    },
    /// The path names a regular file.
    #[error("{} is a regular file, not a socket", path.display())]
    RegularFile {
        /// The path that was given, unchanged.
        path: PathBuf,
    },
    /// The path names something that is neither a socket nor a regular file.
    #[error("{} is {kind}, not a socket", path.display())]
    NotASocket {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// What the path names. Never `EntryKind::Socket`.
        kind: EntryKind,
    },
    /// On Linux only: the path names a socket, and its mode cannot be changed because the
    /// process sees no `/proc`.
    #[error("cannot change the mode of the socket {}: /proc is not available", path.display())]
    NoProc {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the change.
        #[source]
        source: std::io::Error,
    },
    /// On macOS only: the path names a socket, and its mode cannot be changed because the
    /// system does not find the volume of the socket by number, through `/.vol`.
    #[error("cannot change the mode of the socket {}: /.vol is not available for its volume", path.display())]
    NoVol {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the change.
        #[source]
        source: std::io::Error,
    },
    /// The system refused the look at the entry or the change of its mode, or the path asks
    /// for a folder and names something that is not one (L5). (Text of 037: the second half.)
    #[error("cannot change the mode of the socket {}", path.display())]
    Io {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the call that failed, or the error that the function makes for a
        /// path that asks for a folder and names something that is not one. (Text of 037.)
        #[source]
        source: std::io::Error,
    },
}

/// Sets the mode of the socket file at `path` to `mode`, without following a symbolic link at
/// the last component of the path.
pub fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError>;
```

`SocketModeError` is `std::error::Error + Send + Sync + 'static` and `Debug`. It is not `Clone` and not `PartialEq`, because it holds a `std::io::Error`. It is not `#[non_exhaustive]`.

The texts, with the path `/a/b`:

| Value | `to_string()` | `source()` |
| --- | --- | --- |
| `Mode` with the mode `0o1232` | `cannot set the mode 0o1232 on the socket /a/b: a mode holds only the nine permission bits` | None |
| `RegularFile` | `/a/b is a regular file, not a socket` | None |
| `NotASocket` with `EntryKind::Link` | `/a/b is a symbolic link, not a socket`, and so on with the text of each kind (135, E3) | None |
| `NoProc` | `cannot change the mode of the socket /a/b: /proc is not available` | The `source` |
| `NoVol` | `cannot change the mode of the socket /a/b: /.vol is not available for its volume` | The `source` |
| `Io` | `cannot change the mode of the socket /a/b` | The `source` |

Nothing else of the crate changes for a caller. `EntryKind`, `LastLink`, `OpenedFile`, `OpenError` and `open_regular` keep their form and their behaviour.

## 5. Behaviour

“The entry” is what the path names when the system resolves it without following a symbolic link at its last component. “The mode” of an entry is its twelve permission bits, `st_mode & 0o7777`. The statements M, K, L, P and B say what holds while the path names one entry for the whole call; the statements S say what holds when it comes to name another.

### The call

- M1. `set_socket_mode` checks `mode` first (B1) and asks the system only when the mode is accepted.
- M2. When the entry is a socket and the system allows the change, the mode of the entry becomes exactly `mode`, and the function returns `Ok(())`. The three bits above the nine (set-user-id, set-group-id and sticky) are cleared with it.
- M3. Nothing else is changed: not the owner or the group of the entry, not another entry of the folder, not the folder. The socket is not opened and nothing is connected to it. A listener of the socket is not disturbed: the connections it has go on, and a new connection is judged by the new mode.
- M4. An `Err` means that the call changed no mode, on both systems and whatever happens to the path meanwhile: every way to an `Err` ends before the change or is a change that the system refused.
- M5. The function does not wait for another process and makes a fixed number of calls to the system: on Linux an open that opens nothing, one question, one change and the close; on macOS one question and one change, and one more question when the change found nothing (E5, E6); and for a path that asks for a folder (L5), on both systems, the one question about the path and nothing else. (Text of 037: the clause on a path that asks for a folder.) It takes the time of the file system, so on a volume that hangs the call hangs with it. It starts no thread and no process, and it may be called on the thread of the daemon.
- M6. No descriptor of the call outlives it, also after an error.

### Kinds

- K1. A socket is every entry that the system calls a socket: one with a listener and one that no process holds any more.
- K2. A regular file: `Err(RegularFile { path })`.
- K3. A folder: `Err(NotASocket { path, kind: EntryKind::Folder })`. A named pipe: `kind: EntryKind::NamedPipe`, at once, also when no process has the pipe open; the pipe is not opened. A character device or a block device: `kind: EntryKind::Device`; the device is not opened. Anything else that is not a socket: `kind: EntryKind::Other`.
- K4. `kind` is never `EntryKind::Socket`.
- K5. A second name of a socket, made with a hard link, is the socket: the mode is set and both names show it.

### Links

- L1. A symbolic link at the last component is not followed: `Err(NotASocket { path, kind: EntryKind::Link })`, whatever the link leads to: a socket, a regular file, a folder, nothing, itself or another link. The mode of the link itself, its text and what it leads to are unchanged.
- L2. A path that ends in `/` or in `/.` does not have the link as its last component; the system resolves it, as for `LastLink::Refuse` of `open_regular`. So a link to a folder, written with `/` or `/.` at its end, is `NotASocket` with `EntryKind::Folder`, as a folder written so is. A socket, or a link to a socket, written with `/` or `/.` at its end, is `Io` with the kind `NotADirectory`: the function holds that itself and does not leave it to the system (L5). (Text of 037: the words after the colon.)
- L3. Symbolic links in the folders above the last component are followed by the system, and `.` and `..` are resolved by it. The path is given to the system as it is: it is not made canonical and not shortened by its text.
- L4. A folder above that is a circle of links: `Io` with the error of the system for it, with its number (40 on Linux, 62 on macOS).
- L5. A path that asks for a folder changes no mode. A path asks for a folder when its bytes end with `/`, or when its last part, which is the bytes behind its last `/` or the whole path when it has none, is `.` or `..`; the empty path asks for none (135, O10: the same rule and the same private function). For such a path, when the mode is accepted (B1), the function asks the system one question, `std::fs::symlink_metadata` of the path as it was given, on both systems, and changes nothing: what the question names as a folder is `NotASocket` with `EntryKind::Folder`; a question that fails is `Io` with its error; and everything else that the question names, a socket and a regular file included, is `Io` with an error that the function makes itself, of the kind `NotADirectory`, without a number of the system, with the text `the path asks for a folder and the entry is not a folder`. So such a path is never `Ok`, `RegularFile`, `NoProc` or `NoVol`, and `NotASocket` only with `Folder`, whatever the system answers for it. (Text of 037: the point.)

### The path

- P1. Nothing at the path, a missing folder above it, and the empty path: `Io` with the kind `NotFound`.
- P2. A regular file where a folder is expected: `Io` with the kind `NotADirectory`.
- P3. A path with a NUL byte: `Io` with the kind `InvalidInput` and no number of the system. The system is not asked.
- P4. A folder above that the caller may not search: `Io` with the kind `PermissionDenied`.
- P5. The folder of the socket need not be writable by the caller. Whether a mode may be changed depends on the owner of the entry, not on its folder.
- P6. A relative path is resolved by the system from the working directory of the process.
- P7. On macOS the system reaches the socket for the change by its real path (Q24). A folder on that path that the process may not search gives `Io` with the kind `PermissionDenied`, also when the path that was given did not lead through it, which only a relative path from below such a folder can do. The real path may be longer than the limit of a path (Q25).

### The mode

- B1. A `mode` with any bit outside `0o777` is `Err(Mode { path, mode })`, with both values as they were given. The system is not asked, so the answer is the same whatever the path names: a socket, a link or nothing.
- B2. Every value from `0o000` to `0o777` is accepted. `0o000` is a mode like any other: no ordinary user can connect then (Q11).

### Errors

- E1. The `path` of every error is the path that was given, byte for byte.
- E2. `Io` holds the error of the call of the system that failed, unchanged, with its number: on Linux that of the open of the handle, of the question to the handle or of the change; on macOS that of the question to the path or of the change by number. For a path that asks for a folder (L5) it holds the error of the one question, or, when the question named something that is not a folder, the error that the function makes: the kind `NotADirectory`, no number of the system. (Text of 037: the last sentence.)
- E3. `NoProc` is returned on Linux, when the entry is a socket and the change through `/proc/self/fd` fails with the kind `NotFound` or `NotADirectory`: the process sees no `/proc`. Nothing is changed, and `source` is that error. An entry that is not a socket is refused by its kind before, with or without `/proc`. On macOS the function never returns `NoProc`.
- E4. The texts and the sources are those of the table of section 4.
- E5. `NoVol` is returned on macOS, when the entry is a socket, the change by number fails with the kind `NotFound`, and the root of the volume is not found by number either: the system does not answer by number for that volume. Nothing is changed, and `source` is the error of the change. Of the volumes that were tried, none that could hold a socket did this (Q22); a network volume was not tried (section 16), and a later macOS that drops such paths would do it everywhere (section 2.4, point 6). The way out is another place for the socket (section 13). On Linux the function never returns `NoVol`.
- E6. On macOS, when the change by number fails with the kind `NotFound` and the root of the volume is found by number, the answer is `Io` with that error: the socket that the look saw is not found any more. It was removed, or its only name was given to another entry (Q21). On HFS+ the answer also comes for a socket that still has a name, while another name of it is being replaced or moved. In the order of this function, a look and then the change, that was rare: 871 times in 6 000 000 calls (Q29), and 721 times in 938 978 calls of design review 2. For a change by number with no look before it, it was the usual answer there: 24 718 400 of 25 317 998 calls of design review 2. On APFS it never came for a socket that kept a name (L-4). Nothing is changed.

### A path that comes to name another entry during the call

- S1. On both systems, whatever is put in the place of the entry and whenever: the function never changes the mode of what a symbolic link at the last component leads to.
- S2. On Linux the entry whose kind is judged is the entry whose mode is changed: one handle holds it for both. So only a socket ever gets the mode, and an entry that had the name before, or gets it later, is not touched. This holds by construction. The answer is the one for the entry that the handle got: `Ok` for a socket and the refusal of K2, K3 or L1 for another entry.
- S3. On macOS one look gives the kind and the number of one entry, and the change asks the system for the entry with that number and not for the path. So an entry that takes the name after the look does not get the mode by taking the name. The change reaches the socket that was judged, under the name it has by then, also when that is another name or another folder (Q21), or it finds nothing and fails (E6). The answer is `Ok` when that socket got the mode, and the refusal of K2, K3 or L1 when the look found another entry. In every measurement this held: under four kinds of swap no other entry ever got the mode (Q28, Q29, and the runs of design review 1).
- S4. S3 says what was measured, not what the system promises. By the sources of its kernel (section 2.4), macOS turns the number into the path that the socket has at that moment and then looks that path up, and holds nothing in between. An entry that is put under that very path between these two steps of the one call would get the mode, and the function would return `Ok(())`; a symbolic link put there would get it as the mode of the link itself, and what it leads to stays untouched (S1). No measurement met this, the function cannot exclude it, and this specification does not claim that the system does. Nothing closes it everywhere. Section 6 says who could use it, what they would gain, where the place of the socket takes the use of it away from other users, and where it does not.
- S5. `Ok(())` says that a socket which the path named during the call has the mode. It does not say that the path still names that socket when the call returns; no function can.

### Workspace

- W1. The manifest of the crate, the root manifest and `Cargo.lock` are unchanged: no new dependency and no new feature.
- W2. `src/mode.rs` holds the public function and its error and contains none of the three texts `unsafe`, `target_os` and `libc::`, in a comment either. `src/lib.rs` holds the line `mod mode;` and gives both names at the root of the crate.
- W3. `unsafe` and every choice by system stay in `src/sys/` (014, L1 and L2). The task adds exactly one `unsafe` block, in `src/sys/macos.rs`, for the one call `fchmodat`. The Linux way has none.
- W4. `scripts/check.sh` passes, and so does the lint for the other system (014, W5). The frozen targets `platform`, `platform_group_members` and `platform_open` pass unchanged.
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5. That of `set_socket_mode` says in words of its own: that a symbolic link at the last component is refused and never followed; that links above are followed; that only a socket is changed and what each other kind gets; that the mode is the nine permission bits; that on Linux the kind and the change are those of one entry and that `/proc` is needed; that on macOS the change goes to the number of the entry that was judged; that this holds by measurement and not by a promise of the system (S3, S4); that the function does not look at where the socket lies, and that on macOS it depends on that place, which is the caller’s, whether another user could use what the measurement leaves open (section 6); what `NoVol` means; and that a path that asks for a folder changes no mode, whatever the system answers for it (L5). (Text of 037: the last clause.) No comment says that the function, a condition of 140 or the place of the socket closes S4, and none says of macOS that the promise holds by construction. The sentence of the crate documentation in `src/lib.rs` that lists what the crate offers names the function.

## 6. What a caller may rely on

- On both systems: a link in the place of the socket never leads the change to its target (S1), and a path that names anything but a socket when it is looked at is refused by name (K2, K3, L1). After an `Err` nothing was changed (M4), so the caller has nothing to undo.
- On both systems: a path that asks for a folder, which ends in `/` or whose last part is `.` or `..`, changes no mode and is never `Ok`, whatever the system answers for it (L5). So a caller may give the function the path of an operator unchanged: a `/` at its end cannot lead the change through a link. (Text of 037: the point.)
- On Linux: nothing but a socket gets the mode, also when other processes replace the entry during the call (S2). This holds by construction. One limit stays, L-8 of section 14.
- On macOS: nothing but the socket that the look saw gets the mode. This is a measurement (S3) and not a promise of the system (S4), and nothing that the function does makes it more. Where the socket lies can: “The place of the socket” below says where it does, on what that rests, and where it does not.
- After `Ok(())` a caller that needs to know what the path names now looks itself (S5). `Listener::bind` does, in its step 6.

### What stays open on macOS, exactly

For the mode to land on an entry that is not the socket, all of this has to come together:

1. *The moment.* The entry comes to stand under the path that the system builds for the socket, between the two steps inside the one call of the system (S4). No measurement has met that moment (section 2.3; the end of section 2.4).
2. *The path that the system builds.* Which path that is, is the system’s choice and not the caller’s. On APFS it was the first name of the socket, which is the path at which it was bound, in every one of 712 909 questions of design review 2 (`fsgetpath`), while other names of the socket were made, looked at and replaced. That is measured and documented nowhere. On HFS+ it was not: there the system named a socket by the name that was looked at last, and after that name was gone by the newest one, never by the first. So on HFS+ a hard link of the socket in another folder moves the path that the system builds into that folder (design review 2, finding A).
3. *The right to rename.* It takes a process that may rename an entry on that path: one with the write and the search permission on the folder that holds the last name of it, or on a folder above, for the folder below. In a folder with the sticky bit a process may rename only what it owns, unless it owns the folder. That is the rule of the manual (`sticky(7)`); this design did not check it, because that needs a second user.
4. *An entry whose mode the daemon may change.* The system changes a mode only for the owner of an entry and for the user id 0. So the entry has to belong to the user of the daemon; for a daemon that runs as the user id 0, any entry will do. A process of another user can put such an entry there by moving one from a folder in which it may rename, or by exchanging a folder on the path for one that holds such an entry under the same name. Whether it can also make a hard link to a file of the daemon’s user, and to the socket of the daemon, is not checked: each needs a second user. The limit is stated as if macOS allowed both (PM13).

Who cannot use it: a process of another user that may rename nothing on the path that the system builds for the socket. On APFS that is the path of the bind. On a volume that is not APFS it is the path of the bind only as long as no other user has made a hard link of the socket.

What it would gain, by the mode that the bind asks for:

| The mode | What the other entry gets | What that gives |
| --- | --- | --- |
| `0o666`, for `SocketAccess::Everyone` | Read and write for every user | Every user of the machine can read and write an entry of the daemon’s user, such as a state file or a secrets file |
| A mode for a group, such as `0o660`; no caller of the first version asks for one | Read and write for the group of that entry | The members of that group, which need not be the group of the socket |
| `0o600`, for `SocketAccess::Owner` | Bits are taken away and none is given | Nothing is opened. The entry may stop working: a folder loses its search bits and a program its execute bits, for the owner too |

In no row the target of a symbolic link (S1).

### The place of the socket

The function gets one path for one call and looks at no folder. Who chose the path answers for the place. This part says what a place has to be like, what such a place gives on each system and what it does not give, and what 300 and 232 must hold. How they check it is their design and is not decided here.

**The condition.** A place is *closed* when nobody but the user of the daemon and the user id 0 can rename, remove or replace an entry that the system passes while it resolves the socket path **as it is configured**. Those entries are the socket file, every folder above it up to `/`, every symbolic link that the system follows on the way, and every folder and link that it passes for what such a link leads to. The bind and the change of the mode are made with the path that was checked.

It is F19 of design review 2 of 140, which named it as a rule for where a socket may lie, for `Owner` as much as for `Everyone`, and for a reason that needs no race and holds on both systems: who can rename the folder of the socket puts a socket of its own there, and the clients talk to it. Two shorter forms of it are not enough, and this design named each of them once:

- *The folder of the socket alone*, which is condition 4 of 140, section 14: iteration 1. Design review 1 showed otherwise, with the swap of a folder above (Q27).
- *The canonical folder of the socket and the folders above it:* iteration 2. A folder that holds a symbolic link of the configured path is none of them. Who can write it gives the name of the link to another link after the check, and the bind then makes the socket in a folder of that user’s choice. Design review 2 ran it (its finding A).

**What a check can read with `std`,** as the least that it looks at and not as its design: a folder lets nobody else rename in it when its owner (`MetadataExt::uid`) is the user id 0 or the user of the daemon and its mode has no write bit for the group and none for others (`mode() & 0o022 == 0`); or when it has such a bit together with the sticky bit (`mode() & 0o1000`), its owner is one of the two, and the entry of the path directly below it is owned by one of the two. `/tmp` is such a folder on both systems.

**What such a reading cannot see.** Where this specification says what a closed place gives, it means a place that is closed in fact. A reading of owners and modes is less than that in three ways:

- An access control list on a folder can give another user the right that the mode withholds (140, F19).
- On a volume that is mounted with its owners ignored (`noowners`), as disk images and external disks are on macOS without being asked, the owners and modes that are read bind nobody. This is from the manual of `mount` and was not checked: it needs a second user.
- The clause for the sticky bit rests on the rule of the manual, which is unchecked (point 3 above).

**What a closed place gives, and what it does not.**

| Where | What a place that is closed in fact gives | What it does not give |
| --- | --- | --- |
| Both systems | No other user puts a socket of its own at the path for the clients to talk to (140, F19), and none leads the bind into another folder by replacing a link of the path | Nothing about the mode: this row is about where the bind lands and whose socket the clients reach |
| Linux | L-8 cannot be set off by another user: the link that would have to be replaced during the call is one that only the two trusted users can replace | Nothing is missing. S2 holds by construction with or without the place |
| macOS, the socket on an APFS volume | No other user can put an entry under the path that the system builds for the socket: that path is the path of the bind (point 2), and on it nobody else can rename. The moment of S4 is then of no use to another user, whether the system has it or not | A promise of the system. It rests on one fact that is measured and not documented: that APFS names a socket by its first name. With that fact the promise holds by the place; without it, by the measurement of S3 |
| macOS, the socket on a volume that is not APFS; measured on HFS+ | Nothing that this specification claims. For a socket that no other user can reach, which is one bound with `Owner` in a folder that other users cannot search, nobody reaches the socket to make a link of it, so the path that the system builds should stay the path of the bind, as on APFS (design review 2, its point 1). That is reasoning from the rule that a link needs a way to the entry. It was not run, because it needs a second user, and it is not claimed | For a socket that other users can reach, which every socket bound with `Everyone` is: nothing beyond the measurement. A user who makes a hard link of the socket in a folder of its own moves the path that the system builds into that folder, and there it may rename as it likes (point 2; as if macOS allowed such a link, PM13). That no other entry gets the mode is then a measurement alone: on HFS+ never another entry in 6 000 000 calls of this design (Q29) and in 26 900 000 of design review 2, 25 317 998 of them changes by number, with no look before, under exactly such moving links |

So this specification does not say that the place of the socket closes S4, and no text of the task may say it. What it says is this. On Linux the function needs no place for its own promise. On macOS “nothing but the socket gets the mode” is a measurement everywhere. This specification claims more than the measurement in one case only: the socket lies on an APFS volume, in a place that is closed in fact, which includes that its path has no symbolic link that another user can replace; and there the claim rests on the one measured fact of the table. On a volume that is not APFS it claims the measurement and no more.

**What 300 and 232 must hold.** The two paragraphs are written to be copied to the board as they stand.

> **300.** Condition 3 of 140, section 14, is met by 018 together with `api-socket-mode`, not by 018 alone. Before the bind, for `Owner` as for `Everyone`, check the place of the socket (018, section 6): nobody but the user id 0 and the user of the daemon can rename, remove or replace an entry that the system passes when it resolves the socket path as it is configured, the folders that hold a symbolic link on the way included. At the least, every folder on that way belongs to one of the two and has no write bit for the group or for others, or has the sticky bit, belongs to one of the two, and the entry of the path below it belongs to one of the two. Bind at the path that was checked. Say what the check does not see: an access control list, a volume that ignores its owners, and that the clause for the sticky bit rests on the manual. On macOS do not bind with `Everyone` where the check fails. On macOS on a volume that is not APFS the place adds nothing for a socket that other users can reach, and that no other entry gets the mode is a measurement alone: whether `Everyone` is allowed there is a question for the person (018, PM14), and refusing it needs a function of `pero-platform` that names the kind of a volume, which is a task of its own. `NoProc` and `NoVol` end the bind with either mode; the remedy for `NoVol` is a socket path on a local APFS volume, which the setting of the socket path allows.

> **232.** Put the socket of an installed service into a place that is closed in the words of 018, section 6: nobody but the user id 0 and the user of the service can rename, remove or replace an entry that the system passes when it resolves the socket path, the folders that hold a symbolic link on the way included. On macOS put it on a local APFS volume; on a volume that is not APFS a socket that is open to every user has the promise of `set_socket_mode` as a measurement alone (018, PM14). Say all of this where a person reads it, with the remedy for the error `NoVol`: a socket path on a local APFS volume. On Linux the unit keeps `/proc` in the view of the daemon.

**What stays open, for the person** (PM14): a socket that is open to every user on a Mac whose socket lies on a volume that is not APFS. There the promise of the function is a measurement, and no place makes it more. Two answers are possible, and neither is taken here:

- *Refuse it.* 300 does not bind with `Everyone` on such a volume. That needs a function of `pero-platform` that names the kind of a volume. It is a task of its own, and it is proposed only when the person chooses this answer.
- *Allow it on the measurement:* no other entry got the mode in any run of this design and of its two reviews (L-1).

This task builds nothing for either answer. The design of 300 takes the question to the person. What holds meanwhile is the floor of the paragraph for 300: on macOS no `Everyone` where the check of the place fails.

## 7. How it is tested

The cases are in `test-cases.md`. These rules bind every acceptance test of the task.

- T1. The target is `tests/acceptance/tests/platform_mode/`, with a `main.rs` that lists its modules. No file of another target is changed.
- T2. A test works in a new temporary folder of its own. Outside it a test gives one path to the function: `/dev/null`, asked for the mode that it has (case 13), so that no answer of the function could change it. No test changes a mode outside its folder.
- T3. *Short paths.* The path of a socket is limited to about 104 bytes on macOS and 108 on Linux. The folder of a test is `tempfile::tempdir()`; when its path is longer than 80 bytes it is dropped and `tempfile::tempdir_in("/tmp")` is taken; when that path is longer than 80 bytes too, the case fails and names the length. The names below it are short: the longest path of a bind in the cases is the folder and 4 bytes. The path is used as it is and not made canonical.
- T4. No test sleeps, reads the time, sets a timeout of its own or asserts how long something took. A call whose path names a named pipe, and the reader of a swap, run on a thread that is never joined, and the test waits for the result with `pero_acceptance::wait_for`, whose watchdog only ends a failing test.
- T5. Both systems run every case, with the same expectation. There are three exceptions, each named in its case: the number of the error in case 20, which the test learns from the system; a third answer that a swap allows on macOS (T10), and that case 50 waits for there (T9); and the number of rounds of a swap. A test asks `pero_platform::Platform::current()`; the acceptance crate has no `cfg(target_os)` and no `unsafe`.
- T6. A case that cannot establish what it needs fails with a message that says what is missing; none is skipped. The cases 6 and 19 depend on who runs them and give their verdict for an ordinary user. As the user id 0 each writes one line to standard error that says what it did not check, and asserts nothing about that one answer. No test needs the user id 0 or a second user.
- T7. A mode that takes a permission from a folder is given back by a guard, also when the test fails, so that the temporary folder can be removed. The result of the call is kept, the mode is given back, and only then is the result checked.
- T8. The only process that a test starts is `mkfifo`.
- T9. *The swap* (cases 23, 24 and 50). `test-cases.md` has the convention in full. In short: under one name a socket and another entry take turns, each put there by `rename` in one step, while a reader calls the function again and again and looks at the file `v` after every call. A round ends when the reader has made at least 20 000 calls, the swapper at least 1 000 moves, and each of the two answers `Ok` and the refusal of the other entry was seen at least once. A case is 20 rounds on Linux and 2 on macOS, each in a folder of its own. In the cases 23 and 24 the socket keeps a second name for the whole round. In case 50 it has none: the swapper binds a new socket for every turn, so the other entry takes the only name of a socket away, and on macOS a round ends only when the answer of E6 was seen at least once as well.
- T10. *What counts as wrong in a swap,* on both systems and in every swap case. (1) An answer that is not allowed. Allowed are `Ok`, the refusal of the other entry, and on macOS also `Io` with the kind `NotFound` (E6). (2) The file `v` with another mode than `0o644` after any call. (3) In the cases 23 and 24, the socket without the mode that was asked for when the round ends; case 50 keeps no socket that could be read then. (4) A swapper that ends with an error or before the reader. (5) A reader that does not end, which the watchdog reports: a call that never returned, or an answer that never came.
- T11. *A failure of a swap case is not rerun.* A failure of the kinds (1), (2) and (3) names the answer or the mode and the number of the call, and it is a fault of the function or a wrong expectation of the case: a finding, never a flaky test, and not rerun until it passes. It goes back to design with the output of the run. A failure of the kind (4) names no answer and is a finding against the test support; it is not rerun to make it pass either. The one failure that may be rerun once, and is recorded, is a watchdog whose output shows that a floor was not reached and that none of the counts which the round waits for is zero: the machine was too slow for the floors. A round waits for the calls, the moves, the answers `Ok` and the refusal, and in case 50 on macOS the answer of E6. A watchdog with one of these at zero is an answer that never came, and it is a finding. This is the standing rule of 135 and 026.
- T12. *No case passes by counting.* Every case of kind A asserts what its row expects, on both systems. The numbers in the line of a swap case say what the reader did; none of them counts something that the case did not check. The only answers that a case may leave unchecked are the two that depend on the user id 0 (T6), and the case then says so in a line on standard error. A run as an ordinary user writes no such line.

What no acceptance test can show, and what shows it instead:

| What | Why not | Shown by |
| --- | --- | --- |
| `NoProc` from the function itself (E3) | A root without `/proc` needs a `chroot`, and that needs the user id 0 | Unit tests of the Linux change with a folder in the place of `/proc` (cases 27 to 29), the text (case 2), reading (case 37), and the measurement Q9 |
| `NoVol` from the function itself (E5) | Every volume that can hold a socket answers by number (Q22) | A unit test of the macOS change with a folder in the place of `/.vol`, and with the device number 0 (case 33), the text (case 2), reading (case 36), and the measurement Q23 |
| The moment of S4 | It lies inside one call of the system, and no measurement has met it | Nothing. That no other entry gets the mode (S3) is shown by the cases 23, 24 and 50 and by the measurements Q28 and Q29 |
| That “not found” is no answer for a socket that keeps a name (E6) | On HFS+ it is one (L-4), and a test cannot name the kind of its volume without platform code. So the cases 23 and 24 allow the answer on macOS | The bound of case 46, on a Mac whose folders for the tests are on APFS, and of case 48 on Linux, where the cases themselves refuse the answer |
| `AT_SYMLINK_NOFOLLOW` in the call by number (R5, step 4) | The function gives the call the number of a socket. A symbolic link stands where the call looks only in the moment of S4 or when a number is given twice (L-3) | The unit case 51, which gives the call the number of a link, and reading (case 36) |
| The acceptance cases on a volume of macOS that is not APFS | A test takes its folder from the system, and that folder is on APFS on a Mac of today | Nothing; section 16 |
| A swap by an exchange in one step, of a name or of a folder (Q28, Q30) | The exchange is a foreign call, and the acceptance crate forbids `unsafe` | The measurements Q28 and Q30. The cases 23, 24 and 50 make the swaps that `std` can make |
| An entry of another user (`Io` with `PermissionDenied` from the change) | Needs a second user | Nothing; section 16 |
| `EntryKind::Other` (K3) | No such entry can be made on a volume of Linux or macOS, and `std` gives no way to build its file type | Reading (case 37) |
| That nothing is opened (K3, M3) | A test cannot see the calls of the system | Reading (case 37); case 12 fails by the watchdog if a pipe is opened in a way that waits |
| That no descriptor outlives the call (M6) | A test cannot count the descriptors of its process without platform code | Reading alone (case 41) |
| S2 beyond the number of rounds | A race is shown by number only | Cases 23, 24 and 50, the measurements Q18 and Q30, and reading (case 37) |

## 8. The documentation comment of `open_regular`

This is the duty that 136 handed on (its sections 8.5 and 13; design review 1 of 136). It is a change of a comment only: no code, no type and no behaviour of `open_regular` changes.

In `crates/pero-platform/src/open.rs`, in the documentation comment of `open_regular`, the third limit is replaced. The old text, from “- On Linux, a symbolic link on the path” to “meets none of this.”, goes:

```text
/// - On Linux, a symbolic link on the path that is replaced by another during the call can
///   lead the system astray for that one call. Seen: when the last part of the path is such
///   a link and is followed, the call can be `NotRegular` with [`EntryKind::Folder`] although
///   the path names no folder before or after; nothing is handed out then. Not seen, and
///   read from the sources of Linux: a link that is removed does the same, and when such a
///   link stands for a folder above the last part, the system can look the rest of the path
///   up from the folder that holds the link or from `/`, and the call is then an `Io` of the
///   kind `NotFound`, another refusal, or an `Ok` of the file that has that name there. The
///   function cannot tell: it reports the file that the system opened. Replacing the file
///   itself by a rename, and replacing or removing no link on its path, meets none of this.
```

The new text takes its place, exactly as it stands in section 8.5 of `tasks/136-config-open/spec.md`, with its line breaks:

```text
/// - On Linux, a symbolic link on the path that is replaced by another during the call can
///   lead the system astray for that one call. Seen, on ext4: when the last part of the path
///   is such a link and is followed, the call can be `NotRegular` with [`EntryKind::Folder`]
///   although the path names no folder before or after; nothing is handed out then. And when
///   such a link stands for a folder above the last part, the system can look the rest of
///   the path up from the folder that holds the link or from `/`, and the call is then an
///   `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name
///   there. Read from the sources of Linux and not seen: a link that is removed does the
///   same. The function cannot tell: it reports the file that the system opened. A path
///   without a symbolic link meets none of this, and neither does replacing the file itself
///   by a rename. A caller that must read through a link that is replaced reads every link
///   itself, with `std::fs::read_link`, and calls with a path that holds none and with
///   [`LastLink::Refuse`], as the reads of `pero-config` do.
```

- C1. After the task the comment of `open_regular` holds the thirteen lines above, one after the other, and neither the text `Not seen, and` nor the text `replacing or removing no link on its path`.
- C2. Nothing else of `src/open.rs` changes but the one word of R6.
- C3. The last sentence of the new text names the reads of `pero-config`, which are the code of 136. 136 is merged (main `3276e18`), so the text is true on main, and the branch of this task gets that code when it is updated with main, which the session that publishes the task does in any case. Nothing waits for it, and no case checks an order. Main has not changed `crates/pero-platform` since this branch was made, so the old text above is the text of main too.

028 will change the last sentence once more, to name its own function in the place of the reads of `pero-config` (136, section 8.5). So the frozen case 25 fixes the first ten lines, which that change does not touch, and the reviewer reads the last three (case 40).

## 9. The private shape

These statements are for the developer and the code reviewer. They are not behaviour, and no acceptance test rests on them. The prototype of section 2.3 has this shape.

- R1. `src/mode.rs` holds `SocketModeError` and `set_socket_mode`. The function checks the mode (B1); for a path that asks for a folder it answers by itself and does not call the system part (L5), through the private functions `set_with` and `folder_answer` that section 7.3 of `tasks/037-platform-mode-slash-macos-26/spec.md` binds (text of 037: this clause); for every other path it calls `crate::sys::set_socket_mode(path, mode)` and turns its failure into the error: it adds the path, keeps the source of `Io`, `NoProc` and `NoVol`, and turns a file type that is a regular file into `RegularFile` and every other file type into `NotASocket` with `EntryKind::of`.
- R2. `src/sys/mod.rs` gets the private type of the failure and the function that chooses by system:

  ```rust
  /// Why the system part did not set the mode of a socket.
  #[derive(Debug)]
  pub(crate) enum SocketModeFailure {
      /// The system refused the look or the change.
      Io(io::Error),
      /// The entry is not a socket; this is what the system calls it.
      NotASocket(std::fs::FileType),
      /// The change through `/proc/self/fd` found no `/proc`. Linux only.
      NoProc(io::Error),
      /// The change through `/.vol` found no volume with the number. macOS only.
      NoVol(io::Error),
  }

  pub(crate) fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeFailure>;
  ```

  On macOS no code outside the tests builds `NoProc`, and on Linux none builds `NoVol`. Each of the two variants carries `#[allow(dead_code, reason = "…")]` with the reason written out, as `src/group.rs` does for the variant that only one system builds.
- R3. *Linux*, in `src/sys/linux.rs`, without `unsafe`:
  1. The handle: `OpenOptions::new().read(true).custom_flags(libc::O_PATH | libc::O_NOFOLLOW).open(path)`. An error is `Io`.
  2. The kind: `handle.metadata()`. An error is `Io`. A file type that is not a socket is `NotASocket` with that file type.
  3. The change: `proc_fd::set_mode(Path::new("/proc"), &handle, mode)`. The handle lives until the change has returned and is closed when the function returns.
- R4. `src/sys/proc_fd.rs` is new and is compiled under `cfg(any(target_os = "linux", test))`, as `procfs.rs` is, so that its unit tests run on macOS too. It holds no `unsafe` and no `libc::`:

  ```rust
  /// Sets the mode of the entry that `handle` holds, through the name of the handle below
  /// `proc_root`: `<proc_root>/self/fd/<n>`.
  pub(super) fn set_mode(proc_root: &Path, handle: &File, mode: u32) -> Result<(), SocketModeFailure>;
  ```

  It calls `std::fs::set_permissions` on that path. An error of the kind `NotFound` or `NotADirectory` is `NoProc`; every other error is `Io`. `std` repeats a call that a signal interrupted.
- R5. *macOS*, in `src/sys/macos.rs`:
  1. The look: `std::fs::symlink_metadata(path)`. An error is `Io`. A file type that is not a socket is `NotASocket` with that file type. The path that was given is not used again after this step.
  2. The change, in a private function that is given the folder which finds entries by number, as `proc_fd::set_mode` is given the folder of `/proc`, so that a unit test can put another folder in its place:

     ```rust
     /// Sets the mode of the entry with the number `number` on the volume `device`, found
     /// through `vol_root`, which is `/.vol` on a real system.
     fn change_by_number(vol_root: &Path, device: u64, number: u64, mode: u32) -> Result<(), SocketModeFailure>;
     ```

     It is called with `Path::new("/.vol")` and with `dev()` and `ino()` of the answer of step 1, as `MetadataExt` gives them. The path of the change is `<vol_root>/<device>/<number>`, both numbers in decimal.
  3. That path as a `CString` and the mode as `libc::mode_t`, each with a conversion whose failure is `Io` with the kind `InvalidInput`; neither can fail after step 1 and B1, and neither is unwrapped.
  4. The one foreign call, `libc::fchmodat(libc::AT_FDCWD, path, mode, libc::AT_SYMLINK_NOFOLLOW)`, repeated while its error has the kind `Interrupted`. The error is taken from `errno` directly after the call.
  5. An error of the kind `NotFound`: one more look, `std::fs::symlink_metadata` of `<vol_root>/<device>/@`. When it succeeds, the answer is `Io` with the error of the change (E6); when it fails, whatever its error, the answer is `NoVol` with the error of the change (E5). Any other error of the change is `Io`.
- R6. `EntryKind::of` in `src/open.rs` becomes `pub(crate)`. Nothing else of that file changes but the comment of section 8. From 037 on `asks_for_a_folder` and `NOT_A_FOLDER` of that file are `pub(crate)` as well, and `src/mode.rs` uses them. (Text of 037: the last sentence.)
- R7. No number of a flag is written anywhere: the four constants are named through `libc`. The text `/.vol` is written once, as a constant.

### What makes the foreign call sound

The row that this task adds to the table of 014 (its section 9). The three conditions of that table hold for it too. `tasks/014-platform/spec.md` is not changed; the `// SAFETY:` comment of the block names the conditions of this row (014, L2).

| Call | What holds when the call is made | What holds when its result is read |
| --- | --- | --- |
| `fchmodat`, on macOS | The second argument points to a zero-terminated string made from the path by number, a local `CString` that lives until the call has returned. The other three arguments are integers: `AT_FDCWD`, the mode and `AT_SYMLINK_NOFOLLOW`. The call writes into no memory of the caller | Only the return value is read. After -1 the error is taken from `errno` directly after the call |

## 10. Files and the crate

The task owns `pero-platform`. It may touch:

| File | Change |
| --- | --- |
| `crates/pero-platform/src/mode.rs` | New: R1, with the unit test of the mapping |
| `crates/pero-platform/src/lib.rs` | `mod mode;`, the two names at the root, the sentence of the crate documentation (W5) |
| `crates/pero-platform/src/open.rs` | The comment of section 8; `pub(crate)` on `EntryKind::of` (R6) |
| `crates/pero-platform/src/sys/mod.rs` | R2, and the module `proc_fd` |
| `crates/pero-platform/src/sys/linux.rs` | R3 |
| `crates/pero-platform/src/sys/macos.rs` | R5, with its unit tests, which run on macOS |
| `crates/pero-platform/src/sys/proc_fd.rs` | New: R4, with its unit tests |
| `tests/acceptance/tests/platform_mode/` | New, by the acceptance test author |
| `tasks/018-platform-mode-nofollow/` | The files of the roles |
| `docs/open-questions.md` | The section of this task |

It does not touch: any `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `pero-contracts`, `pero-api`, any other crate, any other acceptance target, and `tasks/014-platform/spec.md`.

Size, from the prototype: about 240 lines of product code with few comments, about 220 lines of unit tests and about 700 lines of acceptance tests. It fits one pull request that a reviewer reads in one session. There is no split.

## 11. Dependencies, `unsafe` and cost

- No new dependency (D12).
- One new `unsafe` block, on macOS only (W3), as in iteration 1: the change by the number is the same foreign call with another path. The Linux way is `std` alone.
- No allocation beyond the path strings of the calls, no thread, no state that is kept. On Linux one descriptor is open for the time of the call. On macOS the change by the number took 0.9 µs more than the change by the path, of about 11 µs (Q26). The lightness budget is not touched: the function is called once, at the bind.

## 12. Split and tasks elsewhere

No split.

One task follows from this one, and the main session places it. It is the task that F22 of design review 2 of 140 asks for:

| Id | Part and crate | Scope | Depends on | Waited for by |
| --- | --- | --- | --- | --- |
| An id of the API part that the main session chooses (150 to 159 are taken); the name `api-socket-mode` | API, `pero-api` | `Listener::bind` changes the mode of the socket file with `pero_platform::set_socket_mode`, as below | 018 | 300, before it may bind with `Everyone` |

What that task must call and what it must check:

1. **The call.** In `crates/pero-api/src/server/socket.rs`, step 5 of `Listener::bind`, `std::fs::set_permissions(&socket, Permissions::from_mode(access.mode()))` becomes `pero_platform::set_socket_mode(&socket, access.mode())`. Both values of `SocketAccess::mode()`, `0o600` and `0o666`, are modes that B1 accepts. `pero-api` already depends on `pero-platform`.
2. **The error.** `BindError::Permissions { socket, source }` has a `source` of the type `std::io::Error` today (150, `BindError`; `crates/pero-api/src/server/socket.rs`). `SocketModeError` is not that type. The design of that task decides between a `source` of the type `SocketModeError`, which changes a public type of 150 through its own specification review, and keeping the type with the error wrapped by `std::io::Error::other`. No frozen test of 150 builds or matches that variant.
3. **What is removed after a failure.** Today the bind removes the path after a failed change, as “the file of step 4, which this call created a moment ago”, without a look. After `NotASocket` or `RegularFile` the path does not name that socket any more: somebody put another entry there, and the bind must not remove it. After `Io`, `NoProc` or `NoVol` the path may or may not name it still. That design decides whether the bind then removes anything; if it does, it looks first, without following a link, and removes nothing but a socket, as `remove_unused_socket` does for a file that a daemon left. One more case is its to decide, from finding 5 of design review 1: on macOS a `bind` whose path ends in a symbolic link that leads to nothing creates the socket where the link leads, where Linux refuses with the error 98 (a link to a file, and a hard link, are refused on both systems, with 98 on Linux and 48 on macOS). The path then names the link, `set_socket_mode` answers `NotASocket` with `EntryKind::Link`, and the bind fails, as it should; the socket that was created lies elsewhere, and the bind does not remove anything through the link.
4. **The look afterwards.** Step 6 already looks at the path without following a link. Today an entry that is not a socket only leaves the identity empty, and the mode is not looked at. For `Everyone` the bind should fail unless that look finds a socket whose permission bits are exactly `access.mode()`. `Ok(())` says that a socket which the path named during the call got the mode (S5); this look says whether the path names such a socket now, on both systems.
5. **The cases.** A link in the place of the new socket, to a file of the test, leaves the file with its mode and fails the bind; the frozen cases of 150 pass unchanged.
6. **What it does not do.** The conditions 1, 2 and 4 of 140, section 14, the place of the socket and the question of a volume that is not APFS (section 6, PM14) stay 300’s. 300 does not bind with `Everyone` on the strength of this task alone.

## 13. Notes for other tasks

- **300.** Three things. The paragraph for the board is in section 6, “What 300 and 232 must hold”; this is the same in more words.
  1. Condition 3 of 140, section 14, is met by 018 together with the task of section 12, not by 018 alone: until `Listener::bind` calls the function, the mode is changed by a call that follows a link.
  2. *The place of the socket* is yours to hold, before the bind and for `Owner` as for `Everyone`. Section 6 has what must hold, what a closed place gives on each system and what it does not, and what a reading of owners and modes cannot see: an access control list, a volume that ignores its owners, and a sticky clause that rests on the manual. It takes the place of the one folder that condition 4 looks at, and it counts the folders that hold a symbolic link of the path as it is configured; bind at the path that you checked. On both systems it is what keeps another user from putting a socket of its own at the path (140, F19). It does not turn the promise of this function on macOS into one that holds by construction. On an APFS volume, in a place that is closed in fact, the promise holds by the place and by one measured fact. On a volume that is not APFS it is a measurement alone for a socket that other users can reach, and whether a daemon binds with `Everyone` there is the question PM14, which your design takes to the person. What a daemon does when its place fails is yours to decide with 133, with the floor that on macOS it does not bind with `Everyone`.
  3. A daemon that cannot have its socket changed cannot bind, with either mode: on Linux in a root without `/proc` (`NoProc`), on macOS on a volume that does not answer by number (`NoVol`). Of the volumes that were tried, none that could hold a socket was such a volume (Q22); a network volume was not tried. Both errors say so by name. *The remedy for `NoVol`* is another place for the socket: the socket path is a setting of its own (concept, “Layout on disk and configuration”), `pero-config` accepts a socket outside the three roots, and a local APFS volume answers by number. Say it where the person reads the error. One more answer ends a bind on HFS+, `Io` with `NotFound` for a socket that is there (L-4); nothing is changed then either.
- **232-ops-install.** The paragraph for the board is in section 6. In more words: put the socket of an installed service into a place that is closed in the words of that section, which is more than the folder that condition 4 of 140 names and counts the folders that hold a symbolic link of the path. On macOS put it on a local APFS volume: there a closed place makes the promise of this function more than a measurement, and on another volume it does not for a socket that is open to every user (PM14). Say so where a person reads it, with the remedy for `NoVol`, which is the same: a socket path on a local APFS volume. A service that runs the daemon on Linux needs `/proc` in the view of the daemon; the units of systemd give it unless they are told otherwise.
- **028-platform-link-walk.** `set_socket_mode` follows links above the last component (D4). When the walk exists, a caller that wants none calls the walk first; nothing of this function has to change for it. You change the last sentence of the comment of section 8 and, if you change any of its first ten lines, the frozen case 25 through your specification review. `EntryKind::of` is `pub(crate)` from this task on.
- **029-platform-write-atomic-new-file.** Nothing of this task touches `src/fs.rs`.
- **The acceptance test author of this task.** The harness has no helper for a short temporary folder outside the sandbox; T3 is small enough to live in the support module of the target.

## 14. Known limits

- **L-1. macOS: by measurement, not by construction.** S4. By the sources of the kernel, an entry that is put under the path that the system builds for the socket, inside the one call of the change, would get the mode. It was never met: not in 64 000 000 calls of this design under four kinds of swap, not in 126 200 000 calls of design review 1 (Q28), and not in 117 400 000 calls on APFS and 26 900 000 on HFS+ of design review 2, which looked for it with a path as deep as the system allows, a busy folder and moving links of the socket. Nothing that the function does closes it, and nothing closes it everywhere. Section 6 says who could use it, what they would gain for `Owner`, for a group and for `Everyone`, and what the place of the socket takes away: on an APFS volume, in a place that is closed in fact, the use of it by another user, resting on one measured fact; on a volume that is not APFS nothing, for a socket that other users can reach (PM14). The target of a symbolic link is never reached (S1).
- **L-2. macOS: the paths by number are a mechanism that the kernel calls legacy.** Section 2.4, point 6. If a later macOS drops them, or on a volume that does not answer by number, the function fails with `NoVol` and changes nothing, and with the task of section 12 no daemon binds there until its socket is moved to a volume that answers (section 13, 300, point 3). It would show at once: every case of this task that changes a socket fails on such a system. They are in the sources since 2007 and were measured on macOS 27.3.1 alone (section 16).
- **L-3. macOS: a number that is given twice.** An entry that is removed after the look, and whose number the volume gives to a new entry before the change, would be the entry that is changed. The new entry would have to be one whose mode the daemon may change (section 6, point 4), made in that moment. By its documentation APFS gives a number once; HFS+ may give one again after it has given 2^32. Not measured.
- **L-4. macOS: “not found” for a socket that is there.** On HFS+ a socket that still has a name can be answered as not found while another name of it is being replaced or moved (E6). In the order of this function that was rare, 871 times in 6 000 000 calls (Q29) and 721 times in 938 978 of design review 2; for a change by number with no look before it, it was the usual answer. Nothing is changed then, and a bind that gets the answer fails. So on HFS+ a user who can make a hard link of the socket and move that link at the moment of the bind can make the bind fail. By P7 a link of the socket in a folder that the daemon may not search may do the same; that was not run. Both rest on the unchecked fact that macOS lets a user make a link of the socket of another user (PM13). On APFS the answer never came for a socket that kept a name: not in 64 000 000 calls of this design (Q28), not in 104 260 501 of design review 2, and not in 14 056 924 calls of the cases 23 and 24 in the prototype of iteration 3.
- **L-5. macOS: the real path must be open to the process** (P7). And, by the sources and not measured: a process whose root was changed finds by number only what lies below its root (section 2.4, point 5); for a socket outside it the answer would be `NoVol` or `Io`, and nothing is changed.
- **L-6. Linux without `/proc`.** The function fails with `NoProc` and changes nothing. With the task of section 12 such a daemon cannot bind at all, because `Owner` goes through the same call.
- **L-7. Linux before 3.6.** The question to the handle fails there, so the function returns `Io` and changes nothing. Read from the manual, not measured; no distribution in support has such a kernel.
- **L-8. Linux: a symbolic link in a folder above that is replaced during the call.** The open of the handle resolves the path as any open does, so the third limit of `open_regular` holds for it too (section 8; seen by 136 on ext4): the system can then look the rest of the path up from the folder that holds the link, or from `/`. The entry that the handle gets is judged all the same, so nothing but a socket gets the mode (S2); it can be a socket that the path never named, when one of the daemon’s user has the same name there. Not measured for this function. Who can replace a link on the path can also lead the path to any folder without a race. A place that is closed in fact takes both away from other users, because its condition counts the folders that hold a link of the path as it is configured (section 6). The canonical folders alone, which iteration 2 named, do not.
- **L-9. Links above are followed** (D4).
- **L-10. The function sets the mode and nothing else.** It sets no owner and no group and looks at no access control list. A socket file that is to be open to a group needs more than this function; nothing in the first version asks for it.
- **L-11. `Ok` is a statement about a moment** (S5).
- **L-12. The `Io` of L5 has no number.** For a path that asks for a folder and names something that is not one, a caller that reads `raw_os_error()` to know `ENOTDIR` gets `None` where the system named the entry, and the number where the system refused. Callers compare kinds. The question of L5 is asked once and nothing is held: its answer is used to say `Folder` and for nothing else, so a system that answers it wrongly can change the name of a refusal and no mode. (Text of 037: the point.)

## 15. Assumptions, and what is for the person

They are recorded in `docs/open-questions.md` under `## 018-platform-mode-nofollow`, with the same numbers.

| # | Assumption | For the person |
| --- | --- | --- |
| PM1 | The function is for a socket only; a regular file is refused (D1) | No |
| PM2 | Links in the folders above are followed (D4) | No |
| PM3 | Linux from 3.6, with `/proc` (D7). The kernel floor of the workspace is written down nowhere | Yes: which floor holds |
| PM4 | Without `/proc` the function fails by name and has no second way through `fchmodat2` (D5) | Only if a daemon without `/proc` is wanted |
| PM5 | On macOS the mode is changed by the number of the entry, through `/.vol` (D6). That no other entry gets the mode holds by measurement and not by construction (S3, S4), and nothing in the function makes it more. Where the place of the socket does, and where it does not, is in section 6 (PM12, PM14). The socket is not created with its mode (D16), and `AT_UNIQUE` is not used (D11) | No question here; the question is PM14. A note: the one way that is exact by construction on macOS, wherever the socket lies, is the mode mask around the bind, with the costs of D16 |
| PM6 | A mode is the nine permission bits (D8) | No |
| PM7 | Nothing is returned on success (D10) | No |
| PM8 | As the user id 0 the cases 6 and 19 assert nothing about the one answer that depends on the user (T6) | No |
| PM9 | The swap is tested by number: 20 rounds on Linux, 2 on macOS, and every swap case checks the file on both systems (D14, T10) | No |
| PM10 | The comment of `open_regular` is carried by this task; 136 is merged (section 8) | No |
| PM11 | The call in `pero-api` is a task of its own, placed by the main session (section 12) | No |
| PM12 | The place of the socket is a condition that 300 and 232 hold, for `Owner` as for `Everyone`: nobody but the user of the daemon and the user id 0 can rename, remove or replace an entry that the system passes when it resolves the socket path as it is configured, the folders that hold a link included (section 6). On both systems it keeps another user from putting a socket of its own at the path. It does not close S4: on macOS the specification claims more than the measurement only for a socket on an APFS volume, in a place that is closed in fact, and there by one measured fact | No; the main session gives the two paragraphs of section 6 to the two tasks |
| PM13 | Three facts are unchecked, because each needs a second user: whether macOS lets a user make a hard link to a file of another user, whether it lets a user make one to a socket of another user, and the rule of the sticky bit. Statements rest on them and say so: the limit of section 6 is stated as if both links were allowed, what holds on a volume that is not APFS rests on the link to the socket (section 6, L-4, PM14), and the sticky clause is named where it is used. Unchecked too, and from the manual of `mount`: that a volume which ignores its owners binds nobody by the owners that a check reads | Only if the person wants them checked: one command each, as a second user |
| PM14 | On a Mac whose socket lies on a volume that is not APFS, that no other entry gets the mode is a measurement alone for a socket that other users can reach, and no place makes it more (section 6). This task builds nothing for it: no function that names the kind of a volume. The design of 300 takes the question up | Yes: is `Everyone` wanted on a Mac whose socket lies on a volume that is not APFS? If not, 300 refuses it there, and that needs one small function of `pero-platform`, a task of its own. It need not be answered before 018 is developed |

## 16. Not verified

| What | Why | What happens first |
| --- | --- | --- |
| Linux on x86_64, and the runner of GitHub | The container of this machine is arm64 | The pull request check runs the target `platform_mode` there for the first time (case 49). A failure of a swap case that names an answer is not rerun (T11) |
| A kernel older than 7.0 | None at hand | The floor of D7 is from the manual of `open(2)` and from the sources of the C libraries |
| The user id 0 | No test and no probe ran as it | The cases 6 and 19 assert nothing about its answers (T6) |
| An entry of another user | Needs a second user | The expectation, from the manuals: `Io` with the kind `PermissionDenied`, and nothing changed |
| A volume that is mounted read-only | None was mounted | The expectation: `Io` with the error of the system |
| A `/proc` that is mounted with options that hide parts of it | Not run by this design. Run by design review 1 (its finding 6), on the kernel 7.0.12: with `hidepid=2`, with `subset=pid`, with both, in a new process namespace under the old `/proc`, for a process that cannot be dumped, and for a program that its user may run and not read, the change worked; with `/proc` unmounted, or that of another process namespace, it failed with the error 2, which is `NoProc`, and the socket kept its mode | Security modules that restrict `/proc` were not tried; where the change fails, nothing is changed |
| macOS other than 27.3.1 | None at hand | The paths by number are in the sources of the kernel since Mac OS X 10.5 (section 2.4); `fchmodat` with `AT_SYMLINK_NOFOLLOW` is in the manuals since 10.10. The nightly check runs whatever macOS its runner has |
| macOS on x86_64 | None at hand | The nightly check, if its runner is one |
| Volumes of macOS that were not at hand: a network volume (NFS, SMB), a volume of another vendor | Not tried, by this design and by both reviews: a server for them needs the user id 0 | Where the volume does not answer by number: `NoVol`, and nothing changed (E5). The socket then goes to a local APFS volume (section 13, 300, point 3) |
| A process of macOS whose root was changed | Needs the user id 0 | L-5, from the sources |
| Whether macOS lets a user make a hard link to a file, and to a socket, of another user; the rule of the sticky bit; what a volume that ignores its owners lets another user do | Each needs a second user | Section 6 states the limit as if both links were allowed, and names the other two where it uses them (PM13) |
| Why no measurement met the moment of S4, and whether the sources that were read are the kernel that ran | Not known. APFS is not public, and nothing ties the sources to the kernel of macOS 27.3.1. Design review 2 looked for the moment where a two-step program beside the call was led astray in 9 to 55 of 100 calls, and the one call never was (the end of section 2.4) | S3 claims what was measured; S4 says what the sources leave open |
| The acceptance cases, and case 50 above all, on a volume of macOS that is not APFS | The folder of a test is the one of the system, which is on APFS; the folder of an image has a path longer than T3 allows | Case 50 waits on macOS for the answer of E6. That answer was measured on APFS, without a race (Q21) and in every round of the prototype (section 2.6). On a volume where it never came, the case would fail by the watchdog and say that the answer was not seen |
| `scripts/check.sh` | The design changes no code | Case 43 |
