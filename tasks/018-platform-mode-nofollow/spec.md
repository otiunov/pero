# 018-platform-mode-nofollow: specification

Design iteration 1.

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
- The four conditions under which a daemon binds with `Everyone` (140, section 14). They are 300’s. This task is condition 3 and no other.
- A change of the mode of a regular file or of a folder; a change of an owner or of a group; a socket that is created with its mode. Nothing on the board asks for them (D1).
- The link walk (`028-platform-link-walk`) and the new temporary file of `write_atomic` (`029-platform-write-atomic-new-file`). Section 13 says what this task leaves for them.
- Contracts. No contract type is changed or read.

## 2. What was measured

Nothing below is assumed: each row was run. The programs, the scripts and their output are under `target/design1-018/` of the task worktree and are not committed; `notes.md` says how each was run.

Where it ran:

- **macOS**: macOS 27.3.1 (Darwin 27.3.0), arm64, APFS, an ordinary user.
- **Linux**: kernel 7.0.12 (linuxkit), arm64, in a container of Ubuntu 26.04 with glibc 2.43, as an ordinary user (uid 1001), on three file systems: ext4, tmpfs and overlayfs. The tables of the kinds were the same on all three.

Not run: Linux on x86_64, any kernel older than 7.0, the user id 0, a second user. Section 16 lists what follows from that.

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
| Q17 | **This specification on macOS**, which is the way of Q16 | macOS | Never: 0 of 25 rounds and 4 075 061 calls. In the 20 rounds of the second run the answers were `Ok` 59 678 times and the refusal of a link 3 317 924 times, and no other | Changed in 24 of 25 rounds: 110 times in 394 465 calls in the first run, and 442 times in 2 106 966 calls in the second. The answers were `Ok` and the refusal of a regular file, and no other |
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
- macOS cannot, because it has no handle on a socket file (Q2). A look and a change stay two calls on the path (Q17).

### 2.3 The prototype

A prototype of the shape of section 9, with the cases 2 to 21, 23 and 24 of `test-cases.md` as tests of its own, passed on macOS and, in the container, on ext4, tmpfs and overlayfs: three runs on each. The lint of the workspace, with its `clippy.toml`, passed for both systems. In every run on Linux each swap case made 400 000 calls on each of the three file systems, and `v` was never changed. In the three runs on macOS a swap case made 171 179 to 213 402 calls; `v` was changed 61, 62 and 82 times in case 24 and never in case 23.

## 3. Decisions

