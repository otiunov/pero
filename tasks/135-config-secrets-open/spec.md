# 135-config-secrets-open: specification

Design iteration 2.

Task 026-platform-open-swap-answer changed statements of this specification after the first failure of the target `platform_open` on Linux (run 52703623407 of the pull request check, the cases 24 and 25), without a change of the function, of a type or of a signature. Changed: K5; W5; C1; in section 7, point 3 of “From the handle”, the first paragraph of “What the count shows”, one sentence of “Load”, T1 and T4; in section 11, the notes for 136 and for 115; in section 12, the end of the point on the kind in an error and one new point after it; and the row of `rename(2)` in section 14. The old and the new text of each stand in section 8 of `tasks/026-platform-open-swap-answer/spec.md`. This file holds the new text, and it holds from the merge of 026.

Task 136-config-open changed texts of this specification, after the person had decided on 2026-12-30 that a secrets file or a workflow source may lie behind a symbolic link that is replaced while the daemon runs, and after the design of 136 had run on Linux what 026 had read from the sources. Nothing of the function, of a type or of a signature changed. Changed: one sentence of K5; in section 11, the notes for 136, for 115 and for 232 and 302; in section 12, the point on a symbolic link that is replaced. The old and the new text of each stand in section 8 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.

Task 034-platform-open-macos-26 changed statements of this specification after the first failure of the target `platform_open` on a runner with macOS 26 (run 52986044610 of the workflow `check-macos`, the cases 24 and 25), without a change of the function, of a type or of a signature. Changed: K5; W5; in section 7, point 3 of “From the handle” and T4; in section 12, the end of the point on the kind in an error and one new point after the point on Linux; and the row of `rename(2)` in section 14. The old and the new text of each stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 034.

