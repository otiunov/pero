# 135-config-secrets-open: specification

Design iteration 1.

The task crosses two crates, so it is split (section 2). This file specifies **part 1** in full: the open in `pero-platform`, which stays this task. Sections 3 to 9 and 11 to 15 are about part 1. Section 10 is **part 2**, the two callers in `pero-config`: it is written out far enough to be the specification of the proposed task `136-config-open`, and it is what part 1 was designed against.

## 1. Scope

The board line: part “Platform, then Config and spaces” (crates `pero-platform` and `pero-config`). Proposed by 132, code review 1, finding 3: the secrets file is looked at by its path and then opened by its path, so a user who may write its folder can swap the entry in between: a named pipe holds the daemon in `open`, and a file with a wider mode is read. An open for reading that never waits, with the kind, the mode and the size taken from the opened file, in `pero-platform`, used by the secrets read of 132 and by `WorkflowFile::read` of 134.

In scope of this task (part 1), in `pero-platform`:

- One function, `open_regular`, that opens a regular file for reading without waiting and hands out only a regular file, with its mode, its owner and its size taken from the opened handle.
- Its types: `OpenedFile`, `LastLink`, `EntryKind`, `OpenError`.
- A new acceptance target, `tests/acceptance/tests/platform_open/`.

Out of scope of this task:

- The callers in `pero-config`, the changed statements of 132 and 134 and their frozen tests: part 2 (section 10).
- A change of the mode of a file without following a link: 018-platform-mode-nofollow (section 11).
- An open of a folder beneath another (“open beneath”): not built (section 11).
- The log read of the state store: 115-state-log-open, in the backlog (section 11).
- A read helper, a check of the mode or of the owner, a look at the folders above the file: the platform reports, the caller decides (D10, D11).
- `write_atomic` and every other item of the crate: unchanged.

## 2. Split

A task owns one crate and fits one pull request (`CLAUDE.md`, “Roles and the loop”, “Main session and the board”). The open is a platform function with tests of its own; the callers change two merged specifications and frozen tests of two other tasks. They are two reviews.

| Id | Crate | Scope | Depends on |
| --- | --- | --- | --- |
| `135-config-secrets-open` (this task; it keeps its id, its folder and its branch) | `pero-platform` | `open_regular` and its types; the acceptance target `platform_open` | Nothing that is not merged |
| `136-config-open` (proposed) | `pero-config` | The secrets read of 132 and `WorkflowFile::read` of 134 call `open_regular`; the statements F2 to F5, P8, G3, D7, D8, D23, W3 of 132 and B2, D4, D19, W3 of 134 change; the owner of a secrets file is compared; six comments and two test names of the frozen targets `config_secrets` and `config_sources` are reworded; a new acceptance target `config_open` | 135 |

- `300-assembly` depends on 136, and through it on 135.
- `115-state-log-open` (backlog) depends on 135 alone, as the board has it.
- `018-platform-mode-nofollow` is the next task of `pero-platform`; it shares no code with this one (section 11) and runs after it, because one task of the crate runs at a time.
- The id 135 says `config`, while the crate is now `pero-platform`. Renaming would move the folder, the branch and the worktree for no gain; if the main session prefers a platform number, `024-platform-open` is free.
- Whether 136 needs a design step of its own is for the main session: section 10 and the cases 101 to 116 of `test-cases.md` are complete, and a design review of this task reads them. A designer of 136 moves them into `tasks/136-config-open/` and changes only what that review asked for.

## 3. Decisions

- **D1. The open is a function of `pero-platform`.** An open that does not wait needs the flag `O_NONBLOCK`, which `std` does not name and whose number differs: `0x4` on macOS and `0x800` on Linux. `O_NOFOLLOW` differs even between two Linux machines (`0x20000` on x86-64, `0x8000` on ARM), and the number `0x100` is `O_NOFOLLOW` on macOS and `O_NOCTTY` on Linux. So no crate writes such a number: other crates call a function and get values. Reason: `CLAUDE.md`, “Platform module” (the only crate that calls the operating system beyond what `std` and Tokio offer); 134 D19.
- **D2. Open first, then ask what was opened.** The path is not looked at before the open. Every look by path can be out of date at the open: in the probes of 132, code review 1, a reader was held in `open` after 11 628 reads, and a file with the mode `0644` was read 25 times in 148 357 reads. With the open first there is no window: one handle is asked and read. Reason: the board line (“the kind and the mode taken from the opened handle”). Assumption A1, because an entry that is not a regular file is now opened for a moment and closed (section 12).
- **D3. Only a regular file is handed out.** Anything else is closed inside the call and is an error. Every caller refuses it (132 F2, 134 B2, 112 FI1), and a value that can only be a regular file cannot be read by mistake. Reason: the board line (“the kind … taken from the opened handle”); the concept names only files in these places (“Secrets”: “an env file per space”; “Spaces and sources”: workflow files).
- **D4. The open never waits for another process: `O_NONBLOCK`, and it stays on the handle.** Without it the open of a named pipe waits for a writer, and the daemon runs on one thread (`CLAUDE.md`, “Async runtime”). On a regular file on a disk the flag changes nothing, at the open or at a read. It stays on the handle because clearing it needs a foreign call, and because a read that would wait should fail and not wait (H2). Assumption A4.
- **D5. `O_NOCTTY`.** A terminal that is opened must not become the controlling terminal of a daemon that has none. `std` does not set the flag. Reason: `CLAUDE.md`, “Platform module”: such a detail of the system belongs here and nowhere else.
- **D6. After a failed open, one question about the path decides only which error is returned.** A socket cannot be opened by its path at all: macOS answers with the error number 102 (measured), Linux with `ENXIO` (documented). The frozen case 23 (b) of 132 expects “not a regular file” for a socket, and a named pipe or a folder that may not be read should be named as what it is. The numbers of the errors are not interpreted; the question is asked after every failed open. Its answer can only turn one refusal into another. Assumption A3.
- **D7. Three values come with the handle: the mode, the owner and the size.** They are read once, from the handle, at the open. The mode is what 132 checks, the size what 134 checks, the owner what part 2 checks. No dates and no identity of the file: no caller asks, and `into_file()` gives a `std::fs::File` whose `metadata()` asks the same handle. Assumption A5.
- **D8. The caller chooses what a link at the last component means.** `LastLink::Follow` is what 132 (D7, F3, frozen case 25) and 134 (A5) need: an operator may make the secrets file a link, and a clone may hold links. `LastLink::Refuse` is for the log read of the state store: 112, section 12, says “‘follows no link’ is asked of the design of 135, as an option of its open, or 115 gets a platform part of its own”. It is one flag and one value of an enum now, and a whole task of the crate later. Links in the folders above the last component are always followed; refusing those is “open beneath” (section 11). Assumption A2.
- **D9. No `unsafe` and no choice by system.** `std::os::unix::fs::OpenOptionsExt::custom_flags` passes the flags, `File::metadata` asks the handle, `MetadataExt` and `FileTypeExt` read the answer; all are `std` and the same on both systems. `libc` gives three constants, which have the same names on both systems. Reason: `CLAUDE.md`, “Code rules” (`unsafe` only with a written reason; here there is none to write).
- **D10. No read helper.** The callers bound their reads themselves, as they do today: 132 reads at most `MAX_FILE_BYTES + 1` bytes (1 048 577), 134 at most `max_bytes + 1`, where the reload passes `pero_workflow::MAX_WORKFLOW_BYTES` (262 144), and 115 will seek. Section 6 says what such a read may rely on. Reason: `CLAUDE.md`, “Design rules”, the lightness budget: nothing is added that no caller needs.
- **D11. No policy.** The function reports the mode and the owner and refuses nothing because of them, and it does not look at the folders above. Which mode is too wide is a rule of the secrets file (132 D8), not of the platform. Assumption A6.
- **D12. A plain synchronous function without a clock.** It never waits for another process, so it may be called on the thread of the daemon (`CLAUDE.md`, “Async runtime”: small files are read in place). A caller that reads a large file chooses its thread.
- **D13. The path is a `&std::path::Path` and an error holds a `PathBuf`,** as `write_atomic` of 014 does. The callers of part 2 hold UTF-8 texts (`CLAUDE.md`, “Paths”) and build their own errors.
- **D14. The error says what the path names.** `EntryKind` costs one small enum, makes the message useful (“is a named pipe, not a regular file”) and lets a test tell which branch answered. Reason: `CLAUDE.md`, “Errors”: a typed error with the failing value in its fields and a message that names it.
- **D15. Tests: fixed where the system allows it, by number where only a swap shows it.** No test sleeps or measures time, and a wait is only for an event, under a watchdog that ends a failing test. Reason: `CLAUDE.md`, “Tests and time”. Section 7. Assumption A13.