- **D1. The function changes the mode of a socket and of nothing else.** A regular file, a folder, a named pipe, a device and a symbolic link are refused, each with a named answer. *Why:* the one caller is the bind of the socket file (150, F1, step 5; 140, section 14, condition 3). A function that changed the mode of whatever the path names would give `0o666` to a file of the daemon’s user whose hard link stands in the place of the socket, which is the fault that the task exists to close, by another door (Q15). A regular file needs no such function: `open_regular(path, LastLink::Refuse)` and `set_permissions` on the file it hands out change a mode on a handle, without a race, with what the crate has. The board line says “a file” and “for the socket file”; this is the narrower reading, and it is assumption PM1.
- **D2. `set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError>`, a plain function.** It does not wait, takes no clock and reads no time. *Why:* `CLAUDE.md`, “Clock”: a function that needs no time gets none; “Async runtime”: reading and writing small state files is done in place, and this is three calls of the system.
- **D3. A symbolic link at the last component is refused and never followed, and the target of a link is never changed, whatever the path comes to name during the call.** The caller gets `NotASocket` with `EntryKind::Link`. *Why:* condition 3 of 140, section 14, and finding 3 of code review 1 of 150. Each system gives this by a call of its own that follows no link, the open of the handle on Linux and the change itself on macOS (Q2, Q3, Q7), so it holds without a look that could be late.
- **D4. Symbolic links in the folders above the last component are followed by the system.** *Why:* as `open_regular` does (135, L3). A data root may lie behind a link, and on macOS every path under `/var` and `/tmp` does. A caller that wants no link above walks the path first; that walk is 028. Assumption PM2.
- **D5. On Linux the entry is held by a handle that opens nothing, the handle is asked for its kind, and the mode is changed through the handle, by its name in `/proc/self/fd`.** *Why:* it is the only way of section 2 in which the entry that is judged is the entry that is changed (Q18 against Q16). It opens no entry, so a named pipe, a device and a socket are not touched. It needs no `unsafe`: `std` opens with the two flags and changes a mode by a path. It is also how the C libraries themselves build `fchmodat` with `AT_SYMLINK_NOFOLLOW` on kernels before 6.6: glibc from 2.32, and musl. That is known from their sources and was not measured for this design. `fchmodat2` is not used: it cannot judge the kind (Q15), and with the handle and `AT_EMPTY_PATH` (Q8) it would be a second way for kernels from 6.6 only, with an `unsafe` block, for no gain where `/proc` is there.
- **D6. On macOS the path is asked for its kind without following a link, and the mode is then changed with `fchmodat` and `AT_SYMLINK_NOFOLLOW`.** *Why:* macOS has no handle on a socket file (Q2), so the two calls cannot be made one. The second never follows a link, so D3 holds; what does not hold is S3, a limit that section 14 states and that the caller closes with condition 4 of 140. This is the one `unsafe` block of the task: `std` has no call that changes a mode without following a link.
- **D7. Linux needs a kernel from 3.6 and a mounted `/proc`; where `/proc` is missing the function fails with the named error `NoProc` and changes nothing.** *Why:* the handle is `O_PATH`, from Linux 2.6.39, and the question to such a handle works from 3.6 (read from the manual of `open(2)`, not measured). The oldest kernel of a distribution in ordinary support is 4.18 (RHEL 8), and 3.10 of RHEL 7, which has extended support only, is above the floor too. Rust itself has asked for Linux 3.2 since its version 1.64, which was not looked up again for the pinned version; so the function raises the floor of the binary by the step from 3.2 to 3.6 at most, and by nothing that is in use. The crate already needs `/proc` on Linux: the start time of a process and the members of a process group are read there (014, 017). The floor of the workspace is written down nowhere; assumption PM3.
- **D8. A mode is the nine permission bits. Any other bit is refused before the system is asked.** *Why:* a socket file has no use for the three bits above. `SocketAccess::mode()` gives `0o600` and `0o666`. The refusal also catches most modes written without the `0o`: 600, 660 and 666 as decimal numbers all have the bit `0o1000`. And macOS cuts a value above `0o7777` without an error (Q12), so a caller would not learn of it. Assumption PM6.
- **D9. The error is `SocketModeError`, with the form of `OpenError`; `EntryKind` is reused and not changed.** `EntryKind` means “what a path names when it is not a regular file” (135) and has no value for a regular file. It gets none: a new value would change an approved type of 135 and every `match` on it. So a regular file has a variant of its own, `RegularFile`, and `NotASocket` carries an `EntryKind` that is never `Socket`. *Why:* `CLAUDE.md`, “Errors”; the board line.
- **D10. On success the function returns nothing.** *Why:* the bind looks at the socket file itself right after the change, for the identity that the stop and the check of every peer need (150, F1, step 6). An identity returned from here would be a second source of it, and on macOS it could not be that of the entry that was changed (S3). Assumption PM7.
- **D11. `AT_UNIQUE` is not used on macOS.** It would refuse an entry with more than one name and so close the hard link of S3 (Q19). It is left out because the constant is new in the SDK and is not in `libc`, so a number would stand in the code; a system that does not know the flag would need a fallback that no machine of the loop can run; it does not close a file that is moved under the name, which has one name (by what the flag is; not measured); and it refuses a socket with two names (Q10). Assumption PM5, with a question for the person.
- **D12. No new dependency.** `libc` is in the manifest since 014; its constants `O_PATH`, `O_NOFOLLOW`, `AT_FDCWD` and `AT_SYMLINK_NOFOLLOW` and the function `fchmodat` are in the version of the lock file. *Why:* `CLAUDE.md`, “Dependencies”; the frozen case 76 of 014 fixes the manifest.
- **D13. The acceptance tests are a new target, `platform_mode`.** *Why:* a case added to `platform` or `platform_open` would change a frozen `main.rs`.
- **D14. The swap is tested by number, as 135 and 026 test theirs: 20 rounds on Linux and 2 on macOS.** *Why:* a rule about two threads cannot be shown by one call. Section 7 has the rule; assumption PM9.
- **D15. The task carries the new text of the third limit of `open_regular`.** *Why:* design review 1 of 136 ruled that the next task of `pero-platform` that is published after 136 carries it (136, sections 8.5 and 13). Section 8.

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
    /// The system refused the look at the entry or the change of its mode.
    #[error("cannot change the mode of the socket {}", path.display())]
    Io {
        /// The path that was given, unchanged.
        path: PathBuf,
        /// The error of the call that failed.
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
| `Io` | `cannot change the mode of the socket /a/b` | The `source` |

Nothing else of the crate changes for a caller. `EntryKind`, `LastLink`, `OpenedFile`, `OpenError` and `open_regular` keep their form and their behaviour.

## 5. Behaviour

“The entry” is what the path names when the system resolves it without following a symbolic link at its last component. “The mode” of an entry is its twelve permission bits, `st_mode & 0o7777`. The statements M, K, L, P and B say what holds while the path names one entry for the whole call; the statements S say what holds when it comes to name another.

### The call

- M1. `set_socket_mode` checks `mode` first (B1) and asks the system only when the mode is accepted.
- M2. When the entry is a socket and the system allows the change, the mode of the entry becomes exactly `mode`, and the function returns `Ok(())`. The three bits above the nine (set-user-id, set-group-id and sticky) are cleared with it.
- M3. Nothing else is changed: not the owner or the group of the entry, not another entry of the folder, not the folder. The socket is not opened and nothing is connected to it. A listener of the socket is not disturbed: the connections it has go on, and a new connection is judged by the new mode.
- M4. An `Err` means that the call changed no mode, on both systems and whatever happens to the path meanwhile: every way to an `Err` ends before the change or is a change that the system refused.
- M5. The function does not wait for another process and makes a fixed number of calls to the system: on Linux an open that opens nothing, one question, one change and the close; on macOS one question and one change. It takes the time of the file system, so on a volume that hangs the call hangs with it. It starts no thread and no process, and it may be called on the thread of the daemon.
- M6. No descriptor of the call outlives it, also after an error.

### Kinds

- K1. A socket is every entry that the system calls a socket: one with a listener and one that no process holds any more.
- K2. A regular file: `Err(RegularFile { path })`.
- K3. A folder: `Err(NotASocket { path, kind: EntryKind::Folder })`. A named pipe: `kind: EntryKind::NamedPipe`, at once, also when no process has the pipe open; the pipe is not opened. A character device or a block device: `kind: EntryKind::Device`; the device is not opened. Anything else that is not a socket: `kind: EntryKind::Other`.
- K4. `kind` is never `EntryKind::Socket`.
- K5. A second name of a socket, made with a hard link, is the socket: the mode is set and both names show it.

### Links

- L1. A symbolic link at the last component is not followed: `Err(NotASocket { path, kind: EntryKind::Link })`, whatever the link leads to: a socket, a regular file, a folder, nothing, itself or another link. The mode of the link itself, its text and what it leads to are unchanged.
- L2. A path that ends in `/` or in `/.` does not have the link as its last component; the system resolves it, as for `LastLink::Refuse` of `open_regular`. So a link to a folder, written with `/` or `/.` at its end, is `NotASocket` with `EntryKind::Folder`, as a folder written so is. A socket, or a link to a socket, written with `/` or `/.` at its end, is `Io` with the kind `NotADirectory`.
- L3. Symbolic links in the folders above the last component are followed by the system, and `.` and `..` are resolved by it. The path is given to the system as it is: it is not made canonical and not shortened by its text.
- L4. A folder above that is a circle of links: `Io` with the error of the system for it, with its number (40 on Linux, 62 on macOS).

### The path

- P1. Nothing at the path, a missing folder above it, and the empty path: `Io` with the kind `NotFound`.
- P2. A regular file where a folder is expected: `Io` with the kind `NotADirectory`.
- P3. A path with a NUL byte: `Io` with the kind `InvalidInput` and no number of the system. The system is not asked.
- P4. A folder above that the caller may not search: `Io` with the kind `PermissionDenied`.
- P5. The folder of the socket need not be writable by the caller. Whether a mode may be changed depends on the owner of the entry, not on its folder.
- P6. A relative path is resolved by the system from the working directory of the process.

### The mode

- B1. A `mode` with any bit outside `0o777` is `Err(Mode { path, mode })`, with both values as they were given. The system is not asked, so the answer is the same whatever the path names: a socket, a link or nothing.
- B2. Every value from `0o000` to `0o777` is accepted. `0o000` is a mode like any other: no ordinary user can connect then (Q11).

### Errors

- E1. The `path` of every error is the path that was given, byte for byte.
- E2. `Io` holds the error of the call of the system that failed, unchanged, with its number: on Linux that of the open of the handle, of the question to the handle or of the change; on macOS that of the question to the path or of the change.
- E3. `NoProc` is returned on Linux, when the entry is a socket and the change through `/proc/self/fd` fails with the kind `NotFound` or `NotADirectory`: the process sees no `/proc`. Nothing is changed, and `source` is that error. An entry that is not a socket is refused by its kind before, with or without `/proc`. On macOS the function never returns `NoProc`.
- E4. The texts and the sources are those of the table of section 4.

### A path that comes to name another entry during the call

- S1. On both systems, whatever is put in the place of the entry and whenever: the function never changes the mode of what a symbolic link at the last component leads to.
- S2. On Linux the entry whose kind is judged is the entry whose mode is changed: one handle holds it for both. So only a socket ever gets the mode, and an entry that had the name before, or gets it later, is not touched. The answer is the one for the entry that the handle got: `Ok` for a socket and the refusal of K2, K3 or L1 for another entry.
- S3. On macOS the path is asked for its kind, and the mode is changed by a second call on the path. An entry that takes the name between the two gets the mode, and the function returns `Ok(())`: a symbolic link gets it as the mode of the link itself, which macOS keeps, and what the link leads to stays untouched (S1); a regular file or any other entry that was linked or moved under the name gets it as its mode. This is the known limit L-1 of section 14. An entry can take the name only through a process that may write the folder of the socket or a folder above it.
- S4. `Ok(())` says that an entry which the path named during the call has the mode. It does not say that the path still names that entry when the call returns; no function can.

### Workspace

- W1. The manifest of the crate, the root manifest and `Cargo.lock` are unchanged: no new dependency and no new feature.
- W2. `src/mode.rs` holds the public function and its error and contains none of the three texts `unsafe`, `target_os` and `libc::`, in a comment either. `src/lib.rs` holds the line `mod mode;` and gives both names at the root of the crate.
- W3. `unsafe` and every choice by system stay in `src/sys/` (014, L1 and L2). The task adds exactly one `unsafe` block, in `src/sys/macos.rs`, for the one call `fchmodat`. The Linux way has none.
- W4. `scripts/check.sh` passes, and so does the lint for the other system (014, W5). The frozen targets `platform`, `platform_group_members` and `platform_open` pass unchanged.
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5. That of `set_socket_mode` says in words of its own: that a symbolic link at the last component is refused and never followed; that links above are followed; that only a socket is changed and what each other kind gets; that the mode is the nine permission bits; that on Linux the kind and the change are those of one entry and that `/proc` is needed; and the limit S3 of macOS, with what closes it: a folder of the socket, and folders above it, that only users whom the caller trusts can write. The sentence of the crate documentation in `src/lib.rs` that lists what the crate offers names the function.

## 6. What a caller may rely on

- On both systems: a link in the place of the socket never leads the change to its target (S1), and a path that names anything but a socket when it is looked at is refused by name (K2, K3, L1).
- On Linux: nothing but a socket gets the mode, also when other processes replace the entry during the call (S2).
- On macOS that last promise holds when nobody whom the caller does not trust can replace the entry during the call: the folder of the socket and the folders above it can be written only by trusted users. For the daemon that is condition 4 of 140, section 14, which 300 checks before it binds with `Everyone`.
- After `Ok(())` a caller that needs to know what the path names now looks itself (S4). `Listener::bind` does, in its step 6.
- After an `Err` nothing was changed (M4), so the caller has nothing to undo.

## 7. How it is tested

The cases are in `test-cases.md`. These rules bind every acceptance test of the task.

- T1. The target is `tests/acceptance/tests/platform_mode/`, with a `main.rs` that lists its modules. No file of another target is changed.
- T2. A test works in a new temporary folder of its own. Outside it a test gives one path to the function: `/dev/null`, asked for the mode that it has (case 13), so that no answer of the function could change it. No test changes a mode outside its folder.
- T3. *Short paths.* The path of a socket is limited to about 104 bytes on macOS and 108 on Linux. The folder of a test is `tempfile::tempdir()`; when its path is longer than 80 bytes it is dropped and `tempfile::tempdir_in("/tmp")` is taken; when that path is longer than 80 bytes too, the case fails and names the length. The names below it are short: the longest path of a bind in the cases is the folder and 4 bytes. The path is used as it is and not made canonical.
- T4. No test sleeps, reads the time, sets a timeout of its own or asserts how long something took. A call whose path names a named pipe, and the reader of a swap, run on a thread that is never joined, and the test waits for the result with `pero_acceptance::wait_for`, whose watchdog only ends a failing test.
- T5. Both systems run every case, with the same expectation. There are three exceptions, each named in its case: the number of the error in case 20, which the test learns from the system; whether the file `v` is checked in case 24; and the number of rounds of a swap. A test asks `pero_platform::Platform::current()`; the acceptance crate has no `cfg(target_os)` and no `unsafe`.
- T6. A case that cannot establish what it needs fails with a message that says what is missing; none is skipped. The cases 6 and 19 depend on who runs them and give their verdict for an ordinary user. As the user id 0 each writes one line to standard error that says what it did not check, and asserts nothing about that one answer. No test needs the user id 0 or a second user.
- T7. A mode that takes a permission from a folder is given back by a guard, also when the test fails, so that the temporary folder can be removed. The result of the call is kept, the mode is given back, and only then is the result checked.
- T8. The only process that a test starts is `mkfifo`.
- T9. *The swap* (cases 23 and 24). `test-cases.md` has the convention in full. In short: under one name a socket and another entry take turns, each put there by `rename` in one step, while a reader calls the function again and again. A round ends when the reader has made at least 20 000 calls, the swapper at least 1 000 moves, and each of the two allowed answers was seen at least once. A case is 20 rounds on Linux and 2 on macOS, each in a folder of its own.
- T10. *What counts as wrong in a swap.* (1) An answer that is not one of the two allowed ones. (2) The file `v` with another mode than `0o644` after any call: in case 23 on both systems, in case 24 on Linux. (3) A swapper that ends with an error or before the reader. (4) A reader that does not end, which the watchdog reports: a call that never returned, or an answer that never came.
- T11. *A failure of a swap case is not rerun.* A failure of the kinds (1) and (2) names the answer and the number of the call, and it is a fault of the function or a wrong expectation of the case: a finding, never a flaky test, and not rerun until it passes. It goes back to design with the output of the run. A failure of the kind (3) names no answer and is a finding against the test support; it is not rerun to make it pass either. The one failure that may be rerun once, and is recorded, is a watchdog whose output shows every number still rising: the machine was too slow for the floors. This is the standing rule of 135 and 026.
- T12. On macOS case 24 does not check `v`: S3 is a stated limit there. The case counts how often `v` was changed, gives the mode back, and writes the count in its line, so that every run shows the size of the limit.

What no acceptance test can show, and what shows it instead:

| What | Why not | Shown by |
| --- | --- | --- |
| `NoProc` from the function itself (E3) | A root without `/proc` needs a `chroot`, and that needs the user id 0 | Unit tests of the Linux change with a folder in the place of `/proc` (cases 26 to 28), the text (case 2), reading (case 33), and the measurement Q9 |
| An entry of another user (`Io` with `PermissionDenied` from the change) | Needs a second user | Nothing; section 16 |
| `EntryKind::Other` (K3) | No such entry can be made on a volume of Linux or macOS, and `std` gives no way to build its file type | Reading (case 33) |
| That nothing is opened (K3, M3) | A test cannot see the calls of the system | Reading (case 33); case 12 fails by the watchdog if a pipe is opened in a way that waits |
| S2 beyond the number of rounds | A race is shown by number only | Cases 23 and 24, the measurement Q18, and reading (case 33) |
| A relative path (P6) | A test would have to change the working directory, which all tests of a target share | Reading (cases 32 and 33): the path is given to the system as it is. The probe of the design gave every path as a relative one |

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
- C3. The last sentence of the new text names the reads of `pero-config`, which are the code of 136. So the text is true only once 136 is merged, and **this task is published after 136 is merged.** When the task is ready, the session that publishes it updates the branch with main, as always, and pushes only when `tasks/136-config-open/spec.md` is then in the worktree (case 45). When it is not, the task is not pushed and the main session decides: to wait for 136, or to take this section and the cases 25, 36 and 45 out through a specification review and leave the duty to 028.

When this design was written, 136 was in publish and not yet on main (main was `a3b1d79`). Its text was read in its worktree.

028 will change the last sentence once more, to name its own function in the place of the reads of `pero-config` (136, section 8.5). So the frozen case 25 fixes the first ten lines, which that change does not touch, and the reviewer reads the last three (case 36).

## 9. The private shape

These statements are for the developer and the code reviewer. They are not behaviour, and no acceptance test rests on them. The prototype of section 2.3 has this shape.

- R1. `src/mode.rs` holds `SocketModeError` and `set_socket_mode`. The function checks the mode (B1), calls `crate::sys::set_socket_mode(path, mode)` and turns its failure into the error: it adds the path, and it turns a file type that is a regular file into `RegularFile` and every other file type into `NotASocket` with `EntryKind::of`.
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
  }

  pub(crate) fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeFailure>;
  ```

  On macOS no code outside the tests builds `NoProc`. The variant carries `#[allow(dead_code, reason = "…")]` with the reason written out, as `src/group.rs` does for the variant that only one system builds.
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
  1. The kind: `std::fs::symlink_metadata(path)`. An error is `Io`. A file type that is not a socket is `NotASocket` with that file type.
  2. The path as a `CString` and the mode as `libc::mode_t`, each with a conversion whose failure is `Io` with the kind `InvalidInput`; neither can fail after step 1 and B1, and neither is unwrapped.
  3. The one foreign call, `libc::fchmodat(libc::AT_FDCWD, path, mode, libc::AT_SYMLINK_NOFOLLOW)`, repeated while its error has the kind `Interrupted`. Any other error is `Io`, taken from `errno` directly after the call.