Task 035-platform-open-slash-macos-26 changed statements of this specification after the frozen case 15 of the target `platform_open` failed on a runner with macOS 26 (run 53032967790 of the workflow `check-macos`): for the path of a link to a regular file followed by `/`, opened with `Refuse`, the system opened the file, and the function handed it out. The function changed: a path that asks for a folder gets no file, whatever the system answers. No type and no signature changed. Changed: O5, O6 and O7; a new point O10; one row of K1; L2; E2; W5; R4 and a new point R6; one new point in section 12; and one row of section 14. The old and the new text of each stand in section 11 of `tasks/035-platform-open-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 035.

Task 037-platform-mode-slash-macos-26 changed one point of this specification, R6, without a change of `open_regular`, of a type or of a signature: the private function and the constant of O10 became visible inside the crate, because `set_socket_mode` and `write_atomic` judge a path by the same rule. The old and the new text stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

This file is the specification of the task 135 and of nothing else: the open in `pero-platform`. The board line crossed two crates, so the task was split (section 2). The other part, the two callers in `pero-config`, is the task `136-config-open`, which gets a design and a design review of its own. What iteration 1 wrote for it is in `draft-136.md` in this folder. That file is a draft and no specification: nothing in it is approved, nothing in it binds this task, and no test of this task is written from it.

## 1. Scope

The board line: part “Platform, then Config and spaces” (crates `pero-platform` and `pero-config`). Proposed by 132, code review 1, finding 3: the secrets file is looked at by its path and then opened by its path, so a user who may write its folder can swap the entry in between: a named pipe holds the daemon in `open`, and a file with a wider mode is read. An open for reading that never waits, with the kind, the mode and the size taken from the opened file, in `pero-platform`, used by the secrets read of 132 and by `WorkflowFile::read` of 134.

In scope of this task, in `pero-platform`:

- One function, `open_regular`, that opens a regular file for reading without waiting and hands out only a regular file, with its mode, its owner and its size taken from the opened handle.
- Its types: `OpenedFile`, `LastLink`, `EntryKind`, `OpenError`.
- A new acceptance target, `tests/acceptance/tests/platform_open/`.

Out of scope of this task:

- The callers in `pero-config`, the changed statements of 132 and 134 and their frozen tests: the task 136-config-open (section 10).
- A change of the mode of a file without following a link: 018-platform-mode-nofollow (section 11).
- An open of a folder beneath another (“open beneath”): not built (section 11).
- The log read of the state store: 115-state-log-open, a waiting task of the state store (section 11).
- A read helper, a check of the mode or of the owner, a look at the folders above the file: the platform reports, the caller decides (D10, D11).
- `write_atomic` and every other item of the crate: unchanged.

## 2. Split

A task owns one crate and fits one pull request (`CLAUDE.md`, “Roles and the loop”, “Main session and the board”). The open is a platform function with tests of its own; the callers change two merged specifications and frozen tests of two other tasks. They are two tasks, and the main session has put them on the board so.

| Id | Crate | Scope | Depends on |
| --- | --- | --- | --- |
| `135-config-secrets-open` (this task; it keeps its id, its folder and its branch) | `pero-platform` | `open_regular` and its types; the acceptance target `platform_open` | Nothing that is not merged |
| `136-config-open` (waiting; a design and a design review of its own) | `pero-config` | The secrets read of 132 and `WorkflowFile::read` of 134 call `open_regular`. Which statements of 132 and 134 change with that, and what becomes of their frozen tests, is decided by its own design | 135 |

- `300-assembly` depends on 136, and through it on 135.
- `115-state-log-open`, a waiting task of the state store, depends on 135 alone.
- `018-platform-mode-nofollow` is the next task of `pero-platform`; it shares no code with this one (section 11) and runs after it, because one task of the crate runs at a time.
- The id 135 says `config`, while the crate is `pero-platform`. The id stays: W1 and the board say which crate the task owns.
- `draft-136.md` in this folder holds what iteration 1 of this design wrote for 136: the changed statements of 132 and 134, the cases and the assumptions, moved there unchanged, and with them the notes of design review 1 for its designer. It is a draft and no specification. Design review 1 read it for one question, whether the callers can be built on the interface of this task without changing it later, answered yes, and approved and rejected nothing of it. The designer of 136 starts from it, is bound by nothing in it, and writes `tasks/136-config-open/spec.md` and `test-cases.md`. The acceptance test author of 135 does not read it.

## 3. Decisions

- **D1. The open is a function of `pero-platform`.** An open that does not wait needs the flag `O_NONBLOCK`, which `std` does not name and whose number differs: `0x4` on macOS and `0x800` on Linux. `O_NOFOLLOW` differs even between two Linux machines (`0x20000` on x86-64, `0x8000` on ARM), and the number `0x100` is `O_NOFOLLOW` on macOS and `O_NOCTTY` on Linux. So no crate writes such a number: other crates call a function and get values. Reason: `CLAUDE.md`, “Platform module” (the only crate that calls the operating system beyond what `std` and Tokio offer); 134 D19.
- **D2. Open first, then ask what was opened.** The path is not looked at before the open. Every look by path can be out of date at the open: in the probes of 132, code review 1, a reader was held in `open` after 11 628 reads, and a file with the mode `0644` was read 25 times in 148 357 reads. With the open first there is no window: one handle is asked and read. Reason: the board line (“the kind and the mode taken from the opened handle”). Assumption A1, because an entry that is not a regular file is now opened for a moment and closed (section 12). Whether a caller also looks at the path in front of the call is a question for the person and a matter of the callers, so of 136; the function is the same for both answers (section 10).
- **D3. Only a regular file is handed out.** Anything else is closed inside the call and is an error. Every caller refuses it (132 F2, 134 B2, 112 FI1), and a value that can only be a regular file cannot be read by mistake. Reason: the board line (“the kind … taken from the opened handle”); the concept names only files in these places (“Secrets”: “an env file per space”; “Spaces and sources”: workflow files).
- **D4. The open is asked not to wait: `O_NONBLOCK`, and the flag stays on the handle.** Without it the open of a named pipe waits for a writer, and the daemon runs on one thread (`CLAUDE.md`, “Async runtime”). On a regular file on a disk the flag changes nothing, at the open or at a read. It stays on the handle because clearing it needs a foreign call, and because a read that would wait should fail and not wait (H2). Assumption A4.
- **D5. `O_NOCTTY`.** A terminal that is opened must not become the controlling terminal of a daemon that has none. `std` does not set the flag. Reason: `CLAUDE.md`, “Platform module”: such a detail of the system belongs here and nowhere else.
- **D6. After a failed open, one question about the path decides only which error is returned.** A socket cannot be opened by its path at all: macOS answers with the error number 102 (measured), Linux with `ENXIO` (documented). The frozen case 23 (b) of 132 expects “not a regular file” for a socket, and a named pipe or a folder that may not be read should be named as what it is. The numbers of the errors are not interpreted; the question is asked after every failed open. Its answer can only turn one refusal into another. Assumption A3.
- **D7. Three values come with the handle: the mode, the owner and the size.** They are read once, from the handle, at the open. The mode is what 132 checks and the size what 134 checks. The owner is what makes a mode mean something (H5): the concept says “readable only by the daemon’s user”, and a caller can hold a file against that only with both. Whether a caller refuses a file for its owner is decided in 136 and by the person; the value stays for both answers (section 10). No dates and no identity of the file: no caller asks, and `into_file()` gives a `std::fs::File` whose `metadata()` asks the same handle. Assumption A5.
- **D8. The caller chooses what a link at the last component means.** `LastLink::Follow` is what 132 (D7, F3, frozen case 25) and 134 (A5) need: an operator may make the secrets file a link, and a clone may hold links. `LastLink::Refuse` is for the log read of the state store: 112, section 12, says “‘follows no link’ is asked of the design of 135, as an option of its open, or 115 gets a platform part of its own”. It is one flag and one value of an enum now, and a whole task of the crate later. That caller is waiting: 115 is on the board and depends on this task, and its reason is measured. The shape of the log read of 112 as it is today, a look that follows no link and then an open that follows links, returned the bytes of the wrong file under a swap, in every round of the probes of design review 1 and of iteration 2 (section 7). Case 43 holds `Refuse` against that shape. Links in the folders above the last component are always followed; refusing those is “open beneath” (section 11). Assumption A2.
- **D9. No `unsafe` and no choice by system.** `std::os::unix::fs::OpenOptionsExt::custom_flags` passes the flags, `File::metadata` asks the handle, `MetadataExt` and `FileTypeExt` read the answer; all are `std` and the same on both systems. `libc` gives three constants, which have the same names on both systems. Reason: `CLAUDE.md`, “Code rules” (`unsafe` only with a written reason; here there is none to write).
- **D10. No read helper.** The callers bound their reads themselves, as they do today: 132 reads at most `MAX_FILE_BYTES + 1` bytes (1 048 577), 134 at most `max_bytes + 1`, where the reload passes `pero_workflow::MAX_WORKFLOW_BYTES` (262 144), and 115 will seek. Section 6 says what such a read may rely on. Reason: `CLAUDE.md`, “Design rules”, the lightness budget: nothing is added that no caller needs.
- **D11. No policy.** The function reports the mode and the owner and refuses nothing because of them, and it does not look at the folders above. Which mode is too wide is a rule of the secrets file (132 D8), not of the platform. Assumption A6.
- **D12. A plain synchronous function without a clock.** A named pipe does not hold it, and it asks the system not to wait at the open (N1), so it may be called on the thread of the daemon (`CLAUDE.md`, “Async runtime”: small files are read in place). A caller that reads a large file chooses its thread.
- **D13. The path is a `&std::path::Path` and an error holds a `PathBuf`,** as `write_atomic` of 014 does. The callers in `pero-config` hold UTF-8 texts (`CLAUDE.md`, “Paths”) and build their own errors.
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
    /// The twelve permission bits of the file, `st_mode & 0o7777`, as they were when the
    /// handle was asked, right after the open. The owner of the file can change them at any
    /// time, so they say who may read the file only together with `owner()`.
    pub fn mode(&self) -> u32;
    /// The user id of the owner of the file.
    pub fn owner(&self) -> u32;
    /// The size of the file in bytes when the handle was asked, right after the open.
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
- O5. The handle is a regular file, and the path does not ask for a folder (O10): the call is `Ok` with an `OpenedFile` that holds this handle and the values V1 to V3 of that answer. (Text of 035: the words on a path that asks for a folder.)
- O6. The handle is not a regular file: the call is `OpenError::NotRegular` with the kind that the handle has (K2), unless the path asks for a folder and the handle is not a folder (O10). The handle is closed before the call returns, and no byte was read from it. (Text of 035: the exception.)
- O7. When the open fails, the system is asked once what the path names: with links followed for `Follow`, and without following a link at the last component for `Refuse`. When it answers, and what it names is not a regular file, the call is `NotRegular` with that kind (K2); for a path that asks for a folder, only when what it names is a folder (O10). In every other case, which is a question that fails, a path that names a regular file, or a path that asks for a folder and names something that is not one, the call is `Io` with the error of the open, not of the question. (Text of 035: the two clauses on a path that asks for a folder.)
- O8. The answer of O7 is used for nothing else: no `OpenedFile` comes from it. A call asks the file system at most these: the one open, and then either the one question to the handle or the one question about the path.
- O9. The call reads no byte of any file, writes nothing, creates and removes nothing, takes no lock and changes no mode.
- O10. A path asks for a folder when its bytes end with `/`, or when its last part, which is the bytes behind its last `/` or the whole path when it has none, is `.` or `..`. The empty path asks for none. This is read from the text of the path alone, and the system is not asked for it. For such a path the call is never `Ok`, and it is `NotRegular` only with `Folder`. When the open succeeds and the handle is a folder, O6 holds. When the open succeeds and the handle is anything else, a regular file included, the handle is closed before the call returns, no byte was read from it, and the call is `Io` with the path as it was given and a source that the function makes: its kind is `std::io::ErrorKind::NotADirectory`, it has no number of the system, and its text is `the path asks for a folder and the entry is not a folder`. When the open fails, O7 holds with its exception: the call is `NotRegular` with `Folder` when the question names a folder, and otherwise `Io` with the error of the open. The rule is the same for `Follow` and for `Refuse`, and it adds no question to those of O8. (Text of 035: the point. Its cases are in `tasks/035-platform-open-slash-macos-26/test-cases.md`.)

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
  | A path that ends in `/` or `/.` behind a link to a folder, such as `<link>/` | `NotRegular`, `Folder` | the same, and not `Link`: the link is not the last component of such a path, and the system resolves it (L2) |
  | A path that ends in `/` or `/.` behind a link to a regular file | `Io`, kind `NotADirectory`: the error of the system, or the one of O10 where the system opens the file (text of 035) | the same |
  | Nothing; the empty path | `Io`, kind `NotFound` | the same |
  | A path through a regular file, such as `<file>/x` or `<file>/` | `Io`, kind `NotADirectory` | the same |
  | A path through a folder that the user may not enter | `Io`, kind `PermissionDenied` | the same |
  | A path with a NUL byte | `Io`, kind `InvalidInput`, without a number of the system (E2) | the same |

- K2. The kind of an entry, from what the system calls it: a directory is `Folder`, a FIFO is `NamedPipe`, a socket is `Socket`, a character device and a block device are `Device`, a symbolic link is `Link`, and everything else that is not a regular file is `Other`.
- K3. `Link` is answered only with `Refuse`. With `Follow` a link is never an answer: the kind is that of what the link leads to.
- K4. The rows “may not read” and “may not enter” are about what the system allows the user of the process, and the call adds nothing to that. A user id 0 with the usual rights of that user is allowed both, so for it such a file is `Ok`. A user id 0 without the right to pass over permissions, as in a container that dropped it, is refused like any other user, and a system may refuse a file to every user, as macOS does for some.
- K5. When the path comes to name something else during the call, an error may be the one of the entry before or of the entry after, and for a failed open the kind in `NotRegular` may be that of an entry that was not the one the open met. One instance has a case (43): with `Refuse`, when the open meets a link and the question of O7 then meets a regular file, the call is `Io` with the error of the open. That is the error of the system for a link that may not be followed, and it has the number that the system gives for a link in a circle. A second instance has cases (24 and 25), and it is the answer of neither entry: on Linux, when the last part of the path is a symbolic link that is followed, and that link is replaced by another during the call, the call can be `NotRegular` with `Folder` although the path names no folder before or after. This was seen, in run 52703623407 of the pull request check, and nothing is handed out then. A third instance has no case here. It was read from the sources of Linux (026, section 3.4) and then seen, in the probe of the design of 136 on ext4 (136, section 2, M5 to M7): when a symbolic link that stands for a folder above the last part of the path is replaced during the call, the system can look the rest of the path up from the folder that holds the link, or from `/`, and the call is then `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name there. By the same sources a link that is removed does the same; that was not run. (Text of 136: “and then seen”, with the place of its numbers, and the sentence on a link that is removed. The sentence began “A third instance was not seen and has no case; it is read from the sources of Linux (026, section 3.4)”.) A fourth instance has the same two cases (24 and 25), and it is the answer of neither entry either: on macOS, when the last part of the path is a symbolic link that is followed, and that link is replaced by another during the call, the call can be `Io` with the path as it was given and a source that is an error of the system of the kind `InvalidInput`. This was seen, in run 52986044610 of the workflow `check-macos`, on a runner with macOS 26 and never on macOS 27, and nothing is handed out then. By what was read of the sources of that system, a replaced link that stands for a folder above the last part can do the same, with either `LastLink`; no case here stages that (034, section 3). (Text of 034: the fourth instance.) Where no symbolic link on the path is replaced during the call, an error is the one of the entry before or of the entry after (case 44). An `Ok` is always the file that the system opened, with the values and the bytes of that one file (V4, L2); which file that is through a link that is being replaced is the answer of the system, and the function cannot tell. (Text of 026: the second and the third instance, the sentence on a path without such a link, and the last sentence, which stands in the place of “An `Ok` is never touched by any of this (V4, L2).”)