## 4. Interface

In `crates/pero-platform/src/open.rs`; every public item is re-exported at the crate root, as all items of the crate are.

```rust
use std::path::{Path, PathBuf};

/// What `open_regular` does with a symbolic link at the last component of the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastLink {
    /// The link is followed: what it leads to is opened.
    Follow,
    /// The link is not followed: the call fails with `EntryKind::Link`.
    Refuse,
}

/// What a path names when it is not a regular file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Folder,
    NamedPipe,
    Socket,
    /// A character device or a block device.
    Device,
    /// A symbolic link. Only `LastLink::Refuse` answers it.
    Link,
    /// Anything else that the system does not call a regular file.
    Other,
}

/// The texts: `a folder`, `a named pipe`, `a socket`, `a device`, `a symbolic link`,
/// `an entry of another kind`.
impl std::fmt::Display for EntryKind { /* … */ }

/// A regular file that is open for reading, with what the system said about it when it was
/// opened.
#[derive(Debug)]
pub struct OpenedFile { /* private */ }

impl OpenedFile {
    /// The twelve permission bits of the file, `st_mode & 0o7777`.
    pub fn mode(&self) -> u32;
    /// The user id of the owner of the file.
    pub fn owner(&self) -> u32;
    /// The size of the file in bytes at the moment it was opened.
    pub fn size(&self) -> u64;
    /// The open file, at its first byte.
    pub fn into_file(self) -> std::fs::File;
}

/// Opens the regular file at `path` for reading, without waiting.
pub fn open_regular(path: &Path, last_link: LastLink) -> Result<OpenedFile, OpenError>;

/// Why `open_regular` gave no file.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    /// The system refused the open, or did not say what was opened.
    #[error("cannot open {} for reading", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The path names something that is not a regular file.
    #[error("{} is {kind}, not a regular file", path.display())]
    NotRegular { path: PathBuf, kind: EntryKind },
}
```

`OpenedFile` is `Send` (it holds a `std::fs::File` and three numbers), so a caller may move it to a blocking thread. It is not `Clone`. `OpenError` is `Send + Sync + 'static`.

## 5. Behaviour

“The call” is one call of `open_regular(path, last_link)`.

### The call

- O1. The path is given to the system as it is: not made absolute, not made canonical, and no `.` or `..` is removed from it. A relative path is resolved by the system.
- O2. The call opens the path once, for reading only, with these properties and no other:
  - (a) the open does not wait (`O_NONBLOCK`);
  - (b) a terminal that is opened does not become the controlling terminal of the process (`O_NOCTTY`);
  - (c) a program that the process starts does not inherit the handle (`O_CLOEXEC`, which `std` sets);
  - (d) with `LastLink::Refuse` only: a symbolic link at the last component is not followed (`O_NOFOLLOW`).
  Nothing is created, cut or written: the open asks for no write access and has none of `O_CREAT`, `O_TRUNC` and `O_APPEND`.
- O3. Nothing is asked about the path before the open.
- O4. When the open succeeds, the opened file is asked once, through the handle, what it is. When that question fails, the call is `OpenError::Io` with the error of the question.
- O5. The handle is a regular file: the call is `Ok` with an `OpenedFile` that holds this handle and the values V1 to V3 of that answer.
- O6. The handle is not a regular file: the call is `OpenError::NotRegular` with the kind that the handle has (K2). The handle is closed before the call returns, and no byte was read from it.
- O7. When the open fails, the system is asked once what the path names: with links followed for `Follow`, and without following a link at the last component for `Refuse`. When it answers, and what it names is not a regular file, the call is `NotRegular` with that kind (K2). In every other case, which is a question that fails or a path that names a regular file, the call is `Io` with the error of the open, not of the question.
- O8. The answer of O7 is used for nothing else: no `OpenedFile` comes from it. A call asks the file system at most these: the one open, and then either the one question to the handle or the one question about the path.
- O9. The call reads no byte of any file, writes nothing, creates and removes nothing, takes no lock and changes no mode.