- R6. `EntryKind::of` in `src/open.rs` becomes `pub(crate)`. Nothing else of that file changes but the comment of section 8.
- R7. No number of a flag is written anywhere: the four constants are named through `libc`.

### What makes the foreign call sound

The row that this task adds to the table of 014 (its section 9). The three conditions of that table hold for it too. `tasks/014-platform/spec.md` is not changed; the `// SAFETY:` comment of the block names the conditions of this row (014, L2).

| Call | What holds when the call is made | What holds when its result is read |
| --- | --- | --- |
| `fchmodat`, on macOS | The second argument points to a zero-terminated string made from the path, a local `CString` that lives until the call has returned. The other three arguments are integers: `AT_FDCWD`, the mode and `AT_SYMLINK_NOFOLLOW`. The call writes into no memory of the caller | Only the return value is read. After -1 the error is taken from `errno` directly after the call |

## 10. Files and the crate

The task owns `pero-platform`. It may touch:

| File | Change |
| --- | --- |
| `crates/pero-platform/src/mode.rs` | New: R1, with the unit test of the mapping |
| `crates/pero-platform/src/lib.rs` | `mod mode;`, the two names at the root, the sentence of the crate documentation (W5) |
| `crates/pero-platform/src/open.rs` | The comment of section 8; `pub(crate)` on `EntryKind::of` (R6) |
| `crates/pero-platform/src/sys/mod.rs` | R2, and the module `proc_fd` |
| `crates/pero-platform/src/sys/linux.rs` | R3 |
| `crates/pero-platform/src/sys/macos.rs` | R5 |
| `crates/pero-platform/src/sys/proc_fd.rs` | New: R4, with its unit tests |
| `tests/acceptance/tests/platform_mode/` | New, by the acceptance test author |
| `tasks/018-platform-mode-nofollow/` | The files of the roles |
| `docs/open-questions.md` | The section of this task |

