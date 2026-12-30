# 136-config-open: specification

Design iteration 1. Board line: “Split from 135 by its design 1: the secrets read of 132 and `WorkflowFile::read` of 134 use `pero_platform::open_regular`”, with an owner check of the secrets file and a new acceptance target `config_open`. Part: Config and spaces, crate `pero-config`. Depends on 135 and 026, both merged.

This task builds on 130 to 135 and on 026. A statement of another task is cited with the number of the task in front, as “132 F2” or “135 K5”; a statement without such a number is one of this file. The draft that the design of 135 left for this task, `tasks/135-config-secrets-open/draft-136.md`, is replaced by this file and by `test-cases.md`; where they differ from the draft, they are right.

**A decision of the person, taken on 2026-12-30, binds this design:** a secrets file or a workflow source may sit behind a symbolic link that is replaced while the daemon runs, such as the `current` link of a deploy. The condition that the merged texts of 135 and 026 put on the operator instead (“no symbolic link on the path is replaced or removed while the daemon runs”) is withdrawn for these two. Section 8 lists the texts that stated it.

## 1. Scope

In scope, all in the crate `pero-config`:

- The private read of a secrets file (`src/secrets.rs`, 132 F2) and `WorkflowFile::read` (`src/sources.rs`, 134 B2) open their file with `pero_platform::open_regular`, so that a file is no longer looked at by its path and then opened by its path a second time. The kind, the owner, the mode, the size and the bytes come from one opened file.
- Both reads resolve the symbolic links of the path themselves, one after the other, and never ask the system to follow one (section 5, “The walk”). This is what makes them right when a link is replaced during the read (the decision of the person), and it needs no change of `pero-platform`.
- One second attempt inside a read, in the two cases in which the first one met a path that had just changed (X8).
- The owner check of a secrets file: one new variant, `SecretsError::ForeignOwner`.
- A new acceptance target, `tests/acceptance/tests/config_open/`.
- The changed statements of 132, 133 and 134 (section 7) and the changed texts of 135 and 026 (section 8), in their task folders.

Out of scope:

- The scan of a space folder and the lookup of a working directory (134, `scan_space` and `resolve_workdir`). They ask the system by `std::fs::metadata` and `std::fs::read_dir`, with links followed, and section 2 shows that both go astray on Linux as an open does. They are a task of their own (section 12, `137-config-scan-links`); until it is merged, section 13 says what a caller of the scan does.
- The read of the main file and of the space files (`src/file.rs`, 130 P6 and P7). It keeps its look and its open (D14).
- `pero-platform`. `open_regular`, its types and its tests are not changed. One comment there is out of date after this design; it is a task of that crate (section 12).
- The data root. The decision of the person names a secrets file and a source; the condition of 026 stands for the data root (section 13, 115).
- What the daemon does with a refusal of a read: the reload gate (222), the engine (200) and the assembly (300) decide it, and section 13 says what they can rely on.
- No public signature changes. No frozen test of another task changes (section 9).

## 2. What was measured

All of it in this design, with one probe (`notes.md`, “Design 1”, has the program, the commands and the files). “Calls” are calls of the reader while a second thread replaces a symbolic link by a rename, again and again.

**Linux**: Docker Desktop on arm64, kernel 7.0.12-linuxkit, 12 processors, image `ubuntu:26.04`, rustc 1.101.0, as an ordinary user (id 1001). Three file systems: ext4 (a volume, `/dev/vda1`, `rw,relatime,discard`), tmpfs, and the overlayfs of the container. **macOS**: Darwin 27.3 on arm64, 12 processors, APFS, as an ordinary user.

| # | What | Layout | File system | Calls | Result |
| --- | --- | --- | --- | --- | --- |
| M1 | `open_regular` with `Follow`, as merged | The last part of the path is the link, between two files | ext4 | 4 000 000 | 185 times `NotRegular` with `Folder`; nothing else beside the two files |
| M2 | the same | the same | tmpfs; overlayfs | 4 000 000 each | Only the two files |
| M3 | `std::fs::File::open` and a look at the handle | the same | ext4 | 4 000 000 | A folder handle 119 times: 100 times the folder that holds the link, 19 times `/` |
| M4 | `open_regular` with `Follow` | the same, with a link text of 91 bytes | ext4 | 4 000 000 | 5 times `NotRegular` with `Folder`, in 32 725 moves. 026 predicted that texts of 60 bytes and more never give it |
| M5 | `open_regular` with `Follow` | The link stands for a folder above the file (`cur/f`), text `r1` or `r2` | ext4 | 8 000 000 | 75 times `Io` with `NotFound`, for a file that was there all the time |
| M6 | the same | the same, and a file `f` of a third content in the folder that holds the link (“the decoy”) | ext4 | 8 000 000 | 61 times an `Ok` of the decoy: a third file |
| M7 | the same | the same with absolute link texts of 23 bytes | ext4 | 8 000 000 | 97 times the decoy, 7 times `NotFound` |
| M8 | the same as M6 and M7 | | tmpfs; overlayfs | 4 000 000 each, four runs | Only the two files |
| M9 | `std::fs::metadata` | as M6 | ext4 | 8 000 000 | 20 times the decoy |
| M10 | `std::fs::read_dir` of `cur` | as M6 | ext4 | 4 000 000 | 37 times the listing of the folder that holds the link |
| M11 | `std::fs::read_link` of the link | M1 and M5 | ext4 | 12 000 000 | Always one of the two texts, whole |
| M12 | **The remedy of this design** (X1 to X8) | M5, M6, M7, M1, M4, M26 | ext4 | 116 000 000 in eleven runs | Only the two files. No `NotFound`, no decoy, no folder, no mix of the values of two files |
| M13 | the remedy | M6, M1 and M26 | tmpfs; overlayfs | 12 000 000; 8 000 000 | Only the two files |
| M14 | Open with `Follow`, then ask the path again and take the file only when both name one file; up to 64 times | M6 | ext4; tmpfs | 8 000 000; 4 000 000 | ext4: 1 432 891 attempts thrown away, and still the decoy once. tmpfs: 50 calls gave up after 64 attempts |
| M15 | The remedy without its second attempt | The link is moved to another folder and the folder that it left is moved away at once (“gone”); the next move starts only after the reader has returned twice more | ext4; tmpfs; overlayfs | 2 000 000 each | `NotFound` 561, 588 and 293 times |
| M16 | The remedy | the same | ext4; tmpfs; overlayfs | 2 000 000 each | No `NotFound`; the second attempt was made 708, 746 and 275 times |
| M17 | The remedy | “gone” without the pause between two moves | ext4; tmpfs | 2 000 000 each | `NotFound` 2 and 438 times: two moves within one read |
| M18 | `open_regular` with `Follow` | “gone”, with the pause | ext4; overlayfs | 2 000 000 each | `NotFound` 3 and 6 times: the system has this window too, on every file system |
| M19 | A look by `std::fs::metadata` with links followed, in front of the remedy, that only refuses earlier | M5, without a decoy | ext4 | 8 000 000 | `NotFound` 70 times. With the decoy of M6: never, the look meets a regular file |
| M20 | The remedy with the values of its look in the place of those of the handle | The name is the file itself, given to two files in turn by hard links | ext4; tmpfs; macOS | 2 000 000; 2 000 000; 200 000 | Answers with the mode and the size of one file and the bytes of the other: 186 370, 352 821 and 580 |
| M21 | The remedy | the same; and a file and a named pipe in turn | ext4; tmpfs; overlayfs; macOS | 4 000 000; 4 000 000; 2 000 000; 200 000, for each of the two | Only the two files. With the pipe: the file, or a refusal, and no call waited; the refusal came from the look, or from the open when the pipe came under the name between the two (2 380, 440 617, 128 841 and 89 times) |
| M22 | A thread waits in the open of a named pipe for writing; the reader is called 20 000 times on the pipe | | ext4, tmpfs, overlayfs and macOS: three runs each, for each reader | | A read without the look let the writer through at its call 1 to 6: 18 of 18 runs on Linux, 6 of 6 on macOS. The remedy never did, in 9 of 9 and 3 of 3 runs, and neither did 20 000 calls that ask nothing. On macOS only while no container had the folder mounted: see T5 |
| M23 | 62 paths in fixed layouts, the answer of `open_regular` with `Follow` against that of the remedy | Links with relative and absolute texts, chains, `..` and `/` in a path and in a link text, a path through a file, a folder that may not be searched, a named pipe, `/dev/null`, a name of 300 bytes | ext4, tmpfs, overlayfs; macOS | | The same answer for 60 paths on all four. The two others are a link in a circle: the system refuses it, the remedy refuses it with its own error (X9) |
| M24 | A chain of links | 32, 33, 36, 40 and 41 links | ext4; macOS | | Linux follows 40 and refuses 41. macOS follows 32 and refuses 33. The remedy follows 40 and refuses 41 on both |
| M25 | The cost of one read, nothing moved | `cur/f`, a path of six parts on Linux and of fourteen on macOS | ext4; tmpfs; overlayfs; macOS | 2 000 000; 200 000 on macOS | `open_regular` alone: 1.3, 1.3, 2.0 and 16.2 µs. The remedy: 3.9, 3.8, 4.5 and 26.5 µs. Without the look: 3.5, 3.5, 4.1 and 25.2 µs |
| M26 | `open_regular` with `Follow`; and the look of M19 in front of the remedy | M5, with a folder named `f` in the folder that holds the link: a decoy that is a folder | ext4; tmpfs and overlayfs for the first | 8 000 000 each, four runs of each; 4 000 000 each | `open_regular`: a refusal for a folder 43, 39, 34 and 50 times, and `NotFound` 12 times in the run with absolute link texts. The look: a refusal for a folder 60, 66, 53 and 49 times, and `NotFound` 6 times. tmpfs and overlayfs: only the two files |

On macOS the layouts M1, M5 and M6 gave only the two files, for `open_regular` and for the remedy, in 200 000 calls each; the fault is one of Linux.

What follows:

1. **The answer of 026 is real, and it is an answer of ext4.** M1 to M4: a folder for a followed link that is replaced came on ext4 only, never on tmpfs or overlayfs. The folder that the system opens is the one that holds the link, or `/`, as 026 read it from the sources (its 3.4). Its prediction for long link texts did not hold (M4).
2. **The third instance of 135 K5 is real.** M5 to M7: an open that follows a replaced link above the file misses the file, or opens another file of the same name. The second is the worst outcome there is: no error, and a file that the path never named.
3. **Every call that lets the system follow a link is exposed, not only an open.** M9, M10: `metadata` and `read_dir` go astray too. So a look in front that follows links is exposed (M19, M26), and so are the scan and the lookup of 134 (section 12).
4. **`read_link` is not exposed.** M11: the text of a link comes whole, the old one or the new one. The system holds the link while it copies the text; what goes astray is the lockless walk through a link, which a path without a link never enters.
5. **Asking twice and comparing does not help** (M14): both questions can go astray to the same file.
6. **An old target that is removed at once gives `NotFound` on every system and to every reader** (M15, M18). One more attempt, made at once, finds the new target (M16), unless a second move falls into the same read (M17).

## 3. Decisions