### Kinds

- K1. What the call answers, when nothing changes the path during the call:

  | The path names | `Follow` | `Refuse` |
  | --- | --- | --- |
  | A regular file that the user of the process may read | `Ok` | `Ok` |
  | A regular file that the user may not read | `Io`, kind `PermissionDenied` | the same |
  | A folder, readable or not | `NotRegular`, `Folder` | the same |
  | A named pipe, with or without a writer, readable or not | `NotRegular`, `NamedPipe` | the same |
  | A socket | `NotRegular`, `Socket` | the same |
  | A character or block device, readable or not | `NotRegular`, `Device` | the same |
  | A link to a regular file that the user may read | `Ok`, with the values and the bytes of that file | `NotRegular`, `Link` |
  | A link to something of this table that is not a regular file | as for what the link leads to | `NotRegular`, `Link` |
  | A link that leads nowhere | `Io`, kind `NotFound` | `NotRegular`, `Link` |
  | A link in a circle | `Io`, with the error of the system for the circle | `NotRegular`, `Link` |
  | Nothing; the empty path | `Io`, kind `NotFound` | the same |
  | A path through a regular file, such as `<file>/x` | `Io`, kind `NotADirectory` | the same |
  | A path through a folder that the user may not enter | `Io`, kind `PermissionDenied` | the same |

- K2. The kind of an entry, from what the system calls it: a directory is `Folder`, a FIFO is `NamedPipe`, a socket is `Socket`, a character device and a block device are `Device`, a symbolic link is `Link`, and everything else that is not a regular file is `Other`.
- K3. `Link` is answered only with `Refuse`. With `Follow` a link is never an answer: the kind is that of what the link leads to.
- K4. For the user id 0 the rows “may not read” and “may not enter” do not exist: such a file is `Ok`.
- K5. When the path comes to name something else during the call, an error may be the one of the entry before or of the entry after, and for a failed open the kind in `NotRegular` may be that of an entry that was not the one the open met. An `Ok` is never touched by this (V4).

### Links

- L1. `Follow`: a link at the last component is followed, through as many links as the system follows.
- L2. `Refuse`: the open itself does not follow a link at the last component (O2 d), so no `OpenedFile` is ever what such a link leads to, whatever the path names at that moment.
- L3. Links in the folders above the last component are followed by the system in both cases.

### The values

- V1. `mode()` is the twelve permission bits of the opened file, `st_mode & 0o7777`: the nine bits of owner, group and others and the three bits above them.
- V2. `owner()` is the user id of the owner of the opened file.
- V3. `size()` is the size of the opened file in bytes.
- V4. The three values are those of the answer of O4: they are asked of the handle, never of the path, and once. They are the values of the very file that `into_file()` reads, whatever the path names during or after the call.
- V5. The three methods ask the system nothing. They return the same values for as long as the `OpenedFile` lives, also when the file is written, cut, removed or replaced meanwhile.

### The handle

- H1. `into_file()` gives the handle of O2: open for reading, at the first byte. The call has read nothing from it.
- H2. The handle keeps the property O2 (a). Reading a regular file on a disk does not wait for another process, and for such a file the property changes nothing. A read that would have to wait for data fails with `std::io::ErrorKind::WouldBlock`.
- H3. Dropping an `OpenedFile`, or the file it gave, closes the handle. After an error no handle is left open.
- H4. `size()` is a value of the moment of the open and bounds nothing: a file can grow or be cut afterwards, and a read gets what the file holds when it reads.

### It never waits

- N1. The call does not wait for any other process: not for a writer of a named pipe, not for a device to become ready, not for the holder of a lease. For a named pipe that nobody has open for writing it returns `NotRegular` with `NamedPipe`.
- N2. The call is a plain function: it starts no thread, takes no clock, keeps nothing between calls and may be called from several threads at once.
- N3. What the call does take is the time of the file system: finding the path, the open and one question. On a volume that hangs, the call hangs with it (section 12).

### Errors

- E1. `path` in an error is the path that was given, unchanged.
- E2. `source` of `Io` is the error of the system, unchanged: its kind and its number are those the system gave.
- E3. The messages are `cannot open <path> for reading` and `<path> is <kind>, not a regular file`, with the path as `Path::display` writes it and the kind as section 4 lists the texts. `Io` has its source as the next link of the chain; `NotRegular` has none.
- E4. The call does not panic. An open that a signal interrupted is tried again by `std`.

### Workspace

- W1. The task changes these files and no other: `crates/pero-platform/src/open.rs` (new), `crates/pero-platform/src/lib.rs` (the module, the re-exports, one sentence of the crate documentation), `crates/pero-platform/src/sys/mod.rs` (R1), the new target under `tests/acceptance/tests/platform_open/`, and this task folder. `crates/pero-platform/Cargo.toml`, the root `Cargo.toml`, `Cargo.lock`, `tests/acceptance/Cargo.toml` and `CLAUDE.md` are unchanged.
- W2. The task adds no `unsafe` block, no `#[allow(unsafe_code)]` and no `cfg(target_os)`, and it calls no foreign function.
- W3. The frozen targets `platform` and `platform_group_members` are unchanged and pass.
- W4. `scripts/check.sh` passes, and the lint for the target of the other system passes (014 W5, its case 83).
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5; that of `open_regular` names N3 and the first point of section 12.

## 6. What a caller may rely on

This answers what a read after the open gets. The statements are consequences of section 5 and are checked with it.