### Links

- L1. `Follow`: a link at the last component is followed, through as many links as the system follows.
- L2. `Refuse`: the open itself does not follow a link at the last component (O2 d), so no `OpenedFile` is ever what such a link leads to, whatever the path names at that moment. A path that ends in `/` or `/.` does not have the link as its last component: the system resolves it through the link. Such a path asks for a folder, and the function itself holds that it reaches a folder or an error and never an `OpenedFile` (O10, K1): the system is not relied on for that, because one was seen to open the regular file behind the link for such a path (section 12). (Text of 035: these two sentences, which stand in the place of “the system resolves it through the link, and such a path can only reach a folder, never an `OpenedFile` (K1).”)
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
- H4. `size()` is a value of the moment of the question of O4, right after the open, and bounds nothing: a file can grow or be cut afterwards, and a read gets what the file holds when it reads.
- H5. `mode()` and `owner()` are values of that same moment. The owner of a file can change its mode at any time: before the open, between the open and the question, and afterwards. So a mode says who else may read a file only for a file whose owner the caller trusts: a file of another owner that reports `0600` may have been open to all when it was opened. A caller that draws a conclusion from `mode()` looks at `owner()` as well.

### It never waits

- N1. The call asks the system not to wait at the open (O2 a), and it does nothing else that could wait for another process. What the tests hold of this is the named pipe: for a named pipe that nobody has open for writing the call returns `NotRegular` with `NamedPipe`, where an open without that property waits for a writer for ever. Beyond the named pipe the property is asked for and not shown: a device answers as its driver decides, a lease on Linux is documented and not tested (section 12), and a file system that another process serves takes the time of that process (N3).
- N2. The call is a plain function: it starts no thread, takes no clock, keeps nothing between calls and may be called from several threads at once.
- N3. What the call does take is the time of the file system: finding the path, the open and one question. On a volume that hangs, the call hangs with it (section 12).

### Errors

- E1. `path` in an error is the path that was given, unchanged.
- E2. `source` of `Io` is the error of the open, or of the question of O4 when that one failed, unchanged: its kind and its number are those the system gave. Two errors do not come from the system. A path with a NUL byte is refused by `std` before the system is asked, with the kind `InvalidInput` and without a number. And for a path that asks for a folder, when the system opened something that is not a folder, the source is the one that the function makes, with the kind `NotADirectory` and without a number (O10). (Text of 035: “Two errors”, and the last sentence.)
- E3. The messages are `cannot open <path> for reading` and `<path> is <kind>, not a regular file`, with the path as `Path::display` writes it and the kind as section 4 lists the texts. `Io` has its source as the next link of the chain; `NotRegular` has none.
- E4. The call does not panic. An open that a signal interrupted is tried again by `std`.

### Workspace