- **D1. The two reads resolve symbolic links themselves and never ask the system to follow one.** Every part of the path is asked with `std::fs::read_link`; the text of a link is put in the place of the part, and at the end the path holds no link (X1 to X5). The file is then opened with `open_regular(…, LastLink::Refuse)`, so the system follows no link at the last part either. Reason: the decision of the person, and M12 against M1 to M10: the only question that was never wrong is `read_link`. What it gives: when a link on the path is replaced by a rename, a read gives the file of the old target or of the new one, whole (G3). Rejected:
  - *Keep `open_regular(path, Follow)` and the condition on the operator.* Withdrawn by the person.
  - *Repeat a call that was refused.* It makes a refusal rarer and does nothing for the `Ok` of a third file (M6), which no caller can tell from a right answer.
  - *Open, ask the path again, compare the two files, repeat until they agree.* M14: it still took the third file once in 8 million calls, it throws away one attempt in six under a fast swap, and it has no bound.
  - *`openat2` with its resolve flags.* Linux only, so macOS would need a second design; it needs a foreign call, so `pero-platform` and `unsafe`; and the flag that would help, `RESOLVE_NO_SYMLINKS`, refuses every link, after which the links must be read by the caller anyway, which is this design.
  - *A walk by folder handles (`openat` with `O_NOFOLLOW` for every part).* It gives a little more (the first limit of section 14), at the price of a foreign call and one descriptor for every part of a path, in `pero-platform`, and 136 would wait for that task. Kept as a note for the backlog (section 12).
  - *Change `open_regular` so that `Follow` resolves the links.* It would change O1, O3, O8 and K5 of 135 and the frozen target `platform_open`, for a function whose other caller (115) follows no link at the last part; and what a read does after a refusal is a decision of a caller, not of the open (026 D2).
- **D2. The walk is private code of `pero-config`, with `std` alone; `pero-platform` does not change, and this task waits for nothing.** `std::fs::read_link` and `std::fs::symlink_metadata` are the same on both systems; the walk asks nowhere which system it runs on (`CLAUDE.md`, “Platform module”). If a second crate ever needs the walk, moving it into `pero-platform` is a task of that crate (section 12).
- **D3. A look in front of the open, in the callers.** After the walk the path is asked once what it names, without following a link (`std::fs::symlink_metadata`), and only a regular file is opened; anything else is refused without being opened (X6). This answers A1 of 135 for the callers, as design review 1 of 135 asked: a mistake in a space file no longer makes the daemon open a named pipe, a device or a folder; 132 F2 (“It is not opened”), 134 B2 and eight lines of frozen tests stay true as they are (section 9); and the price is one question, 0.35 µs on Linux and 1.3 µs on macOS (M25). Only the kind of the look is used, and only to refuse earlier: the kind that decides, the owner, the mode and the size are those of the opened file. Against a user who swaps the entry between the look and the open the look does nothing; the open that does not wait does (X7, G5). Assumption A1.
- **D4. The open is `open_regular(walked, LastLink::Refuse)`.** The walked path names no link, so a link at its last part can only be one that came after the walk asked. `Refuse` reports it instead of following it, and the read then walks again (D5). With `Follow` the system would follow such a link, which is what D1 excludes.
- **D5. One second attempt, in two cases, and no more.** (a) The first attempt met a symbolic link where the walk had found none: the walk is out of date. (b) The first attempt ended in an error of the kind `NotFound` after it had read at least one link: the target of a link may have been removed after the link was moved, which is how a deploy cleans up, and the link now names another target. In both cases the path is walked a second time, at once, and the result of that attempt is the result of the read. Reason: M15 and M16; the task (“a secrets file that seems to vanish must not fail a step that started in that moment without a second look”). Not a loop: a path that changes again within the same read is not what a deploy does (M17), and a bound of 2 keeps the read bounded. No second attempt for a `NotFound` without a link: an entry that is removed and made again is gone in between, a repeat that follows at once mostly falls into the same gap, and the answer `NotFound` is then true.
- **D6. The walk has its own bound, 40 links, on both systems, and its own error for more.** 40 is the bound of Linux; macOS stops at 32 (M24). One number keeps the two systems alike, and it gives the tests a fixed case in which a read that lets the system follow a link fails on macOS (T6). The error is built by the crate, `std::io::Error::other("more than 40 symbolic links on the path")`: the kind that the system uses for it cannot be named in stable Rust (`std::io::ErrorKind::FilesystemLoop`), and its number differs between the systems. No frozen test compares the kind of that error (132 has no such case; 134 says “never compared”). Assumption A2.
- **D7. `pero-config` depends on `pero-platform`.** `pero-platform = { workspace = true }` in its manifest. This replaces 132 D23 and W3, 133 W3 and 134 D4 and W3 as far as they exclude `pero-platform` and, through it, `libc` and Tokio from the dependency tree. The crate still uses no runtime, no clock and no log, and still names no system. Reason: the board line. Assumption A3.
- **D8. The owner of a secrets file must be the user the daemon runs as.** The concept, “Secrets”: “an env file per space, separate from workflows, readable only by the daemon’s user”. Two reasons. A file of another owner can be read by that owner at any time, whatever its mode, and it can reach the daemon in spite of its mode: when the daemon runs as the user 0, and through an access list on macOS (132, code review 1). And without the check the mode from the handle proves little against a user who may write the folder: that user can put a file of their own at the path, open to all while the daemon opens it and `0600` when the handle is asked (135 H5; 135, design review 1, finding 6). The owner comes with the handle at no cost. Assumption A4, and a point for the person (it is A8 of 135).
- **D9. The order of the refusals is kind, owner, mode, content.** The kind first, as before (frozen case 30 of 132). The owner before the mode, so that a test can show it without the user 0: `/bin/sh` belongs to the user 0 and others may read it.
- **D10. `WorkflowFile::read` checks no owner and no mode.** A workflow file lies in a clone of a user (134 A5).
- **D11. A secrets file that its owner may not read is `Read` with `PermissionDenied`, whatever its other bits are.** No handle can be had for it, so no mode can be taken from a handle, and the mode of the look is not used (D3). Until now a mode such as `0o044` was `OpenToOthers`. Both are refusals. For a daemon that runs as the user 0 nothing changes. No frozen case and no unit test of the crate has such a mode (every mode of case 28 of 132 lets the owner read; a search of `src/secrets.rs`). Assumption A5.
- **D12. Nothing of the walk leaves the read.** An error names the path as it was given, and no value holds the path without links: 134 D10 (“paths are texts and are not resolved”) and 132 F3 (“`file` in an error is the path as the space file has it”) hold as written.
- **D13. No frozen test changes; the new cases get a target of their own; the manifest is held by a command.** With D3 every frozen line of `config_secrets` and `config_sources` stays true (section 9), so the rewording that the board line and the draft expected is not needed. The dependency list of the crate is a case of kind C, as 132, 133 and 134 held it, and not a frozen test as the draft had it (its case 108): a later dependency of the crate should not need a change of a frozen file. Assumption A6.
- **D14. The reads of the main file and of the space files are not changed.** They have the pattern of a look and an open (130 P6). They read the folder of the main file, which an administrator writes, the board line names two reads, and the decision of the person names a secrets file and a source. A note for the backlog (section 13). Assumption A7.
- **D15. The scan and the lookup are a task of their own.** They are exposed (M9, M10), but they are other functions with frozen statements of their own (134 C4, case 68), the board line names two reads, and one pull request should stay readable in one session. Section 12.
- **D16. The swap cases of this task are strict on both systems.** A read of this design never gives the system a link to follow, so the answer that 026 allows on Linux cannot come from it. Every swap case names two answers, and both may come on both systems (T4).
- **D17. The holes in the frozen lists of 132 and the minor findings of 133 and 134 stay in the backlog,** as the draft had it (its 10.7): none of them is about the open. Assumption A8.

## 4. Interface

No public signature changes: `SecretProvider`, `EnvFileSecrets`, `WorkflowFile::read(&self, max_bytes: usize) -> Result<Vec<u8>, WorkflowFileError>` and every other item of the crate keep their form. `WorkflowFileError` keeps its three variants.

One variant is added to `pero_config::SecretsError`, after `NotAFile` and in front of `OpenToOthers`:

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

It has no source. It is an error of reading a file, like `OpenToOthers`: wherever 132 says what a call does with a failure of F2 (P3, P4, the calls about a child), that holds for it. It holds no value of a file. `one_line` is the private helper of `src/error.rs` that the other variants use. Its fields are smaller than those of the largest variant, so the type keeps its size (132 measured 88 bytes) and stays below the bound of the lint `result_large_err`.

Two errors are built by the crate and reach a caller as the `source` of `SecretsError::Read` and of `WorkflowFileError::Read`; both have the kind `std::io::ErrorKind::Other` and exactly these texts:

| When | Text of the source |
| --- | --- |
| The walk read more than 40 links (X9) | `more than 40 symbolic links on the path` |
| Both attempts met a symbolic link where the walk had found none (X8) | `a symbolic link took the place of a part of the path while it was read` |

Private, and named here only so that the statements can speak of it. The developer may shape it otherwise, as long as section 5 holds and the unit tests of `test-cases.md` have what they call:

```rust
// crates/pero-config/src/links.rs, a private module

/// Why no file was opened.
pub(crate) enum Refused {
    /// A question or the open failed, or the walk gave up (X9, X8).
    Io(std::io::Error),
    /// The path names something that is not a regular file.
    NotAFile,
}

/// Opens the regular file that `path` names, for reading and without waiting. The symbolic
/// links of the path are read here and never followed by the system.
pub(crate) fn open_file(path: &str) -> Result<pero_platform::OpenedFile, Refused>;
```

Inside it, three steps that are functions of their own, so that each can be tested and read alone: the walk (X1 to X5), which returns the walked path and the number of links it read; the look (X6); and the open (X7). The walk and the look contain no open.

## 5. Behaviour

### The walk

A *text* below is the path that the read was given, or the text of a symbolic link. Both reads are given absolute paths only: a secrets path by 130 V2, the path of a workflow file by 134 C1 and C3.

- X1. *The parts of a text* are what stands between its `/` characters, without the empty parts and without the parts `.`. A text that ends with `/`, or whose last part is `.`, asks for a folder: it has one part `.` as its last part, *the folder mark*. So `/a//b/./c` has the parts `a`, `b`, `c`; `/a/b/` and `/a/b/.` have `a`, `b` and the folder mark; `/` has the folder mark alone. A text is taken as bytes, as the system takes it (`std::os::unix::ffi::OsStrExt`): the text of a link need not be UTF-8, and it is followed like any other.
- X2. The walk keeps a *walked path*, which starts as the root `/`, and the parts that are still to go, which start as the parts of the path. It takes the parts in their order, by X3 and X4, until none is left. It counts the links that it reads.
- X3. A part that is neither `..` nor the folder mark: the system is asked with `std::fs::read_link` for the walked path with this part added.
  - The answer is an error of the kind `InvalidInput`: the entry is there and is no symbolic link. The part is added to the walked path. `std` gives the same kind for a path with a NUL byte, without asking the system; such a path is walked to its end, and the look of X6 then fails with that kind, as the one question of 132 and 134 did.
  - The answer is a text: the entry is a symbolic link. The count goes up by 1, and X9 applies when it passes 40. An empty text ends the walk with an error of the kind `NotFound`. A text that starts with `/` sets the walked path back to the root; any other text leaves it as it was before this part. The parts of the text are put in front of the parts that are still to go. The part itself is not added.
  - Any other error ends the walk with that error: the kind `NotFound` when nothing is there, `NotADirectory` when the walked path names a file, `PermissionDenied` when a folder may not be searched, and whatever else the system says.