- C1. One file. Everything a caller learns from an `OpenedFile` and everything it reads from its file is of one and the same file: the one that the path named at the open. A caller that checks `mode()`, `owner()` or `size()` and then reads has checked what it reads.
- C2. A bounded read. A caller that must not hold more than `n` bytes reads through a bound, `file.take(n + 1).read_to_end(&mut bytes)`, and treats more than `n` bytes as too large, as 132 F2 and 134 B2 do. `size()` may be used to refuse early; it does not replace the bound (H4): a file that grew after the open still gives at most `n + 1` bytes, and one that was cut gives fewer bytes than `size()`, which is no error.
- C3. A read that would wait. `read_to_end` returns the error `WouldBlock` (H2). It is an error of the read like any other; a caller does not try again and does not wait. Only a file that the system calls regular and whose read can wait gives it, such as some files that a kernel offers.
- C4. Nothing is checked for the caller: not the mode, not the owner, not the folders above (D11).

## 7. How it is tested

The cases are in `test-cases.md`. The rules T1 to T7 bind every acceptance test of the new target.

**“Never waits” without real time.** A named pipe that no process has open for writing is the fixed case: the open of such a pipe waits for ever unless it has O2 (a). The call runs on a thread of its own and sends its result through a channel; the test polls the channel with `pero_acceptance::wait_for`. A correct function answers at once. A function that waits makes the watchdog of `wait_for` end the test as a failure, and the waiting thread ends with the test process. Nothing sleeps and no time is measured.

**“From the handle”.** Three things hold it:

1. Fixed, through the interface: after the call has returned, the test gives the path to another file with another mode, size and content, or removes it. The values and the bytes stay those of the first file (cases 7 and 8). This fails a function that asks the path when a value is asked for, and one that does not read from the handle it looked at.
2. Fixed, in the crate: a unit test gives the private function `look` (R3) a handle whose path names another file by then, and gets the values and the kind of the handle (cases 27 and 28). This fails a `look` that asks the path. A reviewer reads that `open_regular` is the open and then `look` (case 30).
3. By number, through the interface: a thread gives the path to one of two files in turn, and to a file and a named pipe in turn, while another makes 20 000 calls (cases 24 and 25). Every `Ok` must be the mode, the size and the bytes of one and the same file, and every call must return. A correct function cannot fail these cases, on any machine and under any load: the two files are never changed, and a rename is one step. A function that looks at the path and then opens it fails them with a likelihood that the prototype measured on macOS: 901 mixed answers in 50 000 calls, the first at call 51, and a reader that hung in `open` after 1 476 calls (`notes.md`). The precedent is case 84 of 014, a writer that is ended at a moment nobody chose.

A swap between a look and an open cannot be staged at a chosen moment, so no fixed case can show the difference between “open, then ask the handle” and “open, then ask the path”. Point 2 and the reviewer hold it exactly; point 3 holds it from outside.

**Rules for the acceptance tests**

- T1. Every test works in a new `tempfile::tempdir()`. Outside it a test opens `/dev/null` and `/bin/sh` for reading, through the function under test, and reads no byte of either. No test names `/dev/zero`, `/dev/random`, a terminal or any file of a user.
- T2. No test opens a named pipe itself or writes to one. A named pipe is made with the command `mkfifo`, which ends at once; no other process is started.
- T3. No test sleeps, reads the time or asserts how long something took. A call that could wait in a wrong implementation, which is every call whose path names or may name a named pipe, runs on a thread that is never joined, and the test waits through `wait_for`.
- T4. Both systems run every case. The acceptance crate uses no `cfg(target_os)` and no `unsafe`. No case expects different things of Linux and of macOS.
- T5. A case that cannot establish what it needs fails with a message that names what is missing: `mkfifo` that cannot be run, a volume that does not keep a mode (a test reads every mode back after it set it), a `/bin/sh` that does not belong to the user 0. No case passes without its check. As the user id 0, the cases 22 and 23 expect the other result that their rows name; they do not end early.
- T6. A test that takes a permission away keeps the result, gives the mode back through a guard that also runs when the test fails, and only then checks the result, so that the temporary folder can always be removed.
- T7. A test names the variant it expects and treats every other result as a failure. For an `Io` it compares the path and `source.kind()`, never the text of the system.

## 8. The crate

| File | Change |
| --- | --- |
| `src/open.rs` | New: the items of section 4, the private function `look`, the unit tests 27 and 28 |
| `src/lib.rs` | `mod open;`, the re-exports `EntryKind`, `LastLink`, `OpenError`, `OpenedFile`, `open_regular`, and the sentence of the crate documentation that lists what the crate offers |
| `src/sys/mod.rs` | One safe function for the flags (R1) and its unit test 29 |

The private shape is bound, because the tests and the review of section 7 rest on it:

- R1. `src/sys/mod.rs` gains `pub(crate) fn open_flags(refuse_last_link: bool) -> i32`. It returns `libc::O_NONBLOCK | libc::O_NOCTTY`, and with `true` also `libc::O_NOFOLLOW`. It names the three constants, written with these paths, and writes no number; it is safe, and it has no `cfg`: the constants have these names on both systems.
- R2. `src/open.rs` contains none of the texts `unsafe`, `target_os` and `libc::`, in a comment either. As before, no file of the crate outside `src/sys/` contains `libc::`.
- R3. A private function `look(file: std::fs::File, path: &Path) -> Result<OpenedFile, OpenError>` is the only place that builds an `OpenedFile`. It asks `file.metadata()` once and nothing else; `path` is used only to fill an error.
- R4. `open_regular` is: `std::fs::OpenOptions::new().read(true).custom_flags(sys::open_flags(…)).open(path)`; then `look` for a file; and for an error the question of O7, `std::fs::metadata` for `Follow` and `std::fs::symlink_metadata` for `Refuse`.
- R5. The question of O7 is the only place of the file that asks about a path.

## 9. Dependencies, `unsafe` and cost

- No new dependency. `libc` is a dependency of `pero-platform` since 014, and the frozen case 76 of 014 fixes the manifest of the crate; it stays as it is.
- `unsafe`: none. What is used: `std::fs::OpenOptions`, `std::os::unix::fs::OpenOptionsExt::custom_flags`, `File::metadata`, `Metadata::len`, `std::os::unix::fs::MetadataExt` (`mode`, `uid`), `std::os::unix::fs::FileTypeExt` (`is_fifo`, `is_socket`, `is_char_device`, `is_block_device`), and three constants of `libc`.
- Cost of one call that succeeds: one open and one question to the handle, where the callers today ask one question about the path and open once. Measured on macOS by the prototype, for a read of a file of 100 bytes: 14.9 µs the new way and 15.7 µs the old way. A call whose open fails asks one question more (O7). No memory is kept between calls.