- W1. The task changes these files and no other: `crates/pero-platform/src/open.rs` (new), `crates/pero-platform/src/lib.rs` (the module, the re-exports, one sentence of the crate documentation), `crates/pero-platform/src/sys/mod.rs` (R1), the new target under `tests/acceptance/tests/platform_open/`, this task folder, and the section `## 135-config-secrets-open` of `docs/open-questions.md`, which the design wrote. `crates/pero-platform/Cargo.toml`, the root `Cargo.toml`, `Cargo.lock`, `tests/acceptance/Cargo.toml` and `CLAUDE.md` are unchanged.
- W2. The task adds no `unsafe` block, no `#[allow(unsafe_code)]` and no `cfg(target_os)`, and it calls no foreign function. No line that the task adds below `crates/pero-platform/src` holds the text `unsafe`, `allow(unsafe_code)`, `cfg(target_os` or `fcntl`, in a comment either. The rule is about that folder only: the task folder and the acceptance target name these texts, because they have to say what is searched for.
- W3. The frozen targets `platform` and `platform_group_members` are unchanged and pass.
- W4. `scripts/check.sh` passes, and the lint for the target of the other system passes (014 W5, its case 83).
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5; that of `open_regular` names N3, the first point of section 12, the two points of section 12 on a link that is replaced, on Linux and on macOS, and the point of section 12 on a path that ends in `/`, and that of `mode()` names H5. (Text of 026: the point on a link that is replaced. Text of 034: the second of the two points. Text of 035: the point on a path that ends in `/`.)

## 6. What a caller may rely on

This answers what a read after the open gets. The statements are consequences of section 5 and are checked with it.

- C1. One file. Everything a caller learns from an `OpenedFile` and everything it reads from its file is of one and the same file: the one that the system opened for the path. A caller that checks `mode()`, `owner()` or `size()` and then reads has checked the file that it reads, and not another. What the three values say about that file is of one moment (H4, H5): the size bounds no read, and the mode means something only together with the owner. When nothing changes the path during the call, the file that the system opened is the one that the path names (K1); when a symbolic link on the path is replaced during the call, K5 and section 12 say what the system can open. (Text of 026: the words “the one that the system opened for the path”, which stand in the place of “the one that the path named at the open”, and the last sentence.)
- C2. A bounded read. A caller that must not hold more than `n` bytes reads through a bound, `file.take(n + 1).read_to_end(&mut bytes)`, and treats more than `n` bytes as too large, as 132 F2 and 134 B2 do. `size()` may be used to refuse early; it does not replace the bound (H4): a file that grew after the open still gives at most `n + 1` bytes, and one that was cut gives fewer bytes than `size()`, which is no error.
- C3. A read that would wait. `read_to_end` returns the error `WouldBlock` (H2). It is an error of the read like any other; a caller does not try again and does not wait. Only a file that the system calls regular and whose read can wait gives it, such as some files that a kernel offers.
- C4. Nothing is checked for the caller: not the mode, not the owner, not the folders above (D11).

## 7. How it is tested

The cases are in `test-cases.md`. The rules T1 to T7 bind every acceptance test of the new target.

**“Never waits” without real time.** A named pipe that no process has open for writing is the fixed case: the open of such a pipe waits for ever unless it has O2 (a). The call runs on a thread of its own and sends its result through a channel; the test polls the channel with `pero_acceptance::wait_for`. A correct function answers at once. A function that waits makes the watchdog of `wait_for` end the test as a failure, and the waiting thread ends with the test process. Nothing sleeps and no time is measured.

**“From the handle”.** Three things hold it:

1. Fixed, through the interface: after the call has returned, the test gives the path to another file with another mode, size and content, or removes it. The values and the bytes stay those of the first file (cases 7 and 8). This fails a function that asks the path when a value is asked for, and one that does not read from the handle it looked at.
2. Fixed, in the crate: a unit test gives the private function `look` (R3) a handle whose path names another file by then, and gets the values and the kind of the handle (cases 27 and 28). This fails a `look` that asks the path. A reviewer reads that `open_regular` is the open and then `look` (case 30).
3. By number, through the interface: a thread gives the path to one of two entries in turn, while another calls again and again (the cases 24, 25, 43 and 44, with the convention “The swap” of `test-cases.md`). The entries are two files in case 24, a file and a named pipe in case 25, and in case 43, which calls with `Refuse`, a file itself and a symbolic link to another file. In the cases 24 and 25 each entry comes under the name by a symbolic link; in case 44 the entries are the two files of case 24, and each comes under the name itself, by a hard link. Every answer must be one that the case allows. In case 24 that is the mode, the size and the bytes of one and the same file. In case 25 it is that file or `NamedPipe`, and every call returns. In case 43 it is the file itself, `Link` or the one `Io` of K5, and never an `Ok` of the file behind the link. In case 44 it is the mode, the size and the bytes of one and the same file, and nothing else on either system. On Linux, and only there, the cases 24 and 25 allow one answer more, `NotRegular` with `Folder`: the second instance of K5, an answer of the system for a link that is replaced while it is followed, which need not come. On macOS, and only there, the cases 24 and 25 allow another answer more, `Io` whose source is an error of the system of the kind `InvalidInput`: the fourth instance of K5, an answer of that system for a link that is replaced while it is followed, which need not come either. (Text of 034: this sentence, and the words “those two answers” in the next, which said “that answer”.) Apart from those two answers a correct function cannot fail these cases, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step. A function that asks the path and then opens it, or opens it and then asks the path, fails them by number. The precedent is case 84 of 014, a writer that is ended at a moment nobody chose. (Text of 026: case 44, how the entries of the cases 24 and 25 come under the name, the answer of Linux, and the words “Apart from that answer”.)

A swap between a look and an open cannot be staged at a chosen moment, so no fixed case can show the difference between “open, then ask the handle” and “open, then ask the path”. For `Follow`, point 2 and the reviewer hold it exactly, and point 3 holds it from outside. For `Refuse`, the unit test 29 holds the flag, the reviewer holds its use (case 31), and case 43 holds from outside what L2 promises, against the shape that the log read of 112 has today: a look that follows no link, then an open that follows.

**What the count shows.** A round of a swap ends when the reader has made 20 000 calls, the name was moved 3 000 times and the reader has seen both entries; in case 43 the floor is 2 000 moves, because every second move needs a new hard link, which is slow to make, and in case 44, where every move needs one, it is 1 000. A round ends at once at the first answer that is not allowed. A case is several such rounds, one after the other, each in a temporary folder of its own and with a wait of its own: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says; and a case writes the numbers of the rounds that passed in one line to standard error. On Linux the first round of a run of the target also writes one line with the kernel, the processors and the mount that holds its folder, against which those numbers are read. (Text of 026: the floor of case 44, the two clauses on the rounds and the sentence on the line of Linux. What follows, and the table, are of iteration 2 and of single rounds on macOS; what was measured with the rounds is in section 9 of the specification of 026.) The probe of iteration 2 holds the function as section 8 binds it and six wrong shapes, and it ran exactly this rule on macOS (Darwin 27.3, arm64, 12 processors, an ordinary user; `notes.md`). It went on after the first answer that is not allowed, to count them:

| Function | Case | Alone | Under load |
| --- | --- | --- | --- |
| The specification | 24 | 20 rounds, no answer that is not allowed; a round took at most 0.46 s | 30 rounds, none; at most 8.9 s |
| The specification | 25 | 20 rounds, none; at most 0.46 s | 30 rounds, none; at most 8.8 s |
| The specification, with `Refuse` | 43 | 20 rounds, none; at most 0.69 s; the `Io` of K5 came 7 393 times in 4.96 million calls | 30 rounds, none; at most 4.7 s |
| A look, then an open that waits (the read of 132 today) | 24 | Failed in 20 of 20 rounds; at least 357 answers that are not allowed in a round | Not run |
| The same | 25 | The reader was held in `open` in 8 of 8 rounds, after 3 to 1 137 calls | Not run |
| A look, an open that waits, then the handle (the read of 134 today) | 24 | Passed in 20 of 20 rounds: its values are of the handle | Not run |
| The same | 25 | Held in 8 of 8, after 74 to 1 646 calls | Held in 30 of 30, after 60 to 11 865 calls |
| A look, then an open that does not wait | 24 | Failed in 20 of 20; at least 383 | Not run |
| The same | 25 | Failed in 20 of 20; at least 143 | Failed in 36 of 36; at least 37 |
| An open that does not wait, then the path is asked | 24 | Failed in 20 of 20; at least 2 757 | Not run |
| The same | 25 | Failed in 20 of 20; at least 1 364 | Not run |
| `Refuse`: a look that follows no link, then an open that follows (the log read of 112 today) | 43 | Failed in 20 of 20; at least 41 | Failed in 36 of 36; at least 21 |
| `Refuse`: an open that follows, then a look that follows no link | 43 | Failed in 20 of 20; at least 715 | Not run |

“Under load” is 18 copies of the probe at once: 36 busy threads on 12 processors, which all rename on one volume, at a load average of 20 to 32.

- **Load.** A round of a correct function ends by itself, and under that load it took at most 8.9 seconds against a watchdog of 60. A loaded machine does make a round longer: the load slows the file system, and the floors are counted in calls and moves, not in time. The four cases may run at the same time, as the test runner starts them; with the three cases of iteration 2 in one process a round then took 1.0 to 1.1 seconds. (Text of 026: “four”, and the words on the three cases of iteration 2.)
- **One processor.** The floors count the moves that were made, not the moves that the reader met. Where the two threads never run at the same time, a round can end with few moves met. The cases then still fail no correct function, and they may pass a wrong one: on such a machine the count says little. What a round cannot do is pass without having met the swap at all. The reader ends only when it has seen both entries, and a round in which it never does is ended by the watchdog and fails, with the numbers of the reader in its output.
- **The thinnest margin** is that of the shape that only case 25 fails, the read of 134 as it is today: case 24 passes it, because its values are of the handle, and the fixed case 10 passes it, because its look refuses the pipe. Alone it was held within 1 646 of the 20 000 calls in every round, under the load within 11 865. That is why the floor of calls stays at 20 000: with 10 000 a round under load was half as long, and this shape was then held as late as call 10 546 (`notes.md`).

**Rules for the acceptance tests**

- T1. Every test works in a new `tempfile::tempdir()`. Outside it a test opens `/dev/null` and `/bin/sh` for reading, through the function under test, and reads no byte of either. No test names `/dev/zero`, `/dev/random`, a terminal or any file of a user. On Linux the support of the swap cases reads, once in a run of the target and with `std`, what the system says of itself in `/proc/sys/kernel/osrelease` and `/proc/self/mountinfo`, and resolves the links in the path of one folder of a round, for one line of its output; no verdict depends on that line. (Text of 026: the last sentence.)
- T2. No test opens a named pipe itself or writes to one. A named pipe is made with the command `mkfifo`, which ends at once; no other process is started.
- T3. No test sleeps, reads the time or asserts how long something took. A call that could wait in a wrong implementation, which is every call whose path names or may name a named pipe, runs on a thread that is never joined, and the test waits through `wait_for`.
- T4. Both systems run every case. The acceptance crate uses no `cfg(target_os)` and no `unsafe`. No case expects different things of Linux and of macOS, with one exception: on Linux the cases 24 and 25 allow the answer `NotRegular` with `Folder`, on macOS they allow the answer `Io` whose source is an error of the system of the kind `InvalidInput` (K5; text of 034: the answer of macOS), and a swap case is 20 rounds on Linux and 2 on macOS. A test that must know the system asks `pero_platform::Platform::current()`. (Text of 026: the exception and the last sentence.)
- T5. A case that cannot establish what it needs fails with a message that names what is missing: `mkfifo` that cannot be run, a volume that does not keep a mode (a test reads every mode back after it set it), a `/bin/sh` that does not belong to the user 0, a hard link that cannot be made. No case passes silently without its check. One thing a case cannot establish and does not fail for: who runs the tests. The cases 6, 11, 12 (b), 22 and 23 give their verdict only for an ordinary user, which is every user id but 0. As the user id 0 such a case writes one line directly to `std::io::stderr()`, which the test runner does not hold back, of the form `platform_open: case N, run as the user id 0, did not check: <what>`; then it checks what its row names for that user, and it does not end early. The verdict of these five cases is given by the runs of this loop, which are all runs of an ordinary user, on both systems: the local runs on macOS and the job `check (ubuntu-latest)`, whose runner is not the user 0. A run as the user 0 is no verdict on them, on either system (section 14). A user id 0 without the usual rights of that user (K4) fails the cases 22 and 23 with their message.
- T6. A test that takes a permission away keeps the result, gives the mode back through a guard that also runs when the test fails, and only then checks the result, so that the temporary folder can always be removed.
- T7. A test names the variant it expects and treats every other result as a failure. For an `Io` it compares the path and `source.kind()`, never the text of the system.

## 8. The crate

| File | Change |
| --- | --- |
| `src/open.rs` | New: the items of section 4, the private function `look`, the unit tests 27 and 28 |
| `src/lib.rs` | `mod open;`, the re-exports `EntryKind`, `LastLink`, `OpenError`, `OpenedFile`, `open_regular`, and the sentence of the crate documentation that lists what the crate offers |
| `src/sys/mod.rs` | One safe function for the flags (R1) and its unit test 29 |

The private shape is bound, because the tests and the review of section 7 rest on it:

- R1. `src/sys/mod.rs` gains `pub(crate) fn open_flags(refuse_last_link: bool) -> i32`. It returns `libc::O_NONBLOCK | libc::O_NOCTTY`, and with `true` also `libc::O_NOFOLLOW`. It names the three constants, written with these paths, and writes no number; it is safe, and it has no `cfg`: the constants have these names on both systems. The lines that the task adds to this file hold none of the texts of W2, in the documentation of the function either.
- R2. `src/open.rs` contains none of the texts `unsafe`, `target_os` and `libc::`, in a comment either. As before, no file of the crate outside `src/sys/` contains `libc::`.
- R3. A private function `look(file: std::fs::File, path: &Path) -> Result<OpenedFile, OpenError>` is the only place that builds an `OpenedFile`. It asks `file.metadata()` once and nothing else; `path` is used only to fill an error.
- R4. `open_regular` is: `std::fs::OpenOptions::new().read(true).custom_flags(sys::open_flags(…)).open(path)`; then `opened_answer` for a file, which is `look` and then the rule of O10 (R6); and for an error the question of O7, `std::fs::metadata` for `Follow` and `std::fs::symlink_metadata` for `Refuse`, whose answer goes to `failed_answer` (R6). (Text of 035: `opened_answer` and `failed_answer`.)
- R5. The question of O7 is the only place of the file that asks about a path.
- R6. Three private functions and one constant hold O10. `asks_for_a_folder(path: &Path) -> bool` reads the bytes of the path and asks the system nothing. `opened_answer(file: std::fs::File, path: &Path) -> Result<OpenedFile, OpenError>` calls `look(file, path)` once and asks the system nothing else; for a path that asks for a folder it turns an `Ok`, and a `NotRegular` with a kind other than `Folder`, into the `Io` of O10; it is the only caller of `look` outside the tests. `failed_answer(path: &Path, named: Option<EntryKind>, source: std::io::Error) -> OpenError` is given the kind that the question of O7 named, `None` when the question failed or named a regular file, and the error of the open; it asks the system nothing. `NOT_A_FOLDER` is the text of O10. (Text of 035: the point.) From 037 on `asks_for_a_folder` and `NOT_A_FOLDER` are `pub(crate)`: `set_socket_mode` (018, L5) and `write_atomic` (014, AW6) use them, and their text, their signature and what they answer are unchanged. (Text of 037: the last sentence.)

## 9. Dependencies, `unsafe` and cost

- No new dependency. `libc` is a dependency of `pero-platform` since 014, and the frozen case 76 of 014 fixes the manifest of the crate; it stays as it is.
- `unsafe`: none. What is used: `std::fs::OpenOptions`, `std::os::unix::fs::OpenOptionsExt::custom_flags`, `File::metadata`, `Metadata::len`, `std::os::unix::fs::MetadataExt` (`mode`, `uid`), `std::os::unix::fs::FileTypeExt` (`is_fifo`, `is_socket`, `is_char_device`, `is_block_device`), and three constants of `libc`.
- Cost of one call that succeeds: one open and one question to the handle, where the callers today ask one question about the path and open once. Measured on macOS by the prototype, for a read of a file of 100 bytes: 14.9 µs the new way and 15.7 µs the old way. A call whose open fails asks one question more (O7). No memory is kept between calls.

## 10. The callers: task 136-config-open

This task builds the function and no caller. The two callers, the secrets read of 132 and `WorkflowFile::read` of 134, are the task `136-config-open` in `pero-config`, with a design and a design review of its own. Its first draft is `draft-136.md` in this folder; it is no specification (section 2).

What this task promises a caller is sections 4 to 6, and nothing else. Three things were looked at so that 136 needs no change of this interface, whatever its design and the person decide:

- **Every frozen answer of 132 and 134 that depends on what the open does has a row in K1 and a case here.** A socket (132, case 23 (b); here case 14), a named pipe without a writer (132, case 24, and 134, case 42; here case 10), a link to `/dev/null` (132, case 23 (a); case 16), a folder (case 12), a path through a file (case 21), a link that leads nowhere (case 17), a file that its owner may not read (132, case 29, and 134, case 28; case 22), and the values of what a link leads to (132, case 25; case 15). Design review 1, point 6, walked the same list.
- **A look at the path in front of the call, or none.** This is the question for the person behind A1. With the look, a caller asks the path first and calls `open_regular` only for what looked like a regular file; without it, the caller calls at once. `open_regular` is the same function for both, and for both its answer is the one that decides: a look in front can only refuse earlier. Design review 1 leans to the look and places it in the callers.
- **An owner check, or none.** This is the question for the person behind the assumption A8 of the draft. With the check, a caller compares `owner()` with `pero_platform::current_uid()`; both exist, and both are `u32`. Without it `owner()` stays: it is one stored number of an answer that is fetched anyway, case 6 holds it, and H5 says why a caller that trusts `mode()` needs it. Design review 1 says: keep the check.

## 11. Notes for other tasks

- **136-config-open.** Section 10, and `draft-136.md` for its designer. K5 names two things for a path with a symbolic link that is replaced while the daemon reads, on Linux, and 136 takes in both. Seen: when the secrets file or the workflow file is itself the link, a read with `Follow` can be answered `NotRegular` with `Folder`; nothing is handed out, and a caller reports the refusal and keeps nothing of it. Read from the sources of Linux, and seen since in the probe of the design of 136 (its section 2): when the link stands for a folder above the file, as the `current` link of a deploy does, one read can be `Io` with `NotFound`, another refusal, or an `Ok` of the file of the same name under the folder that holds the link or under `/`; `open_regular` cannot tell, and the checks of the owner and of the mode hold for the file that was opened, whichever it is. What a caller does about it was decided by 136, after the person had decided on 2026-12-30 that such a path may lead through a link that is replaced while the daemon runs: the two reads of `pero-config` read every symbolic link of the path themselves and call `open_regular` with a path that holds none and with `Refuse`. So the system follows no link for them, and a read gives the file of the old target or of the new one (136, D1 and G1 to G6). The condition on the operator that stood here is withdrawn for these two reads; for a caller that gives the function a path with a link it stands (section 12). The draft cases 105 to 107, and the sentence of CS2 of the draft that the file is “the one before or the one after”, are replaced by the swap cases of 136 and by its G3. (Text of 026: everything after the first sentence, up to “whichever it is.” Text of 136: in that part the words “and seen since in the probe of the design of 136 (its section 2)”, where the note said “Not seen”; and the sentences after it, which stand in the place of three: one that left the decision to 136 and gave the condition “that no symbolic link on such a path is replaced or removed while the daemon runs”, one on the draft cases 105 to 107, and one on CS2 of the draft.)
- **018-platform-mode-nofollow.** It shares no code with this task. It changes the mode of the socket file without following a link and opens nothing; a socket cannot be opened by its path (D6), so it can use neither `open_regular` nor `OpenedFile`. What it may reuse is `EntryKind`, to say what it found in the place of a socket, and the form of the error: the path as a `PathBuf` and the error of the system as the source. It needs a foreign call, so unlike this task it adds an `unsafe` block.
- **A later “open beneath”** (from the design of 113; not built, and only if the person asks). It would return a handle of a folder, which `OpenedFile` is not: `OpenedFile` promises a regular file that is open for reading. It also needs calls that `std` does not have, so its code is in `src/sys/` with `unsafe`. It still belongs to this family and not to a second one: it lives in `src/open.rs`, takes `LastLink` and answers with `EntryKind`; and its second half, the open of a file beneath such a folder, ends in the private `look` of R3 and returns the `OpenedFile` of this task. `look` takes an opened file, and a path only for its error, for exactly that reason.
- **115-state-log-open** (waiting, a task of the state store). `open_regular(path, LastLink::Refuse)` is the open that 112, section 12, asks for: it never waits, it follows no link at the last component, and it gives the kind and the size from the handle. Links in the folders above are followed (L3). Two things are different from the read of 112 as it is, and its designer needs both:
  - An entry that is not a regular file is opened for a moment (section 12). A folder or a named pipe at the place of a log is opened without waiting and closed, where 112 D12 and FI1 say “is never opened”. So these two statements change their words, as F2 of 132 does for the secrets file, and the frozen test name `case_26_d_a_named_pipe_at_the_place_of_the_log_is_refused_without_being_opened` of the target `state_logs` meets the question that the draft for 136 has for two names of `pero-config`. With a look in front of the call (section 10) the words stay true for a path that nobody changes.
  - A link at the place of a log is not always `NotRegular` with `Link`. When the path is given to another entry during the call, a link can be `Io` with the error of the system for a link that may not be followed (K5, case 43). So 115 takes only an `Io` of the kind `NotFound` as “the log is missing”, and every other `Io` as an error. The second instance of K5, a folder for a link that is replaced, cannot come from the place of the log itself, because `Refuse` never follows a link there. Links in the folders above are followed (L3), and for those the third instance of K5 holds: one read can then take a log that is there as missing, or meet another file. 115 rests on a condition that the function cannot check: no symbolic link on the path of the data root is replaced or removed while the daemon runs (section 12). The decision of the person of 2026-12-30 names a secrets file and a source and not the data root, so the condition stands for it; a read that must hold without the condition reads the links itself, as the reads of `pero-config` do from 136 on (136, section 5). (Text of 026: the three sentences before this one. Text of 136: this sentence.)