- X4. The part `..` and the folder mark: when the walked path is the root, nothing is asked and nothing changes. Otherwise the system is asked with `std::fs::read_link` for the walked path followed by `/.`; an error of any kind but `InvalidInput` ends the walk with that error, which is `NotADirectory` when the walked path names no folder and `PermissionDenied` when the folder may not be searched. Then, for `..`, the last part of the walked path is taken away; for the folder mark the walked path stays.
- X5. The walk asks the system nothing else and opens nothing. Every question names the walked path, in which every part was no symbolic link when it was asked, and at most one part more. So the system is never asked to follow a link that the walk found.

### One attempt, and the second

- X6. *The look.* The walked path is asked once with `std::fs::symlink_metadata`. An error ends the attempt with that error. A regular file goes on to X7. A symbolic link ends the attempt as *out of date*: the entry was replaced after the walk asked it. Anything else, a folder, a named pipe, a socket or a device, ends the attempt as *not a file*, and nothing is opened.
- X7. *The open.* `pero_platform::open_regular(walked, LastLink::Refuse)`. `Ok` is the file of the attempt. `OpenError::NotRegular` with `EntryKind::Link` ends the attempt as out of date. `NotRegular` with any other kind ends it as not a file: such an entry came under the name after the look, was opened without waiting and closed (135 O6). `OpenError::Io` ends the attempt with its `source`.
- X8. A read makes one attempt, X1 to X7, and a second one, from the given path again, in exactly two cases: the first ended as out of date; or it ended with an error of the kind `NotFound` after its walk had read at least one link. The result of the second attempt is the result of the read. A second attempt that ends as out of date is the error of the second row of the table in section 4. There is never a third attempt.
- X9. A walk that reads a 41st link ends with the error of the first row of that table. It is an end like any other error: X8 gives it no second attempt.
- X10. *What a read gets.* `Ok` with the `OpenedFile` of X7; the error of a question, of the open or of X8 and X9; or “not a file”. An error and a refusal name the path as it was given. The walked path is in no value that leaves the read (D12).
- X11. Nothing in X1 to X8 waits for another process, creates, changes, removes or locks anything, reads the clock, the environment or the current directory, or keeps anything after the read returns.

### The secrets read

These statements take the place of 132 F2 (steps 1 to 4), F3, F4, F5, P8 and G3; section 7 has the old and the new text of each. Everything else of 132 holds as written.

- S1. A file is read in these steps, and the first failure is the error of the call:
  1. The file is opened by X1 to X10. An error is `SecretsError::Read` with it as the `source`: for a path at which nothing exists its kind is `NotFound`, and for a file that the user of the daemon may not read it is `PermissionDenied`. “Not a file” is `NotAFile`.
  2. `OpenedFile::owner()` is not `pero_platform::current_uid()`: `ForeignOwner` with both numbers.
  3. `OpenedFile::mode()` has a bit of `0o077`: `OpenToOthers` with that mode, which is the twelve permission bits. The modes `0600` and `0400` pass, and so do `0700` and `0500`.
  4. At most `MAX_FILE_BYTES + 1` bytes are read from `OpenedFile::into_file()`, with one bounded read. A failure is `Read`.
  5. to 7. As the steps 5 to 7 of 132 F2: `FileTooLarge`, `NotUtf8`, `Line`.
- S2. In the steps 2 and 3 no byte of the file was read. The kind, the owner, the mode and the bytes are those of one opened file (135 C1).
- S3. `file` in every error is the path as the space file has it, and the space is as 132 says. A link is followed by the walk, so the kind, the owner and the mode are those of what the link leads to.
- S4. A call reads nothing of the process but its effective user id, once for a read of a file. No clock is needed, and none is taken.
- S5. `ForeignOwner` is as section 4 gives it: its text, no source, and the control characters of the path written as U+FFFD in the message while the field keeps the text.
- S6. Access lists and the folders above the file are not looked at (132 F4 without its first words).
- S7. Every future of `EnvFileSecrets` is ready at its first poll, also outside every runtime, and a call never waits for another process, whatever is done to the path during the call (X11, G5).

### The read of a workflow file

These statements take the place of the steps 1 and 2 of 134 B2 and of 134 D19; 134 B1, B3, B4 and B5 hold as written.

- Y1. The steps, in this order; the first that fails is returned, each with `path()` as `path`:
  1. The file is opened by X1 to X10. An error is `WorkflowFileError::Read` with it as the `source`. “Not a file” is `NotAFile`.
  2. `OpenedFile::size()` is more than `max_bytes`: `TooLarge { path, limit: max_bytes }`, and no byte is read.
  3. At most `max_bytes + 1` bytes are read from `OpenedFile::into_file()`. A failure: `Read`. More than `max_bytes` bytes arrived: `TooLarge { path, limit: max_bytes }`.
- Y2. No owner and no mode is checked, and nothing of the process is read (134 G4).
- Y3. The read does not use the stamp of the scan and does not use a path that the scan resolved: it walks the text of `path()` anew at every call (134 B3, D10).

### What holds when the path changes during a read

- G1. *One file.* What a read hands on or checks, the kind, the owner, the mode, the size and the bytes, is of one opened file, whatever is done to the path during the call (135 C1).
- G2. *A path that nobody changes.* The read gives the file that the system itself resolves the path to, and where the system refuses the path, the read refuses it with an error of the same kind (M23). Three differences. Two by D6: a path with more than 40 links is refused with the error of X9, on both systems; and on macOS a path with 33 to 40 links is read, where the system refuses it. The third is a link whose text is not what the system follows, which are the links of `/proc` on Linux that stand for an open file or for a folder of a process: the walk follows the text (section 14).
- G3. *A symbolic link that is replaced by a rename.* Every link of the path is read at one moment, whole: its text is the one before or the one after the rename, never a part of either and never empty (M11). The file that is opened is the one that the walked path names, and no link is followed after its text was read. So when one link is replaced by another during the call, the read answers for the old target or for the new one: it gives the file there, whole, or the refusal that the same read gives for that target when nothing moves. It never gives a file that lies behind neither target, and never a mix of two files (M12). This holds for a link at the last part of the path and for a link in a folder above, for relative and for absolute texts, and for several links that are replaced during one call; a path that crosses two links which are both replaced may be answered with the old text of one and the new text of the other.
- G4. *An old target that is removed.* When a link is replaced by a rename and its old target is removed or moved away afterwards, a read that was on its way to the old target finds nothing there and walks again (X8); it then answers for the new target. One such replacement during a call never gives `NotFound` (M16). Two of them during one call can (M17).
- G5. *An entry that is replaced by a rename.* When the file itself is replaced, by a regular file, a symbolic link, a named pipe or anything else, the read answers for one of the two entries (G1), with one exception that is a refusal: the error of X8, when a link took the place twice. A named pipe or a device is opened only when it comes under the name between the look and the open, and then without waiting (X7). No change of the path makes a read wait for another process.
- G6. *What is true, not what is convenient.* A link or a file that is removed and not replaced gives `NotFound`, because the path names nothing; so does an entry that is removed and made again, for a read that falls between the two (D5). `ln -sfn` works that way: it removes the link and makes it again. Section 13 tells 232 and 302 to say so.
- G7. Section 14 has what is not promised.

### Workspace

- W1. `scripts/check.sh` passes.
- W2. `crates/pero-config/Cargo.toml` gains the one line `pero-platform = { workspace = true }` under `[dependencies]`. `Cargo.lock` gains the one line `"pero-platform",` in the dependency list of the package `pero-config`, and no `[[package]]` entry. The direct dependencies of the crate outside tests are `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror` and `toml`. The root `Cargo.toml` and `tests/acceptance/Cargo.toml` do not change: the acceptance crate already depends on everything that the new target uses.
- W3. No file below `crates/pero-config/src` holds the text `unsafe_code`, `target_os` or `libc`, in a comment either (132 W5): the crate still names no system and no number of one.
- W4. The two reads give their path to nothing but the walk. The part of `src/secrets.rs` and of `src/links.rs` above the test module holds none of the texts `fs::metadata`, `.metadata()`, `File::open`, `OpenOptions`, `canonicalize`, `read_dir`, `.exists()`, `try_exists` and `LastLink::Follow`, in a comment either. `src/sources.rs` cannot be searched that way, because the scan in it makes such calls until 137; its `read` is read by the reviewer.
- W5. The documentation comments say what this specification says. That of `SecretsError::NotAFile` keeps “It was not opened”, with the exception of X7. That of `OpenToOthers` (“The file was not opened”) becomes “No byte of it was read”, and so for `ForeignOwner`. That of the two `Read` variants names the questions about the path and the two built errors. Those of `EnvFileSecrets`, of the private read and of `WorkflowFile::read` lose their paragraphs on the window between the look and the open, say what G1 to G6 say in a few lines, and name the one wait without an end that is left: a file that the system calls regular on a volume that hangs. The sentence that the folder of a secrets file must be writable only by the user of the daemon or an administrator stays. The crate comment of `src/lib.rs` gets a paragraph for this task, as it has one for each of 130 to 134. The times that the comment of `EnvFileSecrets` quotes from 132 are measured again by the developer or dropped.
- W6. The changed statements of section 7 and the changed texts of section 8 are in their files, exactly as given there.

## 6. How it is tested

The cases are in `test-cases.md`. Kinds: **A** acceptance, **U** unit, **R** read by the code reviewer, **C** a command of the integration tester, **I** the pull request check.

- T1. Every acceptance test works in a new `tempfile::tempdir()`. Outside it a test names `/bin/sh` and `/dev/null`: it gives them to the functions under test, and it asks `std` for the owner, the mode and the bytes of `/bin/sh` to know what to expect. On Linux the swap support reads two texts of the system about itself for one line of its output. No test reads the clock, sleeps, or asserts how long something took. The acceptance crate has no `cfg(target_os)` and no `unsafe`.
- T2. A call whose path names or may name a named pipe runs on a thread that is never joined, and the test waits with `pero_acceptance::wait_for`, whose watchdog only ends a failing test. A test opens a named pipe itself in the cases 8 and 15 only: with threads that wait in the open for writing, and with the control at the end of the case.
- T3. Both systems run every case, and no case expects different answers of them. The number of rounds of a swap case is the one thing that depends on the system: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says, because the fault that the rounds look for is one of Linux.
- T4. *A swap case* names two answers. Each may come on both systems, and each must have come at least once in every round. Any other answer fails the case at once, with the answer and the number of the call. **Such a failure names an answer: it is never flaky and is never run again;** it is a finding against the code, or against this design. A swap case that cannot run, because a step of its swapper fails or the reader never sees one of the two answers, fails; it does not pass in silence. Every swap case writes one line of numbers to standard error, with one write, also when it passes.
- T5. *How a test catches a look in front of the open.* 135, code review 1, found that a look which only refuses earlier changes no answer, so no swap case can see it. This design has such a look on purpose (D3), and three things about it can go wrong; each has its test:
  - *The look is missing*, and a named pipe is opened for a moment. Its answer is the same, so the test looks at the pipe: a thread waits in the open of the pipe for writing, which returns as soon as anything opens the pipe for reading, and the read under test is called 2 000 times. A read without the look let the writer through at its first calls in 24 of 24 runs, and the read of this design never did (M22). A second pipe of the same age, which the read is never given, tells a read that opens from another program that opens every new entry of the folder. The design met such a program: while a container had the scratch folder of the probe mounted, a writer on a new pipe there came through after about 10 ms although nothing of the probe asked anything, in 6 of 6 runs, and never once the container had ended; the file sharing of the container tool is the likely cause. The cases 8 and 15. A unit test holds the same without a thread: the walk and the look, which contain no open, refuse the pipe (case 44).
  - *The values of the look are used* in the place of those of the opened file. The swap cases 33, 34 and 38 give the name to two entries in turn by hard links, so that the look and the open can meet different entries: M20 has one wrong answer in 11 calls on ext4 and one in 345 on macOS for that fault.
  - *The look, or anything else in front of the walk, lets the system follow the links* (`std::fs::metadata` of the path as given). On macOS a fixed case fails, for certain: a path through 40 links, which the walk reads and the system refuses (cases 7 and 12; M24). On Linux no fixed layout tells the two apart, and the swap cases 31 and 36 fail by number: their decoy is a folder, so a look that goes astray meets a folder and refuses a file that is there (M26: 49 to 66 wrong refusals in 8 million calls). Beside the tests, a command searches the file of the secrets read for the calls that follow a link (case 64), and case 52 has the reviewer read that the path as given reaches no call but the walk.