## 10. Part 2: the callers in `pero-config` (proposed task 136-config-open)

This section is the specification of part 2. Its statements have the letters CD, CS and CW; its cases are 101 to 116.

### 10.1 Scope

The crate `pero-config`. The private `read` of `src/secrets.rs` and `WorkflowFile::read` of `src/sources.rs` call `pero_platform::open_regular`. One variant is added to `SecretsError`. No public signature changes. Files: `crates/pero-config/Cargo.toml`, `Cargo.lock`, `src/secrets.rs`, `src/sources.rs`, `src/error.rs`, `src/lib.rs` (documentation only), the frozen lines of 10.6, and the new target `tests/acceptance/tests/config_open/`.

Out of scope: the read of the main file and of the space files (`src/file.rs`, 130 P6 and P7), which keeps its look before the open (CD8); every other statement of 130 to 134.

### 10.2 Decisions

- **CD1. `pero-config` depends on `pero-platform`.** `pero-platform = { workspace = true }` in its manifest. This replaces 132 D23 and W3, 133 W3 and 134 D4 and W3 as far as they exclude `pero-platform` and, through it, `libc` and Tokio from the dependency tree. The crate still uses no runtime, no clock and no log, and still names no system. Reason: D1. No frozen test holds the manifest of `pero-config`: the cases that do are commands (132 case 69, 133 case 50, 134 case 65), which case 114 replaces. Assumption A7.
- **CD2. Both reads are `open_regular(Path::new(path), LastLink::Follow)` and a bounded read of the handle.** No code of the two reads asks about the path, before or after. Links are followed as before (132 D7, 134 A5). The reads do not look at the kind in `OpenError::NotRegular`: every kind is `NotAFile`. (`src/spaces.rs` has a private `EntryKind` of its own, which is another type.)
- **CD3. The owner of a secrets file must be the user the daemon runs as.** The concept, “Secrets”: “an env file per space, separate from workflows, readable only by the daemon’s user”. A file of another owner can be read by that owner at any time, whatever its mode. 132 D8 left the owner out because “a file of another owner that passes this check cannot be opened anyway”; 132, code review 1, showed two cases where it can: a daemon that runs as the user 0, and an access list on macOS, which gives the daemon a file of another user without changing its mode. The owner now comes with the handle at no cost. The note of 132 for 232 and 302 already asks for “the user of the daemon as its owner”. Assumption A8, and a decision for the person: striking it removes step 2 of CS1, the variant `ForeignOwner` and the cases 101, 102 and 103, and nothing else.
- **CD4. The order of the refusals is kind, owner, mode, content.** The kind comes first as before (frozen case 30 of 132). The owner comes before the mode so that a test can show it without the user 0: `/bin/sh` belongs to the user 0 and has a mode that others may read.
- **CD5. `WorkflowFile::read` checks no owner and no mode.** A workflow file lies in a clone of a user (134 A5).
- **CD6. A secrets file that its owner may not read is `Read` with `PermissionDenied`, whatever its other bits are.** No handle can be had for it, so no mode can be taken from a handle. Until now a mode such as `0o044` was `OpenToOthers`, from the look at the path. Both are refusals. For a daemon that runs as the user 0 nothing changes. No frozen case has such a mode: every mode of case 28 of 132 lets the owner read. Assumption A9.
- **CD7. The frozen tests keep every assertion; some of their words change, and the new cases get a target of their own.** 10.6. Assumption A10.
- **CD8. The reads of the main file and of the space files are not changed.** They have the same pattern (130 P6). They are read from the folder of the main file, which an administrator writes, and the board line names two reads. A note for the backlog (section 11). Assumption A11.
- **CD9. The holes in the frozen lists of 132 and the minor findings of 133 and 134 stay in the backlog.** 10.7. Assumption A12.

### 10.3 What changes in 132

Each statement is quoted as 132 has it and then given as it holds after part 2. Every statement of 132 that is not named here holds unchanged.

- **F2**, old: “1. The system is asked once what the path names, with links followed. A failure is `Read` with the error of the system; for a path at which nothing exists its kind is `NotFound`. 2. Anything but a regular file is `NotAFile`: a folder, a named pipe, a socket, a device. It is not opened. 3. A mode with a bit of `0o077` is `OpenToOthers` with the mode `& 0o7777`. The file is not opened. The modes `0600` and `0400` pass, and so do `0700` and `0500`. 4. The file is opened and at most `MAX_FILE_BYTES + 1` bytes are read. A failure is `Read`; for a file that its owner may not read the kind is `PermissionDenied`.”
- **CS1** (new F2). A file is read in these steps, and the first failure is the error of the call:
  1. The file is opened with `pero_platform::open_regular(Path::new(file), LastLink::Follow)`: for reading, without waiting, with links followed. `OpenError::Io { source, .. }` is `Read` with that `source`: for a path at which nothing exists its kind is `NotFound`, and for a file that the user of the daemon may not read it is `PermissionDenied`. `OpenError::NotRegular { .. }` is `NotAFile`: a folder, a named pipe, a socket, a device.
  2. `OpenedFile::owner()` is not `pero_platform::current_uid()`: `ForeignOwner` with both numbers.
  3. `OpenedFile::mode()` has a bit of `0o077`: `OpenToOthers` with that mode, which is the twelve bits. The modes `0600` and `0400` pass, and so do `0700` and `0500`.
  4. At most `MAX_FILE_BYTES + 1` bytes are read from `OpenedFile::into_file()`, with one bounded read. A failure is `Read`.
  5. to 7. As the steps 5 to 7 of F2: `FileTooLarge`, `NotUtf8`, `Line`.
  In the steps 2 and 3 no byte of the file was read.