It does not touch: any `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `pero-contracts`, `pero-api`, any other crate, any other acceptance target, and `tasks/014-platform/spec.md`.

Size, from the prototype: about 200 lines of product code with few comments, about 120 lines of unit tests and about 600 lines of acceptance tests. It fits one pull request that a reviewer reads in one session. There is no split.

## 11. Dependencies, `unsafe` and cost

- No new dependency (D12).
- One new `unsafe` block, on macOS only (W3). The Linux way is `std` alone.
- No allocation beyond the path strings of the calls, no thread, no state that is kept. On Linux one descriptor is open for the time of the call. The lightness budget is not touched: the function is called once, at the bind.

## 12. Split and tasks elsewhere

No split.

One task follows from this one, and the main session places it. It is the task that F22 of design review 2 of 140 asks for:

| Id | Part and crate | Scope | Depends on | Waited for by |
| --- | --- | --- | --- | --- |
| An id of the API part that the main session chooses (150 to 159 are taken); the name `api-socket-mode` | API, `pero-api` | `Listener::bind` changes the mode of the socket file with `pero_platform::set_socket_mode`, as below | 018 | 300, before it may bind with `Everyone` |

What that task must call and what it must check:

1. **The call.** In `crates/pero-api/src/server/socket.rs`, step 5 of `Listener::bind`, `std::fs::set_permissions(&socket, Permissions::from_mode(access.mode()))` becomes `pero_platform::set_socket_mode(&socket, access.mode())`. Both values of `SocketAccess::mode()`, `0o600` and `0o666`, are modes that B1 accepts. `pero-api` already depends on `pero-platform`.
2. **The error.** `BindError::Permissions { socket, source }` has a `source` of the type `std::io::Error` today (150, `BindError`; `crates/pero-api/src/server/socket.rs`). `SocketModeError` is not that type. The design of that task decides between a `source` of the type `SocketModeError`, which changes a public type of 150 through its own specification review, and keeping the type with the error wrapped by `std::io::Error::other`. No frozen test of 150 builds or matches that variant.
3. **What is removed after a failure.** Today the bind removes the path after a failed change, as “the file of step 4, which this call created a moment ago”, without a look. After `NotASocket` or `RegularFile` the path does not name that socket any more: somebody put another entry there, and the bind must not remove it. After `Io` or `NoProc` the path may or may not name it still. That design decides whether the bind then removes anything; if it does, it looks first, without following a link, and removes nothing but a socket, as `remove_unused_socket` does for a file that a daemon left.
4. **The look afterwards.** Step 6 already looks at the path without following a link. Today an entry that is not a socket only leaves the identity empty, and the mode is not looked at. For `Everyone` the bind should fail unless that look finds a socket whose permission bits are exactly `access.mode()`. On Linux the mode adds nothing to what `Ok(())` says. On macOS `Ok(())` does not prove that the entry which got the mode is the socket (S3), and this look refuses a bind whose path names, by then, a socket that did not get it.
5. **The cases.** A link in the place of the new socket, to a file of the test, leaves the file with its mode and fails the bind; the frozen cases of 150 pass unchanged.
6. **What it does not do.** The conditions 1, 2 and 4 of 140, section 14, stay 300’s. Condition 4 is what closes S3 on macOS, so it is not optional there: 300 does not bind with `Everyone` on the strength of this task alone.

## 13. Notes for other tasks

- **300.** Condition 3 of 140, section 14, is met by 018 together with the task of section 12, not by 018 alone: until `Listener::bind` calls the function, the mode is changed by a call that follows a link. On macOS condition 4 is what makes condition 3 hold (S3). A daemon in a root without `/proc` cannot set the mode of its socket on Linux: the bind fails with the error of `NoProc`, which says so.
- **028-platform-link-walk.** `set_socket_mode` follows links above the last component (D4). When the walk exists, a caller that wants none calls the walk first; nothing of this function has to change for it. You change the last sentence of the comment of section 8 and, if you change any of its first ten lines, the frozen case 25 through your specification review. `EntryKind::of` is `pub(crate)` from this task on.
- **029-platform-write-atomic-new-file.** Nothing of this task touches `src/fs.rs`.
- **232-ops-install.** A service that runs the daemon on Linux needs `/proc` in the view of the daemon; the units of systemd give it unless they are told otherwise. The folder of the socket is yours and 300’s (140, section 14, condition 4).
- **The acceptance test author of this task.** The harness has no helper for a short temporary folder outside the sandbox; T3 is small enough to live in the support module of the target.

## 14. Known limits

- **L-1. macOS: the kind is not judged on the entry that is changed.** S3. A process that may write the folder of the socket, or a folder above it, and puts another entry under the name between the two calls of the function, gets the mode on that entry: measured 442 times in 2 106 966 calls with a hard link of a file, against a swapper that does nothing else (Q17). The target of a symbolic link is never reached (S1, Q17). It cannot be closed by this function on macOS (Q2); it is closed by a folder that only trusted users can write, which is condition 4 of 140 for the daemon. `AT_UNIQUE` would narrow it and is not used (D11).
- **L-2. Linux without `/proc`.** The function fails with `NoProc` and changes nothing. Such a daemon cannot use `Everyone`, and with the task of section 12 it cannot bind at all, because `Owner` goes through the same call.
- **L-3. Linux before 3.6.** The question to the handle fails there, so the function returns `Io` and changes nothing. Read from the manual, not measured; no distribution in support has such a kernel.
- **L-4. Links above are followed** (D4).
- **L-5. The function sets the mode and nothing else.** It sets no owner and no group and looks at no access control list. A socket file that is to be open to a group needs more than this function; nothing in the first version asks for it.
- **L-6. `Ok` is a statement about a moment** (S4).

## 15. Assumptions, and what is for the person

They are recorded in `docs/open-questions.md` under `## 018-platform-mode-nofollow`, with the same numbers.