- T6. *What the swap cases can catch on which system.* Every faulty shape below fails a case by number and not for certain; the one exception is the row for macOS. The rates are those of section 2, on one machine; a case is 20 rounds on Linux and 2 on macOS, of 20 000 calls at least, and of 50 000 in the cases 31 and 36, whose decoy is a folder:

  | Shape | Fails | Where | Wrong answers to expect in one run of one case |
  | --- | --- | --- | --- |
  | `open_regular(path, Follow)` on the path as given | 30, 35 | Linux on ext4 | About 18 in 400 000 calls: a folder (M1) |
  | the same | 31, 36 | Linux on ext4 | About 4 to 8 in 1 000 000 calls: a refusal for the decoy, or `NotFound` (M26) |
  | the same, with a second call after a `NotFound` | 31, 36 | Linux on ext4 | The same: the refusal for the decoy is of another kind, and no second call follows it |
  | A look with links followed in front of the walk | 31, 36 | Linux on ext4 | About 6 to 8 in 1 000 000 calls: a refusal for the decoy (M26) |
  | the same | 7, 12 | macOS | Certain: the path through 40 links is refused |
  | No second attempt | 32, 37 | both, on every file system | Linux: about 110 in 400 000 calls. macOS: about 3 in 40 000 (M15) |
  | The values of the look in the place of those of the handle | 33 | both | Linux: tens of thousands in 400 000 calls. macOS: about 110 in 40 000 (M20) |
  | An open that waits after the look | 34, 38 | both | The reader is held in the open of the pipe, and the watchdog ends the case (135, code review 1: after 0 to 3 641 calls) |

  On tmpfs and on overlayfs the four rows for ext4 catch nothing (M2, M8, M26): a run of the target in a container whose temporary folder is the overlay of the container proves nothing about them. That is why case 63 exists, and why the recommendation of section 13 for the main session asks for it.
- T7. A case that depends on who runs it says so: as the user id 0 it writes one line directly to standard error that names what it did not check, and then checks what its row names for that user.
- T8. The frozen targets of 130 to 135 and of 220 are not changed and pass (case 61).

## 7. Changed statements of 132, 133 and 134

132, 133 and 134 are closed, and their statements stand in their own files. As 021 did for 013, 023 for 016 and 026 for 135, the developer of 136 writes the new text into those files: a pointer paragraph at the head of each file, and the new text in the place of the old one, with a mark “(Text of 136: …)” that says what changed. Each change below has its place, its old text and its new text. An old text stands exactly once in its file; it was taken from the file by a program and not typed. A change replaces the old text by the new text and touches nothing else of the line. There are 34 changes in six files, and they hold from the merge of 136.

None of these files is a frozen test. The changes are of documents, and they are part of the pull request of 136, where the code reviewer reads them (case 54). What changes for the frozen tests is in section 9: nothing.

The file `tasks/136-config-open/amendments.diff` holds all changes of this section and of section 8 as one diff, made by the same program from the same texts: `git apply --unidiff-zero tasks/136-config-open/amendments.diff` makes them, and the same command with `--check -R` tells afterwards that they are in the files exactly. The two sections are the text that binds. Where the diff no longer applies, because main has changed one of the files since, the developer makes that change by hand from its section and says so in `notes.md`.

The reason is the same for every change of this section unless it names another: the read no longer looks at a path and then opens the path, but reads the links itself, looks once and opens with `pero_platform::open_regular` (D1, D3, D4), which makes `pero-platform` a dependency (D7); and the owner of a secrets file is checked (D8).

### 7.1 `tasks/132-config-secrets/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Design iteration 1. Board line: “Secret provider interface
```

The new paragraph:

```text
Task 136-config-open changed statements of this specification: the read of a secrets file reads the symbolic links of the path itself, opens the file with `pero_platform::open_regular`, and compares the owner of the file with the user of the daemon. Changed: D7, D8 and D23; the steps 1 to 4 of F2; F3, F4, F5, P8, G3 and W3; the note for 232 and 302; A8. One variant was added to `SecretsError`, `ForeignOwner`; it stands in section 4 of the specification of 136 and not here. The old and the new text of each change stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.
```

**(b) D7.** The first sentence of the decision. Old:

```text
The kind is asked once before the open, with links followed, as 130 P6 does: a folder, a named pipe, a socket and a device are refused and not opened.
```

New:

```text
The symbolic links of the path are read by the crate itself, and what the path then names is asked once before the open: a folder, a named pipe, a socket and a device are refused and not opened. The kind that decides is that of the file that is then opened (136, X1 to X7). (Text of 136: these two sentences, which stand in the place of “The kind is asked once before the open, with links followed, as 130 P6 does”, with what was refused unchanged.)
```

**(c) D8.** Two sentences of the decision. Old:

```text
The owner is not compared with the user of the daemon (a file of another owner that passes this check cannot be opened anyway), and access lists and the modes of the folders above the file are not looked at. The mode is read with `std::os::unix::fs::PermissionsExt`, which is `std` and is the same on Linux and on macOS.
```

New:

```text
The owner is compared with the user of the daemon, and a file of another owner is refused with `SecretsError::ForeignOwner` (136 D8); access lists and the modes of the folders above the file are not looked at. The owner and the mode are those of the opened file, as `pero_platform::OpenedFile` gives them. (Text of 136: these two sentences. The old ones said that the owner is not compared, because “a file of another owner that passes this check cannot be opened anyway”, and that the mode is read with `std::os::unix::fs::PermissionsExt`.)
```

**(d) D23.** One sentence of the decision. Old:

```text
The crate still does not depend on `log`, Tokio, `pero-platform` or `clap`.
```

New:

```text
The crate still does not depend on `log` or `clap` and still uses no runtime; from 136 on it depends on `pero-platform`, for the open of a file (136 D7). (Text of 136: this sentence, which stands in the place of “The crate still does not depend on `log`, Tokio, `pero-platform` or `clap`.”)
```

**(e) F2, step 1.** The whole line. Old:

```text
  1. The system is asked once what the path names, with links followed. A failure is `Read` with the error of the system; for a path at which nothing exists its kind is `NotFound`.
```

New:

```text
  1. The symbolic links of the path are read, what the path then names is asked once, and a regular file is opened with `pero_platform::open_regular`, as 136, X1 to X10, say. A failure of a question or of the open is `Read` with the error of the system; for a path at which nothing exists its kind is `NotFound`, and for a file that the user of the daemon may not read it is `PermissionDenied`. A path with more than 40 symbolic links is `Read` with an error that the crate builds (136 X9). (Text of 136. The old step read “The system is asked once what the path names, with links followed. A failure is `Read` with the error of the system; for a path at which nothing exists its kind is `NotFound`.”)
```

**(f) F2, step 2.** The whole line. Old:

```text
  2. Anything but a regular file is `NotAFile`: a folder, a named pipe, a socket, a device. It is not opened.
```

New:

```text
  2. Anything but a regular file is `NotAFile`: a folder, a named pipe, a socket, a device. It is not opened. (Text of 136: one exception. An entry of such a kind that comes under the name between the question and the open is opened without waiting, found out and closed; 136 X7.)
```

**(g) F2, step 3.** The whole line. Old:

```text
  3. A mode with a bit of `0o077` is `OpenToOthers` with the mode `& 0o7777`. The file is not opened. The modes `0600` and `0400` pass, and so do `0700` and `0500`.
```

New:

```text
  3. The owner of the opened file is not the user of the daemon: `ForeignOwner` with both user ids. Then a mode with a bit of `0o077` is `OpenToOthers` with the mode, which is the twelve permission bits. Both are those of the opened file, and no byte of it was read. The modes `0600` and `0400` pass, and so do `0700` and `0500`. (Text of 136. The old step read “A mode with a bit of `0o077` is `OpenToOthers` with the mode `& 0o7777`. The file is not opened.”, with the same modes that pass.)
```

**(h) F2, step 4.** The whole line. Old:

```text
  4. The file is opened and at most `MAX_FILE_BYTES + 1` bytes are read. A failure is `Read`; for a file that its owner may not read the kind is `PermissionDenied`.
```

New:

```text
  4. At most `MAX_FILE_BYTES + 1` bytes are read from the opened file. A failure is `Read`. (Text of 136: the open is in step 1 now, and with it the kind `PermissionDenied` for a file that its owner may not read, whatever its other bits are; 136 D11.)