- **F3**, old: “A link is followed in step 1, so the kind and the mode are those of what the link leads to, and `file` in an error is the path as the space file has it. What a path gives that is changed between step 1 and step 4 is not fixed.”
- **CS2** (new F3). A link is followed by the open, so the kind, the owner and the mode are those of what the link leads to, and `file` in an error is the path as the space file has it. A call acts on one opened file: the kind, the owner, the mode and the bytes are those of the same file, whatever is done to the path during the call. Which file that is, when the path is changed during the call, is not fixed: the one before or the one after.
- **F4**, old: “The owner of the file, access lists and the folders above the file are not looked at.”
- **CS3** (new F4). The owner of the file is compared (CS1, step 2). Access lists and the folders above the file are not looked at.
- **F5**, old: “Reading a file asks the system the one question of step 1 and does the one bounded read of step 4, and nothing else. No call creates, changes or removes anything, and none takes a lock. Nothing in this crate writes a secrets file.”
- **CS4** (new F5). Reading a file is the one call of `open_regular` of step 1 and the one bounded read of step 4, and nothing else: no code of this crate asks about the path of a secrets file. No call creates, changes or removes anything, and none takes a lock. Nothing in this crate writes a secrets file.
- **P8**, old: “Every future of `EnvFileSecrets` is ready at its first poll, also outside every runtime. A call holds the daemon for the time of its reads and never waits for another process (F2, step 2).”
- **CS5** (new P8). The same words, with the reference “(CS1, step 1)”. The statement now holds whatever is done to the path; 132, code review 1, finding 4, recorded that F3 took it back.
- **G3**, old: “A call reads nothing of the process: not the environment, the user or the current directory. No clock is needed, and none is taken.”
- **CS6** (new G3). A call reads nothing of the process but its effective user id (CS1, step 2): not the environment and not the current directory. No clock is needed, and none is taken.
- **D7** (“The kind is asked once before the open”) becomes: the kind is that of the opened file. **D8** (“The owner is not compared with the user of the daemon (a file of another owner that passes this check cannot be opened anyway)”) becomes CD3, and the mode is that of the opened file. **D23** and **W3** become CD1; `log` and `clap` stay excluded.
- **CS7.** The new variant, after `NotAFile` in `SecretsError`:

  ```rust
  /// The file belongs to another user than the one the daemon runs as. No byte of it was read.
  #[error(
      "the secrets file {} of the space {space} belongs to the user with the id {owner}, not to the user with the id {daemon} that the daemon runs as",
      one_line(.file)
  )]
  ForeignOwner {
      /// The space whose space file names the file.
      space: SpaceName,
      /// The path of the secrets file, as the space file has it.
      file: String,
      /// The user id of the owner of the file.
      owner: u32,
      /// The effective user id of the daemon.
      daemon: u32,
  },
  ```

  It is an error of reading a file, like `OpenToOthers`: wherever 132 says what a call does with a failure of F2 (P3, P4, the calls about a child), that holds for it. It holds no value of a file. The frozen tests match no error enum of the crate exhaustively (`config_secrets/main.rs`), so the variant breaks none.
- **CS8.** The documentation of `SecretsError::NotAFile` (“It was not opened”) and of `OpenToOthers` (“The file was not opened”) becomes “No byte of it was read”. The documentation of `Read` no longer names “the question about what the path names”. The documentation of `EnvFileSecrets` and of the private `read` loses the paragraph on “refused without being opened” and says what CS2 says. The sentence that the folder of a secrets file must be writable only by the user of the daemon or an administrator stays (10.8).
- **Case 72** of 132, a reading case, old: “Read how a secrets file is read | One question about what the path names, with links followed; then one open and one read of at most `MAX_FILE_BYTES + 1` bytes. Nothing else is asked of the file system. Nothing is written, created, removed or locked. Nothing reads the environment, the user, the current directory or the time | F2, F5, G3”. It becomes case 110: “One call of `pero_platform::open_regular` with `LastLink::Follow`; then the owner and the mode, both from the `OpenedFile`; then one read of at most `MAX_FILE_BYTES + 1` bytes from its file. The path is given to nothing else: no `std::fs::metadata`, no `File::open`. Nothing is written, created, removed or locked. Nothing reads the environment, the current directory or the time; the effective user id is read once in a read of a file.” The old row cannot stay: it describes the look before the open, so a reviewer who holds the new code against it must fail the code. No automated test can hold either form, because the order of what a function asks the system does not show in its answers; only a swap shows it, and the cases 105 and 106 are that.
- **Case 69** of 132 and **case 50** of 133, commands: the dependency tree of `pero-config` now names `pero-platform`, and below it `libc` and `tokio`. Case 114 replaces them.

### 10.4 What changes in 134

- **B2**, old: “1. One question about the path. It fails: `WorkflowFileError::Read`. The path names something that is not a regular file: `NotAFile`, and nothing is opened, so a named pipe does not make the call wait. 2. The file is opened for reading. It fails: `Read`. 3. The opened file is asked what it is. It is not a regular file: `NotAFile`. Its size is more than `max_bytes`: `TooLarge { path, limit: max_bytes }`, and no byte is read. 4. At most `max_bytes + 1` bytes are read. A failure: `Read`. More than `max_bytes` bytes arrived: `TooLarge { path, limit: max_bytes }`.”
- **CW1** (new B2). The steps, in this order; the first that fails is returned, each with `path()` as `path`:
  1. The file is opened with `pero_platform::open_regular(Path::new(path), LastLink::Follow)`. `OpenError::Io { source, .. }` is `WorkflowFileError::Read` with that `source`. `OpenError::NotRegular { .. }` is `NotAFile`; a named pipe does not make the call wait.
  2. `OpenedFile::size()` is more than `max_bytes`: `TooLarge { path, limit: max_bytes }`, and no byte is read.
  3. At most `max_bytes + 1` bytes are read from `OpenedFile::into_file()`. A failure: `Read`. More than `max_bytes` bytes arrived: `TooLarge { path, limit: max_bytes }`.