- **232, 302.** `open_regular` looks at no folder (D11), and no check of a caller replaces that. Every folder on the path of a secrets file, and for a link every folder on the path of what it leads to, must be writable only by the user of the daemon or an administrator. The note of 132 for these two tasks stays; its final words, with what holds for a symbolic link that is replaced while the daemon runs, are in 136, section 13. (Text of 136: this sentence, which stands in the place of “The note of 132 for these two tasks stays; 136 gives it its final words.”)
- **300.** After 136, a named pipe at the path of a secrets file or of a workflow file no longer holds the daemon. A read can still take the time of a volume (N3), so the advice of 134 to run a reload on a blocking thread stays.
- **Backlog, `pero-config`.** The read of the main file and of the space files (`src/file.rs`, 130 P6 and P7) looks at the path and then opens it. A named pipe put there between the two holds the start of the daemon. Only who may write the folder of the main file can do it.

## 12. Known limits

- **An entry that is not a regular file is opened for a moment.** The call opens what the path names before it knows what it is, for reading and without waiting, and closes it at once (O6). `O_NONBLOCK` and `O_NOCTTY` take away two effects of such an open, the wait and the controlling terminal. What the entry itself does at an open and at the last close stays:
  - A named pipe: a writer that was waiting in its own open goes on, and its write finds no reader. Measured by design review 1 on macOS: the write failed with `BrokenPipe`. A program that does not ignore the signal of a broken pipe is ended by it.
  - A device does what its driver does at an open and at a close. From the documentation of the systems, and not run, because no test and no probe of this task opens a device other than `/dev/null`: a serial line raises its modem lines at the open and drops them at the close; a tape device of the rewinding kind rewinds at the close; and for a daemon that runs as the user 0 on Linux, the watchdog device starts its timer at the open and, closed without its stop byte, restarts the machine when the time is up.

  None of this is a new right. Today such an entry is not opened unless it is put there between the look and the open, which a user who can write the folder achieves within some thousand reads (132, code review 1); and who can write a workflow file can run any command as the user of the daemon. What is new is that a mistake does it too: a space file that names such an entry by error. A look at the path in front of the call takes that case away and changes no result; it does nothing against a user who can write the folder. It belongs to the callers, so to 136, and it is a question for the person (section 10; `docs/open-questions.md`).
- **A failed open of an entry that is not a regular file is reported as its kind.** When the open fails for a reason that has nothing to do with the kind, such as no free descriptor, and the path names a folder, a named pipe, a device or a socket, the call is `NotRegular` (O7) and the cause is not reported. For a regular file it is `Io` with that cause.
- **A volume that hangs holds the call** (N3). `O_NONBLOCK` does nothing for a regular file on a mount that does not answer (134, design review 1, finding 8).
- **A lease on Linux.** The open of a file on which another process holds a lease fails with `WouldBlock` instead of waiting; it is an `Io`. Not tested: taking a lease needs a foreign call, which the test crates do not make.
- **The kind in an error can be that of another entry** when the path changes during the call, and with `Refuse` a link can then be `Io` and not `NotRegular` (K5; case 43). An `Ok` is always the file that the system opened, with the values and the bytes of that one file (V4). For a symbolic link on the path that is replaced during the call, the next point applies on Linux, to the error and to the file that is opened, and the point after it on macOS, to the error. (Text of 034: the words on macOS.) (Text of 026: the last two sentences, which stand in the place of “No `Ok` is affected.”)
- **On Linux a symbolic link that is replaced during the call can lead the system astray for that call.** Two things, and both were seen: the first in a run of the pull request check, the second in the probe of the design of 136 (136, section 2). Seen (K5; the cases 24 and 25): when the last part of the path is a link that is followed and is replaced by another, the call can be `NotRegular` with `Folder` although the path names no folder before or after. It came twice in one run of the pull request check, in about 28 000 calls, and never on macOS. It is a refusal: nothing is handed out. Read from the sources of Linux (026, section 3.4) and then seen, on ext4 and not on tmpfs or overlayfs (136, section 2, M5 to M8): the system reads the text of a link while the link is given up, as a link that is removed is too; when the link stands for a folder above the last part of the path, the rest of the path is then looked up from the folder that holds the link, or from `/`, and the call is `Io` with `NotFound`, another refusal, or an `Ok` of the file that has that name there. The function cannot tell and cannot guard: C1 is about the file that the system opened, and only an open that follows no link at all would exclude it. Who replaces the file itself by a rename, and replaces or removes no link on its path, meets none of this (case 44). So a caller that must not misread such a path gives the function no link to follow: it reads every link itself and calls with a path that holds none, as the two reads of `pero-config` do from 136 on (136, section 5). For a caller that does not, the condition is one on the operator: no symbolic link on the path is replaced or removed while the daemon runs. (Text of 026: the point. Text of 136: “and both were seen”, “and then seen” with the place of the numbers, and the last two sentences, which stand in the place of “So the condition for a path that must not be misread is one on the operator: no symbolic link on it is replaced or removed while the daemon runs.”)
- **On macOS a symbolic link that is replaced during the call can make the system refuse that call.** Seen (K5; the cases 24 and 25), in run 52986044610 of the workflow `check-macos`, on a runner with macOS 26 and never on macOS 27: when the last part of the path is a link that is followed and is replaced by another, the call can be `Io` whose source is an error of the system of the kind `InvalidInput`. It came at the 11th call of case 24 and at the 868th of case 25. It is a refusal: nothing is handed out. In the same run it did not come in the 182 540 calls of case 43, which calls with `Refuse`, nor in the 40 000 of case 44, where the name is the file itself. Read from the sources of that system and not staged by a case of this function: the system reads the text of every link that it follows in the same way, so a replaced link that stands for a folder above the last part can do the same, with either `LastLink` (034, section 3). The function opens once (O8) and does not open again, and it cannot tell this error from another of that kind. A caller that gives the function no link to follow, as the two reads of `pero-config` do, can meet it only where the system still follows a link for it; a caller that reads through such a link may call again. (Text of 034: the point.)
- **On macOS a path that ends in `/` can be resolved through a symbolic link as if it did not end so.** Seen (case 15), in run 53032967790 of the workflow `check-macos`, on a runner with macOS 26: for the path of a link to a regular file followed by `/`, opened with `Refuse`, the system opened that file, where it has to refuse the path because the file is not a folder. No name was replaced. It came once, at the first such call of the run; the same case passed in two other runs on that system, and it was never seen on macOS 27 or on Linux. Until 035 the function handed that file out. From 035 on it judges a path that asks for a folder by its text (O10) and hands the file out on no system. Read from the sources of that system and not seen: every call that takes a path can be answered so, the question of O7 among them, which O10 covers; and a link whose own text ends in `/` and leads on through another link can be resolved in the same way. The function reads no text of a link, so with `Follow` such a link at the last part of a path can still give the file behind it. With `Refuse` the system follows no link at the last part of a path that does not ask for a folder. A caller that must not misread such a link gives the function no link to follow, as the point on Linux says. (Text of 035: the point.)
- **`Other`** cannot be made on either system by a test; only the reviewer holds its mapping.
- **Messages hold the path as `Path::display` writes it**, as those of `write_atomic` do: a control character in a path is not replaced. The callers in `pero-config` build their own messages.