```

**(i) F3.** The whole line. Old:

```text
- F3. A link is followed in step 1, so the kind and the mode are those of what the link leads to, and `file` in an error is the path as the space file has it. What a path gives that is changed between step 1 and step 4 is not fixed.
```

New:

```text
- F3. A link is followed in step 1, so the kind, the owner and the mode are those of what the link leads to, and `file` in an error is the path as the space file has it. A call acts on one opened file: the kind, the owner, the mode and the bytes are those of the same file, whatever is done to the path during the call. Which file that is when the path changes during the call is said by 136, G1 to G6: when a symbolic link on the path is replaced by a rename, it is the file of the old target or of the new one. (Text of 136: the words “the owner”, and everything after the first sentence, which stands in the place of “What a path gives that is changed between step 1 and step 4 is not fixed.”)
```

**(j) F4.** The whole line. Old:

```text
- F4. The owner of the file, access lists and the folders above the file are not looked at.
```

New:

```text
- F4. The owner of the file is compared with the user of the daemon (F2, step 3). Access lists and the folders above the file are not looked at. (Text of 136: the first sentence; the old statement named the owner among what is not looked at.)
```

**(k) F5.** The first sentence of the statement. Old:

```text
Reading a file asks the system the one question of step 1 and does the one bounded read of step 4, and nothing else.
```

New:

```text
Reading a file asks the system what 136, X1 to X8, name, and nothing else: the text of a link for the parts of the path, what the path without links names, the open of `pero_platform::open_regular` with its question to the opened file, all of that at most twice, and then the one bounded read of step 4. (Text of 136: this sentence, which stands in the place of “Reading a file asks the system the one question of step 1 and does the one bounded read of step 4, and nothing else.”)
```

**(l) P8.** The second sentence of the statement. Old:

```text
A call holds the daemon for the time of its reads and never waits for another process (F2, step 2).
```

New:

```text
A call holds the daemon for the time of its reads and never waits for another process, whatever is done to the path during the call (F2, steps 1 and 2; 136 G5). (Text of 136: the words after “another process”. Until 136 the statement held only for a path that nobody changed between the question and the open: 132, code review 1, finding 4.)
```

**(m) G3.** The first sentence of the statement. Old:

```text
A call reads nothing of the process: not the environment, the user or the current directory.
```

New:

```text
A call reads nothing of the process but its effective user id, which a read of a file compares with the owner of the file (F2, step 3): not the environment and not the current directory. (Text of 136: the user id; the old sentence named “the user” among what is not read.)
```

**(n) W3.** The second sentence of the statement. Old:

```text
The dependencies of the crate outside tests do not hold `log`, `tokio` or `pero-platform`.
```

New:

```text
The dependencies of the crate outside tests do not hold `log`. (Text of 136: the old sentence named `tokio` and `pero-platform` too. From 136 on the crate depends on `pero-platform`, and through it the dependency tree holds `libc` and `tokio`; the crate itself still uses no runtime. 136 D7 and W2.)
```

**(o) The note for 232 and 302.** The last sentence of the note. Old:

```text
A change of the path needs a restart, like every change of a space file (131 D21); a change of the content does not.
```

New:

```text
A change of the path needs a restart, like every change of a space file (131 D21); a change of the content does not. (Text of 136: the daemon now refuses a file whose owner is not its user, and a symbolic link on the path of a secrets file may be replaced by a rename while the daemon runs. What a person must know of both is in 136, section 13.)
```

**(p) A8.** The second sentence of the assumption. Old:

```text
The owner, access lists and the folders above are not checked.
```

New:

```text
Access lists and the folders above are not checked. (Text of 136: the owner is checked, 136 D8; the old sentence named it among what is not checked.)
```

### 7.2 `tasks/132-config-secrets/test-cases.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Design iteration 1. The statement numbers refer to `spec.md`, section 6;
```

The new paragraph:

```text
Task 136-config-open changed two cases of this file, 69 and 72, which are a command and a reading of the code. The old and the new text of each stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case of kind A changed, and the frozen target `config_secrets` is as it was.
```

**(b) Case 69.** The cell “Expected” of the row. Old:

```text
The first shows nothing. The second shows one added line in each file: `log` among the dev-dependencies of the acceptance crate, and `log` in the dependency list of the package `pero-acceptance`. The tree names none of `log`, `tokio` and `pero-platform`
```

New:

```text
(Text of 136: this row described the diff of 132 and a dependency tree without `pero-platform`: “The first shows nothing. The second shows one added line in each file: `log` among the dev-dependencies of the acceptance crate, and `log` in the dependency list of the package `pero-acceptance`. The tree names none of `log`, `tokio` and `pero-platform`”. From 136 on the crate depends on `pero-platform`. The tree is held by case 60 of `tasks/136-config-open/test-cases.md`, and this row is no longer run.)
```

**(c) Case 72.** The cell “Expected” of the row. Old:

```text
One question about what the path names, with links followed; then one open and one read of at most `MAX_FILE_BYTES + 1` bytes. Nothing else is asked of the file system. Nothing is written, created, removed or locked. Nothing reads the environment, the user, the current directory or the time
```

New:

```text
(Text of 136: this row described a look at the path and then an open of the path: “One question about what the path names, with links followed; then one open and one read of at most `MAX_FILE_BYTES + 1` bytes. Nothing else is asked of the file system. Nothing is written, created, removed or locked. Nothing reads the environment, the user, the current directory or the time”. The read is described by 136, X1 to X10 and S1, and read by case 50 of `tasks/136-config-open/test-cases.md`; a reviewer holds the code against that case and not against this row.)
```

### 7.3 `tasks/133-config-access/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Design iteration 1. Board line: “Proposed by 130 design review 1:
```

The new paragraph:

```text
Task 136-config-open changed one statement of this specification, W3: the crate `pero-config` depends on `pero-platform` from 136 on. The old and the new text stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.
```

**(b) W3.** The second sentence of the statement. Old:

```text
The dependencies of the crate outside tests are `jiff`, `pero-contracts`, `serde`, `thiserror` and `toml`, and nothing else: not `pero-access`, `pero-platform`, `tokio` or `log`.
```

New:

```text
The dependencies of the crate outside tests are `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror` and `toml`, and nothing else: not `pero-access` or `log`. (Text of 136: `pero-platform` joined the list, for the open of a file, and it brings `libc` and `tokio` into the dependency tree; the old sentence had five names and excluded `pero-platform` and `tokio`. 136 D7 and W2.)
```

### 7.4 `tasks/133-config-access/test-cases.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Design iteration 1. The statement numbers refer to `spec.md`, section 6;
```

The new paragraph:

```text
Task 136-config-open changed one case of this file, 50, which is a command. The old and the new text stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case of kind A changed.
```

**(b) Case 50.** The cell “Expected” of the row. Old:

```text
No difference, exit code 0. Five lines below the crate: `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml`
```

New:

```text
(Text of 136: this row described the diff of 133 and a tree of five lines: “No difference, exit code 0. Five lines below the crate: `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml`”. From 136 on there are six, with `pero-platform`. The tree is held by case 60 of `tasks/136-config-open/test-cases.md`, and this row is no longer run.)
```

### 7.5 `tasks/134-config-sources/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Design iteration 1. Part “Config and spaces”, crate `crates/pero-config/`.
```

The new paragraph:

```text
Task 136-config-open changed statements of this specification: `WorkflowFile::read` reads the symbolic links of the path itself and opens the file with `pero_platform::open_regular`, which does not wait. Changed: D4 and D19; the steps 1 and 2 of B2; W3; A11; the note for 232 and 302. The scan and the lookup of a working directory are as they were. The old and the new text of each change stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.
```

**(b) D4.** The last sentence of the decision. Old:

```text
What differs between volumes (letters, forms of a name) is decided by the volume and not by the system, so asking the system would give the wrong answer (D21).
```

New:

```text
What differs between volumes (letters, forms of a name) is decided by the volume and not by the system, so asking the system would give the wrong answer (D21). (Text of 136: the decision holds for the scan and for the lookup. `WorkflowFile::read` opens its file with `pero_platform::open_regular` from 136 on, so the crate depends on `pero-platform`; it still asks nowhere which system it runs on. 136 D7.)
```

**(c) D19.** Everything after the title of the decision. Old:

```text
`read` asks what the path names (so that a named pipe is refused before the open, which would wait on it), opens, and then takes the kind and the size from the opened file itself and reads at most the bound plus one byte. So the bytes that are returned are always those of a regular file of at most the bound, whatever happened to the path in between. One window is left and is said here, as 132, code review 1, finding 3, asks: a path that is a regular file at the question and a named pipe at the open makes the open wait for a writer. Only a process that can write into the `pero` folder can do that, it can also run commands as the daemon’s user, and closing the window needs an open that does not wait, which `std` offers on neither system without a number that differs between them, so it belongs to `pero-platform`. Section 10 proposes to widen task 135, which exists for the same window of the secrets file (A11).
```

New:

```text
`read` reads the symbolic links of the path itself, asks what the path then names (so that a named pipe is refused without being opened), opens the file with `pero_platform::open_regular`, which does not wait, and then takes the kind and the size from the opened file itself and reads at most the bound plus one byte. So the bytes that are returned are always those of a regular file of at most the bound, whatever happened to the path in between, and no change of the path makes the open wait. (Text of 136: the whole decision but its title. The old text had one question with links followed and an open of `std`, and it named one window: a path that is a regular file at the question and a named pipe at the open made the open wait for a writer. 136 closed it; 136, X1 to X10 and Y1.)
```

**(d) B2, step 1.** The whole line. Old:

```text
  1. One question about the path. It fails: `WorkflowFileError::Read`. The path names something that is not a regular file: `NotAFile`, and nothing is opened, so a named pipe does not make the call wait.
```

New:

```text
  1. The symbolic links of the path are read, and what the path then names is asked once (136, X1 to X6). A question fails: `WorkflowFileError::Read`; so does a path with more than 40 symbolic links (136 X9). The path names something that is not a regular file: `NotAFile`, and nothing is opened, so a named pipe does not make the call wait. (Text of 136: the links, which the system followed in the one question that this step was: “One question about the path. It fails: `WorkflowFileError::Read`.”)
```

**(e) B2, step 2.** The whole line. Old:

```text
  2. The file is opened for reading. It fails: `Read`.
```

New:

```text
  2. The file is opened for reading, with `pero_platform::open_regular`, which does not wait. It fails: `Read`. In two cases the steps 1 and 2 are made a second time, at once (136 X8). (Text of 136: the open that does not wait, and the second sentence.)
```

**(f) W3.** The second sentence of the statement. Old:

```text
The dependency tree of `pero-config` names none of `tokio`, `pero-platform`, `pero-workflow`, `log` and `clap`.
```

New:

```text
The dependency tree of `pero-config` names none of `pero-workflow`, `log` and `clap`. (Text of 136: the old sentence named `tokio` and `pero-platform` too. From 136 on the crate depends on `pero-platform`, which brings `libc` and `tokio` into the tree. 136 D7 and W2.)
```

**(g) A11.** The whole line. Old:

```text
- A11. The read takes its bound from the caller, and the open can wait in the window of D19.
```

New:

```text
- A11. The read takes its bound from the caller. (Text of 136: the old line went on “and the open can wait in the window of D19”; 136 closed that window.)
```

**(h) The note for 232 and 302.** The end of the note. Old:

```text
that links are followed (D9).
```

New:

```text
that links are followed (D9). (Text of 136: and that a symbolic link on the path of a source may be replaced by a rename while the daemon runs, with what 136, section 13, says of it.)
```

### 7.6 `tasks/134-config-sources/test-cases.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Design iteration 1. The statement numbers refer to `spec.md`, section 6;
```

The new paragraph:

```text
Task 136-config-open changed two cases of this file, 65 and 69, which are a command and a reading of the code. The old and the new text of each stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case of kind A changed, and the frozen target `config_sources` is as it was.
```

**(b) Case 65.** The cell “Expected” of the row. Old:

```text
The diff prints nothing. The tree names none of `tokio`, `pero-platform`, `pero-workflow`, `log` and `clap`
```

New:

```text
(Text of 136: this row described the diff of 134 and a tree without `pero-platform`: “The diff prints nothing. The tree names none of `tokio`, `pero-platform`, `pero-workflow`, `log` and `clap`”. From 136 on the crate depends on `pero-platform`. The tree is held by case 60 of `tasks/136-config-open/test-cases.md`, and this row is no longer run.)
```

**(c) Case 69.** The cell “Expected” of the row. Old:

```text
The four steps of B2 in their order: the question about the path, the open for reading, the question to the opened file, and a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. Nothing is allocated from the size that the file claims without the bound
```

New:

```text
(Text of 136: this row described a question about the path and an open of `std`: “The four steps of B2 in their order: the question about the path, the open for reading, the question to the opened file, and a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. Nothing is allocated from the size that the file claims without the bound”. The read is described by 136, X1 to X10 and Y1, and read by case 51 of `tasks/136-config-open/test-cases.md`; a reviewer holds the code against that case and not against this row.)
```

## 8. The texts that stated the condition on the operator

The decision of the person withdraws the condition “no symbolic link on the path of a secrets file or of a source is replaced or removed while the daemon runs”. These are the merged texts that state it, or that say of the third instance of 135 K5 that it “was not seen”. Those in task folders are changed by the developer of 136, in the same way as the texts of section 7: there are 20 changes in three files, and they hold from the merge of 136. Two more places are not changed by this task; 8.4 and 8.5 say why and what is done about them.

The condition is not withdrawn everywhere, and the new texts say where it stands: for the data root (115; the decision of the person names a secrets file and a source), for a caller that gives `open_regular` a path with a link, and for the scan of a space folder and the lookup of a working directory until the task of section 12 is merged.

### 8.1 `tasks/135-config-secrets-open/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Task 026-platform-open-swap-answer changed statements of this specification
```

The new paragraph:

```text
Task 136-config-open changed texts of this specification, after the person had decided on 2026-12-30 that a secrets file or a workflow source may lie behind a symbolic link that is replaced while the daemon runs, and after the design of 136 had run on Linux what 026 had read from the sources. Nothing of the function, of a type or of a signature changed. Changed: one sentence of K5; in section 11, the notes for 136, for 115 and for 232 and 302; in section 12, the point on a symbolic link that is replaced. The old and the new text of each stand in section 8 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.
```

**(b) K5, the third instance.** One sentence of the statement. Old:

```text
A third instance was not seen and has no case; it is read from the sources of Linux (026, section 3.4): when a symbolic link that stands for a folder above the last part of the path is replaced during the call, the system can look the rest of the path up from the folder that holds the link, or from `/`, and the call is then `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name there.
```