- **CW2.** B1, B3 and B4 hold unchanged. B5 and G3 hold with “through `open_regular`”: the read opens one file for reading and nothing else. No owner and no mode is checked (CD5).
- **CW3.** D4 (“Only `std`; nothing of `pero-platform`”) holds for the scan and the lookup; the read uses `pero-platform` (CD1). D19 and A11 lose their window: a path that is a regular file at one moment and a named pipe at the next no longer makes the read wait. The documentation of `WorkflowFile::read` names one case of a wait without an end instead of two: a file that the system calls regular on a volume that hangs.
- **Case 69** of 134, a reading case, old: “Read `WorkflowFile::read` | The four steps of B2 in their order: the question about the path, the open for reading, the question to the opened file, and a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. Nothing is allocated from the size that the file claims without the bound | B2, B4, B5, D19”. It becomes case 111: “The three steps of CW1 in their order: the call of `open_regular` with `LastLink::Follow`, the size from the `OpenedFile`, and a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. The path is given to nothing else. Nothing is allocated from the size that the file claims without the bound.”
- **Case 65** of 134, a command: replaced by case 114.
- **No frozen case of kind A of 134 changes what it expects.** Eleven cases call `read`: 24, 28, 33, 34, 35, 37, 39, 40, 41, 42 and 60. The search that found them: every use of `.read(` in `tests/acceptance/tests/config_sources/`. Each was walked through CW1:
  - a regular file that is there gives its bytes, through a link too (24, 33, 34, 35, 37, 60), and a read changes nothing on the disk and no stamp (33, 34);
  - the bounds hold as before, from `size()` and from the read (39, 40, and `read(3)` of 41);
  - a file of the mode `0o000` is `Read` with `PermissionDenied`, now from the open; as the user 0 the case ends before the read, as before (28);
  - a file that was replaced gives its new bytes, one that is gone is `Read` with `NotFound`, and one that became a folder is opened, found to be a folder and is `NotAFile` (41);
  - a file that became a named pipe is opened without waiting, found to be a named pipe and is `NotAFile` (42).

  The notes of 134 (“Task 135”) say the same of the order “question, then open”.

### 10.5 Why no frozen case of kind A of 132 changes what it expects

The cases 21 to 32 read a file. With CS1: nothing there is `Read` with `NotFound` (21, 25 a); a folder is opened and found to be one (22, 30 d); a link to `/dev/null` is opened without waiting and found to be a device (23 a); a socket cannot be opened, and the question of O7 names it (23 b); a named pipe is opened without waiting and found to be one (24); a link gives the mode of its target (25 b, c); a path through a file is `Read` (26); every mode of 27 passes and every mode of 28 is `OpenToOthers`, all with a file of the user who runs the tests, so step 2 passes; the modes of 29 do not let the owner read, which is `Read` with `PermissionDenied`, and as the user 0 the case ends early as before; the order of 30 is kept by CD4; 31 and 32 read as before.

### 10.6 The frozen tests

Part 2 changes no assertion and no expected value of a frozen test. It rewords what the tests say about an open, because it would be untrue afterwards: a correct `pero-config` now opens a named pipe, without waiting. The acceptance test author of 136 makes these changes and no other in the two targets; the main session records the new commit (`CLAUDE.md`, “Tests”).

| File | Line today | Change |
| --- | --- | --- |
| `tests/acceptance/tests/config_secrets/reading.rs` | 106: `fn case_24_a_named_pipe_is_refused_without_being_opened()` | The name becomes `case_24_a_named_pipe_is_refused_without_waiting` |
| the same | 107 to 108: “Nothing opens the pipe during the whole test: not the test, and not a correct provider.” | “The test never opens the pipe. A correct provider opens it without waiting, finds a named pipe and closes it.” |
| the same | 115 to 117: “a provider that opened the pipe, when it is built or in a call, would wait in `open` for a writer that never comes” | “a provider that opened the pipe with an open that waits, when it is built or in a call, would wait in `open` for a writer that never comes” |
| `tests/acceptance/tests/config_sources/main.rs` | 39: “Nothing ever opens a named pipe: not a test, and not a correct `pero-config`.” | “No test ever opens a named pipe; a correct `pero-config` opens one only without waiting.” |
| `tests/acceptance/tests/config_sources/reading.rs` | 114: `fn case_42_a_file_that_became_a_named_pipe_is_refused_without_being_opened()` | The name becomes `case_42_a_file_that_became_a_named_pipe_is_refused_without_waiting` |
| the same | 126: “Nothing opens the pipe: a read that did would wait for a writer that never comes.” | “The test never opens the pipe: a read that waited in its open would wait for a writer that never comes.” |
| `tests/acceptance/tests/config_sources/support.rs` | 184: “Nothing ever opens the pipe.” | “No test ever opens the pipe.” |
| the same | 331 to 332: “a function that opened a named pipe would wait for a writer that never comes” | “a function that opened a named pipe with an open that waits would wait for a writer that never comes” |

These lines stay as they are, because they stay true: `config_secrets/main.rs` 29 to 30 (“no test opens the named pipe of case 24 or writes to it”), `config_sources/files.rs` 76 (the scan opens nothing), and `config_spaces/files_folder.rs` 157 (CD8).

New cases of kind A go into the new target `tests/acceptance/tests/config_open/` (cases 101 to 108), not into a frozen file.

### 10.7 What stays in the backlog

- The four holes in the frozen lists of 132 that its code review 1, finding 5, recorded: a backslash in single quotes (cases 37 and 39), `names` of a child whose parent’s file is missing (case 54 b), `export` followed by a tab (case 44), and the mode bits above `0o777` (case 28). None of them is about the open. The first three are about the lines of a file and about inheritance. For each, 132 added a unit test in its second development round. The fourth meets this task in one place, and is covered there: case 4 of this task holds `mode()` for a mode with a bit above `0o777`. Widening four frozen lists of another task would add a review surface that the board line does not ask for.
- The four minor findings of 133, code review 1, and the eight of 134, code review 1: they are about tests and comments of `access` and of the scan, not about the two reads.
- 132, code review 1, finding 4, second half (E8 against the reason of D10): about the lines of a file.

### 10.8 What the window still is

After part 2, a user who may write the folder of a secrets file, or a folder above it, **cannot**:

- make the daemon wait: whatever the path names at any moment, the open returns;
- make the daemon read a file whose kind, owner or mode it did not check: the checks and the read are on one handle;
- give the daemon a file of their own: it is refused for its owner, also where the daemon could read it (the user 0; an access list on macOS).

Such a user **can still**:

- put another file there that passes every check: a regular file of the user of the daemon without a bit for others. A link to the secrets file of another space is one, and so is a file that a step wrote, because every step runs as the user of the daemon (concept, “Access to spaces”, known limitation). The steps of the space then get those values;
- remove or replace the file so that every call for the space fails;
- make the daemon open, for reading and without waiting, a named pipe or a device of their choice, which is then closed (section 12).

So the note of 132 for 232 and 302 stays, in the wider form that 132, code review 2, asked for: every folder on the path of a secrets file, and for a link every folder on the path of what it leads to, must be writable only by the user of the daemon or an administrator; and the file belongs to the user of the daemon and has the mode `0600`. The daemon checks the last sentence and nothing of the first.

## 11. Notes for other tasks

- **136-config-open.** Section 10.
- **018-platform-mode-nofollow.** It shares no code with this task. It changes the mode of the socket file without following a link and opens nothing; a socket cannot be opened by its path (D6), so it can use neither `open_regular` nor `OpenedFile`. What it may reuse is `EntryKind`, to say what it found in the place of a socket, and the form of the error: the path as a `PathBuf` and the error of the system as the source. It needs a foreign call, so unlike this task it adds an `unsafe` block.
- **A later “open beneath”** (from the design of 113; not built, and only if the person asks). It would return a handle of a folder, which `OpenedFile` is not: `OpenedFile` promises a regular file that is open for reading. It also needs calls that `std` does not have, so its code is in `src/sys/` with `unsafe`. It still belongs to this family and not to a second one: it lives in `src/open.rs`, takes `LastLink` and answers with `EntryKind`; and its second half, the open of a file beneath such a folder, ends in the private `look` of R3 and returns the `OpenedFile` of this task. `look` takes an opened file, and a path only for its error, for exactly that reason.
- **115-state-log-open** (backlog). `open_regular(path, LastLink::Refuse)` is the open that 112, section 12, asks for: it never waits, it follows no link at the last component, and it gives the kind and the size from the handle. Links in the folders above are followed (L3).
- **232, 302.** The last paragraph of 10.8.
- **300.** After 136, a read of a secrets file and a read of a workflow file cannot be made to wait by another process. They can still take the time of a volume, so the advice of 134 to run a reload on a blocking thread stays.
- **Backlog, `pero-config`.** The read of the main file and of the space files (`src/file.rs`, 130 P6 and P7) looks at the path and then opens it. A named pipe put there between the two holds the start of the daemon. Only who may write the folder of the main file can do it.

## 12. Known limits

- **An entry that is not a regular file is opened for a moment.** The call opens what the path names before it knows what it is, for reading and without waiting, and closes it at once (O6). For a named pipe this lets a writer that was waiting in its own open go on, and its write then finds no reader. For a device the open can have an effect of its own, as with a tape; `O_NOCTTY` keeps a terminal from becoming the controlling terminal. Today such an entry is not opened unless it is put there between the look and the open, which a user who can write the folder achieves within some thousand reads (132, code review 1). So a look before the open would protect only against a mistake in a space file, not against that user. A person who wants it back can have it in part 2 as one more question in front of the open; it changes no result.
- **A volume that hangs holds the call** (N3). `O_NONBLOCK` does nothing for a regular file on a mount that does not answer (134, design review 1, finding 8).
- **A lease on Linux.** The open of a file on which another process holds a lease fails with `WouldBlock` instead of waiting; it is an `Io`. Not tested: taking a lease needs a foreign call, which the test crates do not make.
- **The kind in an error can be that of another entry** when the path changes during the call (K5). No `Ok` is affected.
- **`Other`** cannot be made on either system by a test; only the reviewer holds its mapping.
- **Messages hold the path as `Path::display` writes it**, as those of `write_atomic` do: a control character in a path is not replaced. The callers of part 2 build their own messages.

## 13. Assumptions

Each is also in `docs/open-questions.md`, under `## 135-config-secrets-open`.

- A1. The open comes first; nothing is asked about the path before it (D2).
- A2. `LastLink::Refuse` is built now, for 115 (D8).
- A3. After a failed open one question about the path chooses the error (D6).
- A4. The handle stays without waiting (D4).
- A5. The values are the mode, the owner and the size, and no other (D7).
- A6. The platform refuses nothing for a mode or an owner (D11).
- A7. `pero-config` depends on `pero-platform` (CD1).
- A8. The owner of a secrets file must be the user of the daemon (CD3).
- A9. A secrets file that its owner may not read is `Read`, not `OpenToOthers` (CD6).
- A10. Frozen tests of 132 and 134 are reworded, and new cases get a new target (CD7).
- A11. The reads of the main file and of the space files stay as they are (CD8).
- A12. The holes of the frozen lists of 132 and the minor findings of 133 and 134 stay in the backlog (CD9).
- A13. A swap is tested by number, not at a chosen moment (D15).

## 14. Unverified

Nothing of this design ran on Linux. The prototype ran on macOS (Darwin 27.3, arm64) and was compiled for `x86_64-unknown-linux-gnu`. The first run on Linux is the check of the pull request.

| What the specification expects of Linux | From | The case that runs it first |
| --- | --- | --- |
| The open of a named pipe without a writer, for reading with `O_NONBLOCK`, returns at once | `fifo(7)` | 10 |
| The open of a socket by its path fails (`ENXIO`); the question of O7 names the socket | `open(2)` | 14 |
| A folder can be opened for reading | `open(2)` | 12 |
| `O_NOFOLLOW` fails on a link at the last component (`ELOOP`) | `open(2)` | 15 to 18 |
| A path through a regular file gives the kind `NotADirectory` | `std` | 21 |
| The owner of a file may set its set-user-id bit, and the bit is kept | `chmod(2)` | 4 |
| `/bin/sh` leads to a regular file of the user 0 | The usual layout; on the runner of the pull request check it is a link to `dash` | 6 |
| A symbolic link can be renamed over another in one step | `rename(2)` | 24, 25 |

## 15. Files and size

Part 1: `src/open.rs` about 110 lines of code and documentation and 60 of unit tests; `src/sys/mod.rs` about 20 lines; `src/lib.rs` 3 lines; the acceptance target about 700 lines. Part 2: about 60 changed lines in `pero-config`, six reworded comments and two names in frozen tests, and an acceptance target of about 450 lines.