## 13. Assumptions

Each is also in `docs/open-questions.md`, under `## 135-config-secrets-open`. The numbers are those of iteration 1. A7 to A12 were about the callers; they are in `draft-136.md` and are no assumptions of this task.

- A1. The open comes first; the function asks nothing about the path before it (D2).
- A2. `LastLink::Refuse` is built now, for 115 (D8).
- A3. After a failed open one question about the path chooses the error (D6).
- A4. The handle stays without waiting (D4).
- A5. The values are the mode, the owner and the size, and no other (D7).
- A6. The platform refuses nothing for a mode or an owner (D11).
- A13. A swap is tested by number, not at a chosen moment (D15).

## 14. Unverified

Nothing of this design ran on Linux, and nothing ran as the user id 0 on either system. The prototype of iteration 1 and the probes of design review 1 and of iteration 2 ran on macOS (Darwin 27.3, arm64) as an ordinary user; the function was compiled, not run, for `x86_64-unknown-linux-gnu`. The first run on Linux is the check of the pull request (case 42), after code review and integration. A wrong expectation in a frozen test is then a change through specification review.

| What the specification expects of Linux | From | The case that runs it first |
| --- | --- | --- |
| The open of a named pipe without a writer, for reading with `O_NONBLOCK`, returns at once | `fifo(7)` | 10; then 11, 16 and 25 |
| The open of a socket by its path fails (`ENXIO`); the question of O7 names the socket | `open(2)` | 14 |
| A folder can be opened for reading with these flags | `open(2)` | 12 |
| `O_NOFOLLOW` fails on a link at the last component (`ELOOP`), also on one that leads nowhere or in a circle | `open(2)` | 15 to 18 |
| A link in a circle gives the open and `std::fs::metadata` the same number | `open(2)`, `stat(2)`: `ELOOP` for both | 18 |
| An open with `O_NOFOLLOW` that meets a link fails with that same number, so the third answer of case 43 is known by it | `open(2)`: `ELOOP` | 43 |
| A path that ends in `/` is resolved through a link in spite of `O_NOFOLLOW`: a folder behind the link is opened, and a regular file behind it is `NotADirectory`. (Text of 035: run 53032967790 of the workflow `check-macos` showed the last part wrong on macOS 26, where the system opened the regular file. The function no longer rests on it: O10.) | `path_resolution(7)` | 15, 16 |
| A path through a regular file, also one that only ends in `/`, gives the kind `NotADirectory` | `std`; `open(2)`: `ENOTDIR` | 21 |
| The owner of a file may set its set-user-id bit, and the bit is kept | `chmod(2)` | 4 |
| `/bin/sh` leads to a regular file of the user 0 | The usual layout; on the runner of the pull request check it is a link to `dash` | 6 |
| A symbolic link, and a hard link, can be renamed over another entry in one step, and a lookup of the name never fails meanwhile. (Text of 026: run 52703623407 showed this wrong for a symbolic link that is followed while it is replaced: the call was answered as a folder in the cases 24 and 25. The row stands for a link that is not followed and for a hard link. Text of 034: run 52986044610 of the workflow `check-macos` showed it wrong on macOS 26 as well, in the same two cases, where the call was refused with an error of the kind `InvalidInput`.) | `rename(2)` | 24, 25, 43; for hard links alone, 44 |
| The three constants exist in `libc` for the target | `cargo check` for x86-64, by the prototype and by design review 1; `aarch64-unknown-linux-gnu` is not installed here and was not checked | 38, and 29 on the runner |

What no run has shown on either system, and what no case of this loop can show:

| What | Why no run shows it | What holds it |
| --- | --- | --- |
| The rows of the user id 0: K4, and what the cases 6, 11, 12 (b), 22 and 23 expect of that user | No session of this loop runs as the user 0, locally or in the pull request check | The documentation of the systems, and nothing else. A run as that user says on standard error what it did not check (T5) |
| N1 beyond the named pipe: a device that would wait, a lease | No test opens a device other than `/dev/null`, and taking a lease needs a foreign call | That the flag is asked for: the cases 29 and 31. What a driver does with it is not promised (N1) |
| H5: a mode that is changed between the open and the question | It needs a second user, or a moment that no test can choose | The order of the two system calls, by reading (case 30) |
| `Other` | No test can make such an entry | Reading (case 33) |

## 15. Files and size

`src/open.rs` about 110 lines of code and documentation and 60 of unit tests; `src/sys/mod.rs` about 20 lines; `src/lib.rs` 3 lines; the acceptance target about 800 lines. The size of 136 is for its own design to say.