New:

```text
A third instance has no case here. It was read from the sources of Linux (026, section 3.4) and then seen, in the probe of the design of 136 on ext4 (136, section 2, M5 to M7): when a symbolic link that stands for a folder above the last part of the path is replaced during the call, the system can look the rest of the path up from the folder that holds the link, or from `/`, and the call is then `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name there. By the same sources a link that is removed does the same; that was not run. (Text of 136: “and then seen”, with the place of its numbers, and the sentence on a link that is removed. The sentence began “A third instance was not seen and has no case; it is read from the sources of Linux (026, section 3.4)”.)
```

**(c) Section 11, the note for 136.** The end of the note, from the words “Not seen”. Old:

```text
Not seen, read from the sources of Linux: when the link stands for a folder above the file, as the `current` link of a deploy does, one read can be `Io` with `NotFound`, another refusal, or an `Ok` of the file of the same name under the folder that holds the link or under `/`; `open_regular` cannot tell, and the checks of the owner and of the mode hold for the file that was opened, whichever it is. What a caller does with a `NotFound` or a refusal that one reload gets, and whether a path may lead through a link that is replaced or removed while the daemon runs, is for 136 to decide; the condition that this specification can give is that no symbolic link on such a path is replaced or removed while the daemon runs (section 12; 026, section 10). The draft cases 105 to 107 move a link at the last part of the path under a reader and allow two answers: on Linux they can meet the answer that was seen, so 136 allows it there, as the cases 24 and 25 do, or moves the files themselves by hard links, as case 44 does. CS2 of the draft says of a path that is changed during the call that the file is “the one before or the one after”; by the third instance of K5 that need not hold through a link that is replaced, so 136 does not take that sentence over as it stands. (Text of 026: everything after the first sentence.)
```

New:

```text
Read from the sources of Linux, and seen since in the probe of the design of 136 (its section 2): when the link stands for a folder above the file, as the `current` link of a deploy does, one read can be `Io` with `NotFound`, another refusal, or an `Ok` of the file of the same name under the folder that holds the link or under `/`; `open_regular` cannot tell, and the checks of the owner and of the mode hold for the file that was opened, whichever it is. What a caller does about it was decided by 136, after the person had decided on 2026-12-30 that such a path may lead through a link that is replaced while the daemon runs: the two reads of `pero-config` read every symbolic link of the path themselves and call `open_regular` with a path that holds none and with `Refuse`. So the system follows no link for them, and a read gives the file of the old target or of the new one (136, D1 and G1 to G6). The condition on the operator that stood here is withdrawn for these two reads; for a caller that gives the function a path with a link it stands (section 12). The draft cases 105 to 107, and the sentence of CS2 of the draft that the file is “the one before or the one after”, are replaced by the cases 30 to 38 and by G3 of 136. (Text of 026: everything after the first sentence, up to “whichever it is.” Text of 136: in that part the words “and seen since in the probe of the design of 136 (its section 2)”, where the note said “Not seen”; and the sentences after it, which stand in the place of three: one that left the decision to 136 and gave the condition “that no symbolic link on such a path is replaced or removed while the daemon runs”, one on the draft cases 105 to 107, and one on CS2 of the draft.)
```

**(d) Section 11, the note for 115.** The end of the note. Old:

```text
115 rests on a condition that the function cannot check: no symbolic link on the path of the data root is replaced or removed while the daemon runs (section 12). (Text of 026: the last three sentences.)
```

New:

```text
115 rests on a condition that the function cannot check: no symbolic link on the path of the data root is replaced or removed while the daemon runs (section 12). The decision of the person of 2026-12-30 names a secrets file and a source and not the data root, so the condition stands for it; a read that must hold without the condition reads the links itself, as the reads of `pero-config` do from 136 on (136, section 5). (Text of 026: the three sentences before this one. Text of 136: this sentence.)
```

**(e) Section 11, the note for 232 and 302.** The last sentence of the note. Old:

```text
The note of 132 for these two tasks stays; 136 gives it its final words.
```

New:

```text
The note of 132 for these two tasks stays; its final words, with what holds for a symbolic link that is replaced while the daemon runs, are in 136, section 13. (Text of 136: this sentence, which stands in the place of “The note of 132 for these two tasks stays; 136 gives it its final words.”)
```

**(f) Section 12, the point on a link that is replaced: what was seen.** Two sentences of the point. Old:

```text
Two things, and only the first was seen. Seen (K5; the cases 24 and 25):
```

New:

```text
Two things, and both were seen: the first in a run of the pull request check, the second in the probe of the design of 136 (136, section 2). Seen (K5; the cases 24 and 25):
```

**(g) Section 12, the same point: the second thing.** The start of one sentence of the point. Old:

```text
Not seen, and read from the sources of Linux and not from a run (026, section 3.4):
```

New:

```text
Read from the sources of Linux (026, section 3.4) and then seen, on ext4 and not on tmpfs or overlayfs (136, section 2, M5 to M8):
```

**(h) Section 12, the same point: the condition.** The end of the point. Old:

```text
So the condition for a path that must not be misread is one on the operator: no symbolic link on it is replaced or removed while the daemon runs. (Text of 026.)
```

New:

```text
So a caller that must not misread such a path gives the function no link to follow: it reads every link itself and calls with a path that holds none, as the two reads of `pero-config` do from 136 on (136, section 5). For a caller that does not, the condition is one on the operator: no symbolic link on the path is replaced or removed while the daemon runs. (Text of 026: the point. Text of 136: “and both were seen”, “and then seen” with the place of the numbers, and the last two sentences, which stand in the place of “So the condition for a path that must not be misread is one on the operator: no symbolic link on it is replaced or removed while the daemon runs.”)
```

### 8.2 `tasks/135-config-secrets-open/test-cases.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Task 026-platform-open-swap-answer changed cases of this file
```

The new paragraph:

```text
Task 136-config-open changed one row of this file, the row of K5 in the section “Coverage”. The old and the new text stand in section 8 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136. No case changed.
```

**(b) The coverage row of K5.** The end of the row. Old:

```text
the third instance, a replaced link above the last part, was not seen and has no case; the rest is stated as a limit
```

New:

```text
the third instance, a replaced link above the last part, has no case here: it was seen in the probe of the design of 136 (its section 2), and the cases 31 and 36 of `tasks/136-config-open/test-cases.md` stage it against the two reads of `pero-config`, which follow no link through the system; the rest is stated as a limit (Text of 136: the words after “the last part,”, which stood as “was not seen and has no case”)
```

### 8.3 `tasks/026-platform-open-swap-answer/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the line that starts with the words below, with an empty line before and after it. The line starts:

```text
Design iteration 3. Design review 1 asked for changes in twelve findings
```

The new paragraph:

```text
Task 136-config-open added a marked sentence in six places of section 10, which are in the notes on the condition, on `pero-config` as merged, for 136 and for 232 and 302, and to the points 1, 2 and 3 of section 13 of this specification, after the person had answered point 2 on 2026-12-30 and the design of 136 had run on Linux what section 3 read from the sources. Each added sentence is marked “(Text of 136: …)”, and the old and the new text stand in section 8 of `tasks/136-config-open/spec.md`. Nothing else changed: the sections 1 to 9 are the record of what 026 knew and did. The added sentences hold from the merge of 136.
```

**(b) Section 10, the condition.** The last sentence of the note. Old:

```text
The usual layout that breaks it is a `current` link that a deploy moves from one release folder to the next, with the source or the secrets file below it.
```

New:

```text
The usual layout that breaks it is a `current` link that a deploy moves from one release folder to the next, with the source or the secrets file below it. (Text of 136: the person decided on 2026-12-30 that this layout is supported for a secrets file and for a source. From the merge of 136 the condition is withdrawn for the read of a secrets file and for `WorkflowFile::read`, which read the links themselves (136, section 5). It stands for the data root, and for the scan of a space folder and the lookup of a working directory until the task that 136, section 12, splits off is merged.)
```

**(c) Section 10, `pero-config` as merged.** The last sentence of the note. Old:

```text
a `NotFound` that one reload gets for a workflow that is there is what 136 has to look at.
```

New:

```text
a `NotFound` that one reload gets for a workflow that is there is what 136 has to look at. (Text of 136: both reads were changed by 136. What this note gives as “Not seen, by the sources” was seen in the probe of its design: on ext4 an open with links followed missed the file 75 times in 8 million calls and opened the file of the same name in the folder of the link 61 times in 8 million, and `std::fs::metadata` and `std::fs::read_dir` went astray in the same way; 136, section 2.)
```

**(d) Section 10, the note for 136: what was not seen.** The last sentence of one point of the note. Old:

```text
they do not say that it is the file that was meant.
```

New:

```text
they do not say that it is the file that was meant. (Text of 136: seen since, on ext4, in the probe of the design of 136; its section 2, M5 to M7.)
```

**(e) Section 10, the note for 136: the two decisions.** The end of one point of the note. Old:

```text
or whether the condition above is stated as a requirement.
```

New:

```text
or whether the condition above is stated as a requirement. (Text of 136: decided. Such a link is supported, by the decision of the person. A read gives the file of the old target or of the new one, and a `NotFound` that comes from a target which was removed after the link was moved is looked at a second time inside the read; 136, D1, D5 and G1 to G6.)
```

**(f) Section 10, the note for 136: the swap cases.** The last sentence of one point of the note. Old:

```text
A case that moves a link above the last part would stage the third instance of K5 and could not be strict on Linux.
```

New:

```text
A case that moves a link above the last part would stage the third instance of K5 and could not be strict on Linux. (Text of 136: that holds for a case against `open_regular` with `Follow`. The cases of 136 move such a link under the two reads of `pero-config`, which follow no link through the system, and are strict on both systems.)
```

**(g) Section 10, the note for 232 and 302.** The last sentence of the note. Old:

```text
If the person decides that a `current` link must be supported (section 13), that is a new task for 136 or after it, not a sentence in a readme.
```

New:

```text
If the person decides that a `current` link must be supported (section 13), that is a new task for 136 or after it, not a sentence in a readme. (Text of 136: the person decided so, and 136 is that task for the two reads. What 232 and 302 write is in 136, section 13, and no longer the condition as this note has it.)
```

**(h) Section 13, point 1.** Two sentences of the point. Old:

```text
Nobody here looked whether it is known, and nobody reproduced it. A report needs a reproduction on a Linux host first (point 3).
```

New:

```text
Nobody here looked whether it is known, and nobody reproduced it. A report needs a reproduction on a Linux host first (point 3). (Text of 136: reproduced by the probe of the design of 136, on the kernel 7.0.12 and ext4; its section 2 has the numbers and `notes.md` of 136 the program. Whether it is known upstream is still not looked up.)
```

**(i) Section 13, point 2.** The last sentence of the point. Old:

```text
The other answer, to support such a layout, is a decision for 136, 232 and 302 and needs a design of its own.
```

New:

```text
The other answer, to support such a layout, is a decision for 136, 232 and 302 and needs a design of its own. (Text of 136: answered by the person on 2026-12-30: such a layout is supported. The design is that of 136.)
```

**(j) Section 13, point 3.** The second sentence of the point. Old:

```text
A Linux machine, a virtual machine or a running container tool would do.
```

New:

```text
A Linux machine, a virtual machine or a running container tool would do. (Text of 136: run, in a container. On ext4 the folder that is opened is the folder of the link or `/`, as predicted, and on tmpfs and overlayfs the answer never came. With a link text of 91 bytes it came all the same, 5 times in 4 million calls, against the prediction. The third instance of K5 is real. 136, section 2.)
```

### 8.4 `docs/open-questions.md`

Two entries of the section `## 026-platform-open-swap-answer` state the condition: the assumption A9 (“no symbolic link on the path of a secrets file, of a source or of the data root is replaced or removed while the daemon runs”) and the entry “For the person, with 136, 232 and 302”. That section is the record of 026 and its words are not rewritten, as 026 did not rewrite the section of 135. The head of the file asks one thing of an entry that is answered: “An entry stays here after it is answered, with the answer added.” So this design, which may write that file, added five marked sentences to entries of the two sections above its own, and changed no word that stood there: the answer of the person, “**Answered by the person on 2026-12-30:** …”, to the entry “For the person, with 136, 232 and 302”; and “**Added by the design of 136:** …” to the two other entries of 026 for the person that this design settles (the report upstream, and the Linux host) and to the two entries of 135 that left a question to 136 (the owner check, and the entry that is opened for a moment). The section `## 136-config-open`, which this design adds, says in its first lines that A9 of 026 is withdrawn for a secrets file and for a source and stands for the data root, and which of the entries A7 to A12 of 135 it takes over and which it drops. These changes are made by the designer, in the commit of the design; the developer changes nothing in that file.

### 8.5 The documentation comment of `pero_platform::open_regular`

`crates/pero-platform/src/open.rs`, the third limit in the comment of `open_regular`, says “Not seen, and read from the sources of Linux” of what section 2 has seen, and ends with the condition. The file belongs to `pero-platform`, so this task does not change it: the change is a task of that crate (section 12, `027-platform-open-link-comment`), and it changes no code and no test. The old text, from “- On Linux, a symbolic link on the path” to “meets none of this.”:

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

The text that this design proposes to that task, which may word it otherwise as long as it says the same:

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

Until that task is merged the comment says less than is known and says nothing false: “not seen” was true when it was written, and the condition it ends with still keeps a caller safe.

## 9. The frozen tests

No line that another task froze under `tests/acceptance/` changes. The freeze of this task is the new folder `tests/acceptance/tests/config_open/` and nothing else.

The board line and the draft expected a rewording of two test names and six comments, because the draft opened the path first and asked nothing before, so that a correct `pero-config` would have opened a named pipe for a moment. With the look of D3 it does not, for a path that nobody changes. These are the eight places, with their lines at main b48bcf7, and each still says what is true of a correct `pero-config`:

| File | Lines | Text |
| --- | --- | --- |
| `tests/acceptance/tests/config_secrets/reading.rs` | 106 | the name `case_24_a_named_pipe_is_refused_without_being_opened` |
| the same | 107 to 108 | “Nothing opens the pipe during the whole test: not the test, and not a correct provider.” |
| the same | 115 to 117 | “a provider that opened the pipe, when it is built or in a call, would wait in `open` for a writer that never comes, and a join would wait with it” |
| `tests/acceptance/tests/config_sources/main.rs` | 39 | “Nothing ever opens a named pipe: not a test, and not a correct `pero-config`.” |
| `tests/acceptance/tests/config_sources/reading.rs` | 114 | the name `case_42_a_file_that_became_a_named_pipe_is_refused_without_being_opened` |
| the same | 126 | “Nothing opens the pipe: a read that did would wait for a writer that never comes.” |
| `tests/acceptance/tests/config_sources/support.rs` | 184 | “Nothing ever opens the pipe.” |
| the same | 331 to 332 | “a function that opened a named pipe would wait for a writer that never comes” |

One thing these cases no longer do, and it is said here so that nobody relies on it. Three of the comments explain the thread that is never joined by a read that “would wait”. Until now that was all a read without a look could do. From 136 on, a read that opened the pipe with `open_regular` would not wait: it would answer `NotAFile` as a right one does, and the frozen cases 24 of 132 and 42 of 134 would pass. So those two cases no longer hold “it is not opened” by themselves. The cases 8 and 15 of this task do (T5), and case 44 does without a thread. The comments stay true of an open that waits and are left as they are: no assertion depends on them, and a frozen file is not changed for the shade of a comment.

The lists of test names in the merged `notes.md` of 132 and of 134 stay right, because no name changes.

## 10. Files and the crate

The task owns the crate `pero-config`.

The developer changes:

| File | What |
| --- | --- |
| `crates/pero-config/Cargo.toml` | One line, `pero-platform = { workspace = true }` (W2) |
| `Cargo.lock` | One line, `"pero-platform",` in the entry of `pero-config` (W2) |
| `crates/pero-config/src/links.rs` | New, private: the walk, the look, the open, the two attempts (section 4, X1 to X11), with their unit tests |
| `crates/pero-config/src/lib.rs` | The line `mod links;` and the paragraph of the crate comment (W5) |
| `crates/pero-config/src/secrets.rs` | The private read (S1 to S7) and the comments (W5) |
| `crates/pero-config/src/sources.rs` | `WorkflowFile::read` (Y1 to Y3) and the comments (W5) |
| `crates/pero-config/src/error.rs` | The variant `ForeignOwner` (section 4) and the comments of `NotAFile`, `OpenToOthers` and `Read` (W5) |
| `tasks/132-config-secrets/spec.md`, `test-cases.md` | Section 7.1 and 7.2 |
| `tasks/133-config-access/spec.md`, `test-cases.md` | Section 7.3 and 7.4 |
| `tasks/134-config-sources/spec.md`, `test-cases.md` | Section 7.5 and 7.6 |
| `tasks/135-config-secrets-open/spec.md`, `test-cases.md` | Section 8.1 and 8.2 |
| `tasks/026-platform-open-swap-answer/spec.md` | Section 8.3 |
| `tasks/136-config-open/notes.md` | What was done |

The design leaves three things in the task folder beside the two files of the designer: `amendments.diff` (section 7), `notes.md` with the section “Design 1”, and the folder `probe/`, which is the program and the output of section 2 and is no part of the workspace: nobody builds it in the check, and nobody changes it.

The acceptance test author adds `tests/acceptance/tests/config_open/`, with `main.rs` and its modules, and a list of the tests in `notes.md`. Cargo finds the target by its folder; no manifest changes.

Nothing else is touched. In particular: nothing below `crates/pero-platform/`; `crates/pero-config/src/file.rs` and the other files of the crate that are not named above; the root `Cargo.toml`; `tests/acceptance/Cargo.toml` and `tests/acceptance/src/`; every other target under `tests/acceptance/tests/`; `clippy.toml`, `scripts/`, the CI files and `CLAUDE.md`; `tasks/135-config-secrets-open/draft-136.md`, which stays as the record it is.

## 11. Dependencies and cost

- **One new dependency of the crate, and none of the workspace:** `pero-platform`, a crate of this workspace, for `open_regular`, `OpenedFile`, `OpenError`, `EntryKind`, `LastLink` and `current_uid`. The binary links it already. Through it the dependency tree of `pero-config` names `libc` and `tokio`, which the binary holds anyway; `pero-config` uses neither.
- **The walk needs nothing:** `std::fs::read_link`, `std::fs::symlink_metadata` and `std::os::unix::ffi::OsStrExt`.
- **Time.** One read costs about 2.6 µs more than `open_regular` alone on Linux and about 10 µs more on macOS, for a path of six and of fourteen parts (M25): one `read_link` for every part of the path and of every link text, one `symlink_metadata`, the open and its question to the handle. In theory the time grows with the square of the number of parts, because the system finds the walked path anew for every question; a walked path is at most as long as the system takes a path, 4 096 bytes on Linux and 1 024 on macOS.
- **When.** A secrets file is read when a step starts and when a check asks; a workflow file when a reload finds it changed. An idle daemon reads neither, so the lightness budget is not touched: 100 workflow files that are all read at one reload cost under a millisecond more.
- **Memory and descriptors.** A read keeps nothing after it returns. While it runs it holds a few small buffers and the one descriptor of the file.

## 12. Split, and tasks elsewhere

The task fits one pull request: one private module of some 150 lines with its unit tests, two reads changed in place, one error variant, one acceptance target, and marked changes in nine documents. It is not split further. Two tasks follow from it. In the form of the board:

| Id | Part | Scope | Depends on |
| --- | --- | --- | --- |
| `137-config-scan-links` | Config and spaces | Split from 136 by its design 1: `scan_space` and `resolve_workdir` of 134 ask the system with links followed (`std::fs::metadata`, `std::fs::read_dir`), and the design of 136 measured on ext4 that both go astray while a symbolic link on the path is replaced: `metadata` named another file 20 times in 8 million calls, and a listing was that of the folder that holds the link 37 times in 4 million. They read the links with the walk of 136 (`src/links.rs`) and never ask the system to follow one, so that a scan or a lookup made while a link above a space folder, a source or an apps root is replaced answers for the old target or for the new one. Changes D9 and the statements of the scan and of the lookup of 134, and its case 68, which is a reading of the code; swap cases of its own. Until it is merged, the decision of the person of 2026-12-30 is met for the reads and not for the discovery of workflow files, and 222 keeps the rule that section 13 of 136 gives it; so best before the design of 222 | 136 |
| `027-platform-open-link-comment` | Platform | Asked for by the 136 design (its section 8.5): the third limit in the documentation comment of `open_regular` says “not seen” of what the design of 136 measured, and ends with the condition on the operator that the person withdrew for the two reads of `pero-config`. A comment only: no code, no type and no test changes, and no acceptance test (the freeze check of 021 and 023). One task of `pero-platform` at a time: it runs before or after 018, or the main session gives the text to 018 | 136 |

**136 waits for neither, and for no change of `pero-platform`.** It is built on `open_regular` as merged. So `018-platform-mode-nofollow` may start now.

For the backlog, and no task today:

- *The walk in `pero-platform`.* One crate uses it. If a second one needs it, 115 for a data root behind a link or the wrapper for a working directory, it moves into the platform crate as a function beside `open_regular`, by a task of that crate.
- *A walk by folder handles* (`openat` for every part, without following a link). It would close the first limit of section 14. Its price: a foreign call, so the platform crate, and one descriptor more for every part of a path.
- The reads of the main file and of the space files (D14), and the holes of D17.