| # | Assumption | For the person |
| --- | --- | --- |
| PM1 | The function is for a socket only; a regular file is refused (D1) | No |
| PM2 | Links in the folders above are followed (D4) | No |
| PM3 | Linux from 3.6, with `/proc` (D7). The kernel floor of the workspace is written down nowhere | Yes: which floor holds |
| PM4 | Without `/proc` the function fails by name and has no second way through `fchmodat2` (D5) | Only if a daemon without `/proc` is wanted |
| PM5 | The limit S3 of macOS is accepted with condition 4 of 140; `AT_UNIQUE` is not used (D11). The oldest macOS of the workspace is written down nowhere | Yes: whether to narrow the limit with `AT_UNIQUE` |
| PM6 | A mode is the nine permission bits (D8) | No |
| PM7 | Nothing is returned on success (D10) | No |
| PM8 | As the user id 0 the cases 6 and 19 assert nothing about the one answer that depends on the user (T6) | No |
| PM9 | The swap is tested by number: 20 rounds on Linux, 2 on macOS, and on macOS case 24 reports and does not check (D14, T12) | No |
| PM10 | The comment of `open_regular` is carried by this task, which is published after 136 (section 8) | No |
| PM11 | The call in `pero-api` is a task of its own, placed by the main session (section 12) | No |