## 13. Notes for other tasks

- **The main session.**
  1. Two rows for the board (section 12), and `018` may start.
  2. *A recommendation: do not trust the Linux cases to the pull request check alone.* The cases that look for the fault of Linux catch a faulty read only on ext4, and only by number (T6). The pull request check is one run, and it comes after the one push that a task gets. So the integration tester should run the target `config_open` on Linux before the task is published: in a container of the image `ubuntu:26.04`, as an ordinary user, with the temporary folder on the ext4 volume, ten times (case 63; `notes.md` has the command). The same holds for the frozen target `platform_open`, for which 026 had no Linux host. If no container tool runs on that day, the integration tester writes so into its report, and the pull request check is then the only run on Linux: a risk that is named, not a failed step.
  3. The freeze of this task is `tests/acceptance/tests/config_open/` alone (section 9).
  4. The points for the person are in section 15.
- **The acceptance test author.** The swap support of the target `platform_open` is a module of that target and cannot be used from another one. `config_open` has a support of its own, by the convention “The swap” of `test-cases.md`, which differs from that of 135 where the cases need it: a decoy, a swapper that waits for the reader, a witness pipe. Nothing of `tests/acceptance/src/` changes.
- **222 (the reload) and 210 (the periodic check).**
  1. A `WorkflowFileError`, of whatever kind, says that the file could not be read in this call. It never says that the workflow is gone: only a scan without the file says that (016 B39, step 4). A read that fails rejects the file and the daemon keeps the last accepted version, as 134 says (“What later tasks may rely on”, point 4). This holds for `Read` with `NotFound` too.
  2. A link on the path that is replaced by a rename during a read gives the old file or the new one (G3, G4). The reload does not repeat a read.
  3. *Until 137 is merged:* a scan made while a link above the space folder or above a source is replaced can, on Linux, list another folder or fail as `Missing` (M9, M10). So the reload command and the periodic check act on a scan that differs from the last one only when a second scan, made right after it, is `same_as` it. This is advice 8 of 134 made a rule, and for the reload command too. With it one stray scan removes no workflow. From the merge of 137 the advice stands as 134 gave it.
- **200 (the engine).**
  1. A `SecretsError` at the start of a step is handled as 132 says. The second look that a link in motion needs is inside the read (X8); the engine does not call again.
  2. `ForeignOwner` is a failure of reading a file, like `OpenToOthers` (section 4).
  3. The working directory of a step is found by `resolve_workdir`, which is exposed until 137, and entered by the wrapper with a call that lets the system follow links, which stays exposed. An apps root behind a link that is replaced is not in the words of the decision of the person; it is a point for the person (section 15).
- **220 and 221 (the preflight check and apply).** `pero-preflight` takes a `SecretsError` by reference and matches no list of variants (case 55), so the new variant needs nothing there. Its message names both user ids.
- **115 (the log read of the state store).** The condition on the operator stands for the data root (section 8.1). A data root behind a link that is replaced would need the walk, which would then move into `pero-platform` (section 12).
- **232 and 302 (install and the documentation).** The final words for the operator, in the place of the condition of 026:
  1. A secrets file belongs to the user that the daemon runs as and has the mode `0600`, or `0400`. The daemon refuses a file of another owner, also one that it could read: a daemon that runs as the user 0 needs files that belong to the user 0. It refuses a file with any permission for the group or for others.
  2. Every folder on the path of a secrets file, and for a link every folder on the path of what it leads to, must be writable only by the user of the daemon or an administrator (135; unchanged).
  3. A secrets file or a source may lie behind a symbolic link that is moved while the daemon runs, such as the `current` link of a deploy, when the link is **replaced by a rename**: the new link is made under another name and renamed over the old one. `ln -sfn` does not do that. It removes the link and makes it again, and a read that falls between the two finds nothing and says so (G6). The commands that 302 gives for it are to be tried by 302; this design ran the system call and no command.
  4. The folder that the link left may be removed at once (G4).
  5. A path is followed through at most 40 symbolic links, on both systems.
  6. What is not covered: the data root, which must not lie behind a link that is moved while the daemon runs; until 137 is merged, the discovery of workflow files; and the apps roots, until the person has answered the point of section 15.
  7. A change of the content of a secrets file needs no restart (132), so a step that starts after the link was moved gets the secrets of the new target.

## 14. Known limits

- **A folder that gives way to a link which is then replaced again, all within one read.** The walk asks every part once. A part that was a folder when it was asked is passed by the system in every later question of the same read; when a link has taken its place by then, the system follows that link, and when that link is replaced once more in that very moment, the fault of Linux can come back for that question. It takes two changes of one entry within the microseconds of one read, and the first of them cannot be a rename, because a link is not renamed over a folder: it takes an exchange call, or a moment in which nothing has the name. A deploy does neither. A walk by folder handles would close it (section 12).
- **Two replacements with a removal within one read** can give `NotFound` (M17): the second attempt meets the second removal. There is no third attempt (D5).
- **What is removed and not replaced is gone**, and a read says `NotFound` (G6). That includes the moment inside `ln -sfn`.
- **A path that crosses two links which are both replaced** may be answered with the old text of one and the new text of the other (G3).
- **The values that are checked are those of the opened file at the open.** A mode or an owner that is changed afterwards is not seen (135 H5); the owner check is what keeps another user from using that (D8).
- **A named pipe or a device that comes under the name between the look and the open is opened for a moment**, without waiting, and closed (X7). What the entry does at an open and at a close still happens then: a writer that waited for a reader of the pipe goes on (135, section 12, the first limit). It now takes a swap in a window of a microsecond; a mistake in a space file no longer does it (D3).
- **What the owner check does not see:** access lists, and the folders above the file. Who may write a folder on the path can still give the space another file of the user of the daemon (135; the note for 232 and 302).
- **A volume that hangs** holds the read, and the walk asks it more questions than one open did (135 N3).
- **Three differences from the system for a path that nobody changes** (G2): the bound of 40 links, with an error of the crate; the links of `/proc` on Linux whose text is not what the system follows; and a file whose path without links is longer than the system takes in one call, which the system reaches through links and the walk does not: the walk ends with the error of the system for a name that is too long.
- **Not covered by this task:** the scan of a space folder and the lookup of a working directory (until 137); the wrapper’s change into the working directory; the reads of the main file and of the space files; everything in the data root.
- **The walk is no guard against a user who may write a link on the path.** Such a user can name any file, a long chain, or a volume that hangs. The folders on the path are the operator’s to protect (232 and 302).

## 15. Assumptions, and what is for the person

The concept does not say what a path names while a link on it is moved, who owns a secrets file, or how many links a path may have. Each assumption is also in `docs/open-questions.md`, under `## 136-config-open`.

- A1. A look in front of the open, in the two callers (D3). It answers A1 of 135 for the callers.
- A2. The walk has its own bound of 40 links on both systems and its own error for more (D6).
- A3. `pero-config` depends on `pero-platform` (D7). A7 of 135.
- A4. The owner of a secrets file is checked (D8). A8 of 135.
- A5. A secrets file that its owner may not read is `Read` with `PermissionDenied`, also where 132 answered `OpenToOthers` (D11). A9 of 135.
- A6. No frozen test changes; the new cases are a target of their own; the manifest is held by a command (D13). A10 of 135 expected a rewording; it is dropped.
- A7. The reads of the main file and of the space files are not changed (D14). A11 of 135.
- A8. The holes in the frozen lists of 132 and the minor findings of 133 and 134 stay in the backlog (D17). A12 of 135.
- A9. One second attempt inside a read, in two cases, and never a third (D5).
- A10. “Replaced” means replaced by a rename. A link that is removed and made again is gone in between, and a read says so (G6).
- A11. The decision of the person covers a secrets file and a source. The data root keeps the condition of 026. The scan and the lookup are a task of their own (D15), and until it is merged the condition stands for them.
- A12. The Linux cases are run in a container by the integration tester, before the push, and not left to the pull request check alone (section 13).

For the person:

1. **The decision is met for the two reads by this task, and for a source as a whole only with 137.** The daemon finds workflow files by a scan, and the scan follows links through the system. Until 137 is merged a scan can go astray while the link moves; section 13 gives 222 a rule that keeps one stray scan from removing a workflow.
2. **Is an apps root behind a `current` link to be supported too?** The decision names a secrets file and a source. A deploy moves a `current` link most often above the application, which is the working directory of a step. Two places follow links there through the system: the lookup of 134, which 137 changes, and the wrapper’s change into the folder, which is a task of `pero-wrapper` that nobody has proposed. On ext4 a step that starts in the moment of the move can then fail to start, or start in a folder of the same name beside the link. Until it is answered, 232 and 302 say that an apps root must not lie behind a link that is moved while the daemon runs.
3. **The owner check** (A4; it is the point of 135 “the owner check (A8)”). Kept, as design review 1 of 135 leaned. An installation whose daemon runs as the user 0 and whose secrets files belong to another user has to change the owner.
4. **The look in front of the open** (A1; the point of 135 “an entry that is not a regular file is opened for a moment”). Taken as design review 1 of 135 leaned: in the callers. A mistake in a space file opens no pipe and no device.
5. **The defect of the kernel is reproduced and can be reported.** On the kernel 7.0.12 and ext4, a path walk that follows a symbolic link while the link is replaced by a rename continues from the folder that holds the link, or from `/`: an open, a `stat` and a listing all returned another object than the path named, without an error (M3, M6, M9, M10). It came with a link text of 91 bytes too (M4), so it is not only the short text that ext4 keeps inside the inode, as 026 read it. tmpfs and overlayfs never showed it. `tasks/136-config-open/probe/` holds the program and its output. Whether it is known upstream was not looked up.
6. **`ln -sfn` is not a rename.** A deploy tool that moves its link that way leaves a moment without the link, and a step that starts in it fails with “not found”. The daemon cannot tell that moment from a link that was removed for good.
7. **The data root keeps the condition:** no link on its path is moved while the daemon runs (115).
8. **The file sharing of the container tool opens new entries of a mounted folder.** While a container had the scratch folder of the probe mounted, a named pipe that was made there was opened by something else within 10 ms. It only matters for tests, and the two pipe cases of this task carry a witness pipe for it (T5).

## 16. Not verified

- The remedy was run as a probe, not as code of `pero-config`. The unit tests of the crate and the frozen targets were not run against it: there is no implementation. Case 45 and case 61 are where that shows first.
- Linux was one machine: the kernel 7.0.12-linuxkit on arm64 in a virtual machine, 12 processors. The runner of the pull request check is another kernel on another processor; the rates of T6 will differ there, in either direction.
- Nothing was run as the user 0.
- A link that is removed, and not replaced, was not run; neither was `ln -sfn`, nor any command for the atomic replacement.
- xfs, btrfs and network file systems were not run.
- The links of `/proc`, access lists on macOS, and a path of more than 4 096 bytes were not run.
- The times are of one machine each and of a quiet one.
- How long the target `config_open` takes on the runner was not measured. By the rates of the probe it is about five million calls on Linux; if it takes more than about a minute there, that is a finding for this design and not a reason to lower a floor in silence.
- The swap cases with a folder as the decoy were run in the probe against the bare reads, not through `EnvFileSecrets` and `WorkflowFile`.