## 16. Not verified

| What | Why | What happens first |
| --- | --- | --- |
| Linux on x86_64, and the runner of GitHub | The container of this machine is arm64 | The pull request check runs the target `platform_mode` there for the first time (case 46). A failure of a swap case that names an answer is not rerun (T11) |
| A kernel older than 7.0 | None at hand | The floor of D7 is from the manual of `open(2)` and from the sources of the C libraries |
| The user id 0 | No test and no probe ran as it | The cases 6 and 19 assert nothing about its answers (T6) |
| An entry of another user | Needs a second user | The expectation, from the manuals: `Io` with the kind `PermissionDenied`, and nothing changed |
| A volume that is mounted read-only | None was mounted | The expectation: `Io` with the error of the system |
| A `/proc` that is mounted with options that hide parts of it, and security modules that restrict it | Not tried | The expectation: the entries of the own process stay visible, so the change works; where it does not, the function fails and changes nothing |
| macOS older than 27 | None at hand | `fchmodat` with `AT_SYMLINK_NOFOLLOW` is in the manuals of macOS since 10.10 |
| Whether macOS lets a user make a hard link of a file of another user | Not tried, on purpose: it would need a second user | L-1 is stated for a file of the daemon’s user, which is enough for the limit |
| `scripts/check.sh` | The design changes no code | Case 39 |
