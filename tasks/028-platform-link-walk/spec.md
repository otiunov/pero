# 028-platform-link-walk: specification

Design iteration 1.

The board line: *the link walk of 136 moves into `pero-platform`, with its first user outside `pero-config`.* The walk of 136 and 137 is private code of `pero-config`, built on `std` alone (`crates/pero-config/src/links.rs`). It resolves a path link by link, so that a read made while a symbolic link on the path is replaced gives the old file, the new one or a named refusal, never a mix. Three things `std` could not do were left to this task by the design reviews of 136 and 137, and the board binds this design with seven rulings; section 11 answers each.

References: “136 X3” is a statement of `tasks/136-config-open/spec.md`, “137 E2” one of `tasks/137-config-scan-links/spec.md`, “018 PM3” an assumption of `docs/open-questions.md`. M1 to M17 are rows of section 2.

## 1. Scope

In scope, all of it in the crate `pero-platform`:

- Two public functions. `open_walked` resolves the symbolic links of a path itself and opens the regular file that the path names, for reading and without waiting: the walk, the look, the open and the two attempts of 136 (its X1 to X14). `walk_path` resolves the links in the same way and returns the path without links and what it names; it opens no file and no folder.
- The three things that need the platform crate. A symbolic link is opened, and one handle gives its kind, its device and file number, its owner and its text. A link is known by its device and file number, so that one link which a path reaches under two walked paths has one text. On Linux the handle is asked whether its mount has the option `nosymfollow`, and such a link is refused.
- One error type, `WalkError`, with a variant of its own for every refusal that the walk builds, the one for “the links changed during both attempts” included.
- The last three lines of the third limit in the documentation comment of `open_regular` (section 8).
- Unit tests in the crate and a new acceptance target, `platform_walk`.

Out of scope:

- **The attempt of many walks**, which the scan and the lookup of 137 need: one set of kept links over many walks, a walk below a place, a listing, and the end check. It is the second half of this board line and is split off as `033-platform-link-attempt` (section 12). Section 12 says what it must offer, and section 2 has the numbers that this design measured for it.
- **Every change outside `pero-platform`.** `pero-config` keeps its private walk until 138; the wrapper is 125; layer 2 of the preflight check is 225. Section 13 says what each of them gets and must do.
- A walk by folder handles, an open that refuses every link of a walked path (`openat2` with `RESOLVE_NO_SYMLINKS`, `O_NOFOLLOW_ANY`), and following a link on macOS that may not be read. Each was weighed and is not built (D8, D10).
- Anything of `docs/later.md`.

## 2. What was measured

One Mac with 12 processors: macOS (Darwin 27.3) on APFS, on the usual volume, which ignores case; and Linux in a container of the image `ubuntu:26.04` on the kernel 7.0.12-linuxkit, aarch64, 12 processors, as the ordinary user `pero`, on ext4 (a volume, mounted at two places), on tmpfs and on overlayfs (the file system of the container). `fs.protected_symlinks` and `fs.protected_hardlinks` were 1. Rust 1.101.0, `libc` 0.2.192.

The probe is a program of its own, kept in `tasks/028-platform-link-walk/probe/` with its outputs. It holds three ways to read one path side by side: *the system* (`std::fs::read_to_string` of the path, in which the system follows every link), *the walk of 136* as merged, and *the walk of this design*. The probe grew while the design was made, and its source in the record is its last form; `notes.md` says which output belongs to which form. A swap is one thread that replaces a link by a rename again and again while a second thread reads; every answer is counted, and an answer that the path named at no moment is *a third file*. “Not paced” means that the swapper does nothing but move the link. The prototype is the walk of this design put into a scratch copy of the workspace in the place of `crates/pero-config/src/links.rs`, so that the frozen acceptance targets of 136 and 137 run against it; `notes.md` says how each was run.

| # | What | Result |
| --- | --- | --- |
| M1 | **A handle on a symbolic link** | Linux: `open` with `O_PATH` and `O_NOFOLLOW` gives a handle that `fstat` calls a symbolic link, with its owner; `readlinkat` with that handle and an empty path gives its text. macOS: `open` with `O_SYMLINK` gives such a handle; `freadlink` gives its text. A handle on a regular file is no link by `fstat`, and the question for the text fails (Linux: “no such file”; macOS: “invalid argument”) |
| M2 | **A held link stays the link** | After the name got another link by a rename, the held handle still gave the old text on both systems; its link count was 0 |
| M3 | **File numbers that come back** | A link was replaced 20 000 times by a new link. ext4, nothing held: a later link had the number of the first link 10 000 times. ext4, the first link held open: never. tmpfs and APFS: never, held or not |
| M4 | **The flags of a mount, through the handle of a link** (Linux, `fstatvfs`) | Each mount has its own: a link on ext4 `0x1000`, on tmpfs `0x1006`, `/proc/self` `0x100e`, `/sys/class/net/lo` `0x100f`. The bit of `nosymfollow`, `0x2000`, was in none of them. `libc` 0.2.192 does not show the flags of `fstatfs` on this target; `fstatvfs` has them |
| M5 | **A mount with `nosymfollow`** | **Not measured.** The container tool refused it as an option of a tmpfs in both of its forms (`invalid tmpfs option "nosymfollow"`; `unknown option 'tmpfs-options'`), `mount` inside the container answered `permission denied` (no privileges, as the rules of the loop ask), and a user namespace was refused (`unshare: Operation not permitted`). Section 7 says how the rule is tested all the same |
| M6 | **A link of another user** (Linux, tmpfs, in a folder of the mode `1777`) | The handle gave the owner 1002 and the text, to the probe that ran as 1001 |
| M7 | **macOS, a link that may not be read** (`chmod -h 000`) | `symlink_metadata` answers; `read_link`, `open` with `O_SYMLINK` and `open` with `O_EVTONLY` and `O_SYMLINK` all fail with `PermissionDenied`; the system follows the link. So there is no handle on such a link |
| M8 | **Texts of links** | A link whose text is not UTF-8 can be made on both systems. APFS makes no entry with such a name (error 92), so the link leads nowhere there. macOS makes a link with an empty text, and every question through it answers “not found”; Linux was not tried, its manual says that it makes none |
| M9 | **Twenty-five fixed paths, nothing moved** (relative and absolute texts, `..`, `/` at the end, a link to nothing, a circle, chains of 33, 34, 40, 41 and 42 links, a path that crosses one link twice) | The walk of this design answered as the walk of 136 for 25 of 25 paths, on APFS, ext4, tmpfs and overlayfs |
| M10 | **The read of one path while one link is replaced, not paced**: a link above the file with a decoy beside it, a link as the last part, a path that crosses the link twice | This design: no third file and no refusal, in 2 000 000 reads of each layout on each of ext4, tmpfs and overlayfs, and in 400 000 reads of each layout on APFS. The system, on ext4, link above the file: 27 times the decoy in 2 000 000 reads, so the fault of Linux (026, 136 M3) is there on this kernel |
| M11 | **One link under two spellings** (APFS; the text of a link in the release folder leads back through `CUR` where the path has `cur`), not paced | Third files in 400 000 reads: the system 11 805; the walk of 136, 35 332; a walk that knows a link by device and file number and does nothing more, 352 581; a walk that asks every kept link again by its path, as design review 2 of 136 sketched, 146 and 308 in two runs. This design: 0 in 400 000 and 0 in 1 000 000, with 18 refusals (`Changed`) in the million |
| M12 | **One link under two paths of one folder** | ext4 mounted at two places: the walk of 136 gave a third file 567 271 times in 1 000 000 reads; by device and file number alone 678 428 times; this design never, and no refusal, in 2 000 000 reads not paced and 1 000 000 paced. APFS, through `/System/Volumes/Data`: the walk of 136, 47 971 in 400 000; this design, 0 in 400 000 and no refusal |
| M13 | **Two different links in one folder, one of them replaced** (the layout in which a first form of the folder rule, L4, refused 107 994 of 400 000 reads on APFS) | This design: no third file and no refusal, in 1 000 000 reads on each of ext4, tmpfs and overlayfs and 400 000 on APFS |
| M14 | **Cost of one read, nothing moved**, microseconds, with the questions to the system that the probe counted, in brackets; in each group the system, the walk of 136, this design | ext4. One link on the path: 1.2; 4.4 (9); 5.9 (13). The path crosses the link twice: 1.3; 6.0 (13); 9.6 (23). Two links in one folder: 1.5; 6.4 (14); 12.2 (30). tmpfs, the same three: 1.2, 4.0 (8), 5.4 (12); 1.3, 5.6 (12), 8.9 (22); 1.3, 6.0 (13), 11.7 (29). APFS, with a path of seven parts more: 16.1, 31.7 (16), 45.2 (19); 21.1, 33.1 (20), 66.4 (28); 25.0, 37.2 (21), 90.7 (34) |
| M15 | **The frozen targets of 136 and 137 against the prototype**, no file of them changed | macOS, APFS: `config_open` 31 passed, `config_sources` 60 passed, `config_links` 20 passed. Linux, ext4: `config_open` 31 passed, `config_links` 20 passed, `config_sources` 60 passed. Linux, tmpfs: `config_open` 31 passed, `config_links` 20 passed. On Linux every swap case passed 20 of 20 rounds |

**For the split task 033.** The prototype also holds the attempt of many walks with the end check that ruling 5 asks for: the first 40 links of an attempt are held open, and at the end the walked path of every kept link must still name the link with the device and the file number that was read. *The walk of 137* is the scan as merged, whose end check compares texts. *By number* is the same end check with nothing held open.

| # | What | Result |
| --- | --- | --- |
| M16 | **A scan while its links are replaced, not paced**: answers that are a mix of two trees, and refusals | Two links, the inner one there and back while the outer one moves. ext4, 2 000 000 scans each: the walk of 137, no mix, 975 212 refused; by number, **1 mix**, 1 152 506 refused; held, no mix, 1 821 428 refused. tmpfs, 1 000 000 each: no mix; refused 381 425, 998 658 and 998 894. APFS, 500 000 each: no mix; refused 883, 166 135 and 126 551. One link above two files, 1 000 000 each: ext4 refused 803 220 (137) and 919 181 (held); tmpfs 40 824 and 984 325; with a paced swapper nobody refused, in 500 000 scans each. One link that two workflow files reach through two mounts of ext4, 1 000 000 each: the walk of 137 gave **359 mixes** and refused 504 973; held, no mix, 998 778 refused. The mix of two links that design review 1 of 137 saw with the walk of 137 (225 in 2 000 000 on ext4) did not show in the layout of this probe |
| M17 | **Cost of one scan, nothing moved**, microseconds, with the questions in brackets | ext4, one source with two files behind one link: the walk of 137, 6.2 (13); held 7.8 (17). 100 plain files: 62.9 (111); 64.4 (115). 100 files that are all links: 450.4 (1 011); 641.8 (1 476). tmpfs: 5.9 (12) and 7.3 (16); 59.7 (110) and 62.7 (114); 446.3 (1 010) and 609.8 (1 475) |

How often the frozen swap cases of 137 refused with the prototype, beside the walk of 137, is in section 12 with the task that it concerns.

## 3. Decisions

- **D1. The walk of 136 moves as it is.** The parts of a text, the walked path, the question `read_link` for every part, the look, the open with `LastLink::Refuse`, the bound of 40 links and the two attempts are those of 136 X1 to X14, and section 5 restates them so that this specification can be read alone. Where a statement changes, the decision that changes it is named. Reason: 136, section 12 (“what moves is X1 to X14 with the look, the open and the two attempts”); the frozen targets of 136 and 137 pass against it unchanged (M15).
- **D2. Two functions, synchronous, with a text as the path.** `open_walked(&str)` and `walk_path(&str)`. A path is a `&str` because Pero works only with UTF-8 paths (`CLAUDE.md`, “Paths”), and the three callers have a text. Neither is `async`: a walk asks the file system a dozen small questions and takes microseconds on a local disk (M14), which `CLAUDE.md`, “Async runtime”, puts in place (“reading and writing small state files is done in place”), as `open_regular` is. Section 5, N4, says what a caller must know.
- **D3. The board line is split in two.** This task is the walk of one path. The attempt of many walks is `033-platform-link-attempt` (section 12). Reason: the size of one pull request (`CLAUDE.md`, “a task fits one pull request that a reviewer can read in one session”); and 125 needs only the first half.
- **D4. A link is opened, and one handle answers for it.** For every part the walk first asks `std::fs::read_link`, as 136 does, and uses only whether the entry is a link. A link is then opened without being followed, and the handle is asked what it is, with its device, its file number and its owner, for its text, and on Linux for the flags of its mount (L1). So the text that is followed, the owner that the rule of the sticky folder judges, the number by which the link is known and the mount that is asked are of one object (rulings 2 and 3; M1, M2). Rejected:
  - *Open every part, and not only the links.* Three calls for every part where 136 has one; and on macOS a handle can only be had by an open for reading, which would open every folder and every file on the way, fail on a folder that may be searched but not read, and open a named pipe or a device that a path merely passes.
  - *Read the text by the path and check afterwards that the name still holds the link of the handle.* It needs no call for the text of a handle and would hold by the premise of section 5; it was rejected because ruling 3 asks for one handle, and because it costs one question more for every link.
- **D5. One link is one device and file number, held open; and a new link in a folder of a kept link is compared with it.** A link that the attempt holds is found again by its device and file number, whatever its walked path (L3). That alone closes nothing: a path that crosses one link twice goes wrong exactly when the link is replaced between the two crossings, and then the second crossing meets a new link with a new number (M11: 352 581 third files in 400 000). So a new link is compared with every kept link that lies in the same folder: when the name of the kept link has come to hold the new link, the two are one entry, and the kept text answers (L4). The handle is what makes the number mean something: on ext4 a number that is free is given to the next link at once (M3), and while a handle is open the number is not free. Reason: ruling 2; 136, design review 2, finding 1. Rejected: *ask every kept link again by its path for every new link, whatever its folder* (the sketch of that review): it left 146 and 308 third files in 400 000 on APFS (M11), because one answer that differs cannot tell “the same entry, replaced once more” from “another entry”.
- **D6. `nosymfollow` is asked through the handle, for every link that is opened, and such a link is refused with an error of its own.** `fstatvfs` on the handle gives the flags of the mount on which the link lies, which is the mount that the kernel judges (M4). Reason: ruling 1; 136 D21 (“the walk must not give a file that the system’s own rules refuse”). Rejected: *read `/proc/self/mountinfo`*, which costs more than the read itself on a host with many mounts (136 D21). A kernel before 3.12 does not answer this question for a handle that opens nothing and fails with “bad file descriptor”; such a kernel has no `nosymfollow`, which came with 5.10, so that one answer is read as “no such option”, and every other error ends the walk (L2). So the floor of the crate stays where 018 PM3 put it, Linux 3.6. Assumption A3.
- **D7. The rule of the sticky folder (136 X13) is kept as it is, with the owner from the handle.** Where the rule applies and what it refuses does not change. It asks one question less, and the gap that 136, section 14, names between the text and the owner is gone (ruling 3).
- **D8. On macOS a link that may not be read stays refused, with its named error** (136 X14; ruling 4). There is no handle on such a link (M7), so this design can give it neither one text for the attempt, nor a number to know it by, nor an owner that belongs to its text. The one way through it is the one that 136 D20 names: let the system follow the link by opening what it leads to, and ask that handle for its path. It was not taken: it opens an entry before anybody knows what it is, a device or a named pipe included; it fails for a folder that may be searched and not read; the owner for the rule of D7 would again come from a second question; a link that the path crosses twice would be followed twice by the system, which is the mix that 136 D18 closed; and it is a branch that only macOS has and no check on Linux runs. The way out for an operator stays one command, `chmod -h a+r <link>`, and the error names the link. Assumption A5, and a point for the person, whose answer to A15 of 136 is still open.
- **D9. The read of one path gets no end check.** `open_walked` does not ask its links again when it has its file. Reason: 136 D18, which holds as written: under a link that is replaced again and again both attempts would see a change, and a read that now gives the file would refuse; the numbers of M16 show how often an end check by handle refuses when the swapper is not paced. So the second limit of 136, section 14, stays for a read of one path (section 14), and 138 may close it with the attempt of 033 if its design wants the price.
- **D10. No walk by folder handles, and no open that refuses every link.** A walk that holds a handle on every folder would close the first limit of 136, section 14 (a folder that gives way to a link). It was not built: on macOS a folder handle needs the right to read the folder, or a flag for searching that is newer than the rest; every step below a handle is a foreign call on both systems (`openat`), where this design has three; the frozen cases of 134 with folders of the modes `0o000`, `0o100` and `0o400` would need the same answers from another mechanism; and it is far more than one pull request. A second, smaller remedy for the same limit exists for the open alone: an open of the walked path that fails when any part of it is a link (`openat2` with `RESOLVE_NO_SYMLINKS` from Linux 5.6, the flag `O_NOFOLLOW_ANY` from macOS 11). It was not measured and is proposed for the backlog (section 12), because no ruling asks for it and the limit takes an exchange of a folder and a link within the microseconds of one read.
- **D11. One error enum, with a variant for every cause that the walk builds.** `WalkError`, by `CLAUDE.md`, “Errors”. A caller can tell “the links changed during both attempts” (`Changed`) from every other refusal by the variant, where 136 and 137 had a text that nobody was to match. The path as given is a `String`; the walked path of a link that an error names is a `PathBuf`, because a link text need not be UTF-8.
- **D12. A path that does not start with `/` is refused before anything is asked.** 136 gives both reads absolute paths only and walks every text from the root; a public function says so with an error instead of walking `a/b` as `/a/b`. Assumption A6.
- **D13. The text of a link is bytes, and a text that is not UTF-8 is followed** as the system follows it (136 X1). “Paths” of `CLAUDE.md` is about the paths that Pero is given and hands on; what a link holds is the operator’s. So the path that `walk_path` returns is a `Path`. Assumption A7.
- **D14. The handles of an attempt are closed when its walk ends.** After the walk nothing compares links any more (D9), so nothing is held during the look and the open, and a call returns with no descriptor but the file it hands out. At most 41 are open at one moment (N1). Each is opened through `std`, which sets close-on-exec, so a step that the daemon starts inherits none.
- **D15. The comment of `open_regular` changes in its last three lines only** (ruling 6; section 8).
- **D16. No new dependency.** `libc` is a dependency of the crate already; three calls of it are new on Linux and one on macOS (section 6).
- **D17. For 033: an attempt holds its first 40 links open and keeps the bound of 10 000 kept links** (ruling 5; section 12). It is decided here because the ruling binds this design, and it is measured here (M15, M16); the design of 033 may change it with reasons.

## 4. Interface

New, in `crates/pero-platform/src/walk.rs`, public at the crate root:

```rust
/// Opens the regular file that `path` names, for reading and without waiting. The symbolic
/// links of the path are read here, each through a handle on the link, and the system is
/// never asked to follow one.
pub fn open_walked(path: &str) -> Result<OpenedFile, WalkError>;

/// Resolves the symbolic links of `path` in the same way and says what the path names. It
/// opens no file and no folder.
pub fn walk_path(path: &str) -> Result<WalkedPath, WalkError>;

/// A path without a symbolic link, and what the system said about the entry there when the
/// walk had reached it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkedPath { /* private fields */ }

impl WalkedPath {
    /// The walked path: it starts with `/`, and no part of it was a symbolic link when the
    /// walk asked. It need not be UTF-8, because the text of a link need not be.
    pub fn path(&self) -> &std::path::Path;
    /// The same path, owned.
    pub fn into_path(self) -> std::path::PathBuf;
    /// What the path names: `None` for a regular file, and never `Some(EntryKind::Link)`.
    pub fn kind(&self) -> Option<EntryKind>;
    /// Whether the path names a regular file.
    pub fn is_file(&self) -> bool;
    /// Whether the path names a folder.
    pub fn is_folder(&self) -> bool;
    /// The twelve permission bits of the entry, from the one question of the look.
    pub fn mode(&self) -> u32;
    /// The user id of the owner of the entry, from the same answer.
    pub fn owner(&self) -> u32;
    /// The number of link texts that the walk read or used again on the way.
    pub fn links(&self) -> usize;
}

/// Why a walk gave nothing.
#[derive(Debug, thiserror::Error)]
pub enum WalkError {
    /// The path does not start with `/`. Nothing was asked.
    #[error("the path {path} does not start with /")]
    NotAbsolute { path: String },
    /// A question to the system or the open failed.
    #[error("cannot walk the path {path}")]
    Io { path: String, #[source] source: std::io::Error },
    /// The walk read or used again more than 40 link texts.
    #[error("more than 40 symbolic links on the path {path}")]
    TooManyLinks { path: String },
    /// The path ends in a link of another user, in a folder that every user may write.
    #[error(
        "the symbolic link {} on the path {path} is not followed: it belongs to the user with the id {owner}, and every user may write the folder that holds it",
        link.display()
    )]
    ForeignLink { path: String, link: std::path::PathBuf, owner: u32 },
    /// A link that the user of the process may not read. Only macOS has one.
    #[error(
        "the symbolic link {} on the path {path} may not be read by the user of the process",
        link.display()
    )]
    UnreadableLink { path: String, link: std::path::PathBuf },
    /// A link on a mount with the option `nosymfollow`. Only Linux has one.
    #[error(
        "the symbolic link {} on the path {path} is not followed: it lies on a mount with the option nosymfollow",
        link.display()
    )]
    NoFollowMount { path: String, link: std::path::PathBuf },
    /// The links of the path changed during each of the two attempts.
    #[error("the symbolic links on the path {path} changed during each of the two attempts to walk it")]
    Changed { path: String },
    /// The path names something that is not a regular file. Only `open_walked` answers it.
    #[error("{path} is {kind}, not a regular file")]
    NotRegular { path: String, kind: EntryKind },
}
```

`OpenedFile` and `EntryKind` are the types of `src/open.rs`, unchanged. `WalkError` is not `#[non_exhaustive]`. Its largest variant holds two paths and a number, so it stays below the bound of the lint `result_large_err`. `WalkedPath`, `WalkError` and `OpenedFile` are `Send`. No other public item is added, and none changes.

Private, and named here only so that the statements can speak of it. The developer may shape it otherwise, as long as section 5 holds and the unit tests of `test-cases.md` have what they call:

```rust
// crates/pero-platform/src/sys/mod.rs

/// A symbolic link that is held open, and what its handle said. Dropping it closes the handle.
pub(crate) struct HeldLink { /* the handle; device, number, owner; text; no_follow_mount */ }

/// Opens the entry at `path` itself and asks the handle. `Ok(None)`: the handle is no
/// symbolic link.
pub(crate) fn hold_link(path: &std::path::Path) -> std::io::Result<Option<HeldLink>>;
```

and, in `src/walk.rs`, the things that the unit tests need of the shape:

- The walk takes its questions to the system through one private trait: the text question (`std::fs::read_link`), the question about an entry (`std::fs::symlink_metadata`, with the kind, the mode, the owner, the device and the file number), the hold of a link (`hold_link`), and the user of the process (`current_uid`). The crate has one implementation that asks the system. A unit test puts its own in its place, to count the questions, to change the tree between two questions, and to give answers that an ordinary user cannot stage: a link of another user, a mount with `nosymfollow`, a link that may not be read on Linux, a number that two walked paths share.
- The walk, the look and the open are three functions, and the walk and the look contain no open of a file (136, section 4).
- Whether a link is followed in a sticky folder is a function of four values that asks nothing, and whether a link is at the last part is a function of the parts still to go (136, section 4).
- What decides about a second attempt is a function of the results of the attempts that asks nothing, so that a test can drive it with built results (136, case 41).

## 5. Behaviour

Words. A *text* is the path that a call was given, or the text of a symbolic link, taken as bytes. An *entry* is what a walked path with one part added names. A *record* is what an attempt keeps of one link: its device and file number, its owner, its text, the open handle, the walked path of the folder that holds it, and its name there. An attempt ends *out of date* when it saw the path change in a way that it cannot answer for. `me` is `pero_platform::current_uid()`.

### The walk

- W1. *The parts of a text* (136 X1) are what stands between its `/` characters, without the empty parts and without the parts `.`. A text that ends with `/`, or whose last part is `.`, has one part `.` as its last part, *the folder mark*. So `/a//b/./c` has the parts `a`, `b`, `c`; `/a/b/` and `/a/b/.` have `a`, `b` and the folder mark; `/` has the folder mark alone.
- W2. The walk keeps a *walked path*, which starts as `/`, the parts that are still to go, which start as the parts of the path, and a count of links, which starts at 0 (136 X2). It takes the parts in their order until none is left.
- W3. A part that is neither `..` nor the folder mark names an entry (136 X3). When the attempt has a record under the bytes of the walked path of that entry, the record answers and the system is not asked: L6 follows. Otherwise the entry is asked with `std::fs::read_link`:
  - An error of the kind `InvalidInput`: the entry is there and is no link. The part is added to the walked path. (`std` gives the same kind for a path with a NUL byte without asking the system; such a path is walked to its end, and the look fails with that kind.)
  - A text: the entry is a link. The text of this answer is not used. The link is held (L1).
  - An error of the kind `PermissionDenied`: L8.
  - Any other error ends the walk with that error.
- W4. The part `..` and the folder mark (136 X4): when the walked path is `/`, nothing is asked and nothing changes. Otherwise `std::fs::read_link` is asked for the walked path followed by `/.`; an error of any kind but `InvalidInput` ends the walk with that error. Then, for `..`, the last part of the walked path is taken away.
- W5. The walk asks the system in three ways and in no other: `std::fs::read_link` (W3, W4), `std::fs::symlink_metadata` (L4, L6, L8) and the hold of a link (L1). Every question names a walked path, in which no part was a link when it was asked, and at most one part more, and none follows a link at its last part. So the system is never asked to follow a link that the walk found.

### A link

- L1. *The hold.* The entry is opened itself, without following a link at its last part and without waiting (section 6), and the handle is asked three things: what it is, with its device, its file number and its owner; its text; and, on Linux, the flags of its mount. The answers are those of one opened object.
  - The open fails with `PermissionDenied`: L8.
  - The open or a question fails in another way: the walk ends with that error.
  - The handle is no symbolic link: another entry took the name after `read_link` answered. The handle is closed, and the attempt is out of date.
- L2. *A mount with `nosymfollow`.* When the flags have the bit `0x2000`, the walk ends with `WalkError::NoFollowMount`, with the walked path of the entry as `link`. This is decided for every hold, before L3 and L4, so a link that is reached through a second mount is judged by that mount. On Linux an error “bad file descriptor” of the question for the flags is read as “no such option” (D6); every other error of it ends the walk. macOS has no such option, and the question is not asked there.
- L3. *One link, by device and file number.* When the attempt holds a record with the device and the file number of the handle, the entry is that link under another walked path: the record is the answer, it is kept under the bytes of this walked path too, and the new handle is closed.
- L4. *The folder rule.* It applies when L3 found no record and the attempt holds at least one. The folder of the entry, which is the walked path, is asked with `std::fs::symlink_metadata` for its device and file number. Then every held record `R` is taken in the order in which the records were made. The folder of `R` is asked in the same way, once for each record in an attempt. When the two folders differ, `R` is another entry, and nothing more is asked about it. When they are one folder:
  1. `R` has the name of the entry, byte for byte: one entry, and `R` is the answer.
  2. Otherwise the walked path of `R` is asked with `std::fs::symlink_metadata`. It names the link of the new handle, by device and file number: one entry under two names, and `R` is the answer. It names the link of `R`: two entries; the next record is taken.
  3. It names something else, or the question fails: the entry itself is asked with `std::fs::symlink_metadata`. It names the link of the new handle: two entries; the next record is taken. Anything else: the attempt cannot tell and is out of date.

  An error of a question about a folder ends the walk with that error. A record that is the answer is kept under the bytes of this walked path too, and the new handle is closed.
- L5. *A new record.* When neither L3 nor L4 gave a record, the link is new to the attempt: a record is made with what the handle said, the handle stays open in it, and it is kept under the bytes of the walked path of the entry.
- L6. *At the last part* (136 X13). A link is at the last part when no part is still to go behind it but folder marks; that holds for the last part of the path as given, and again for the last part of the text of a link that was itself at the last part. For such a link, whether its record is new or was kept, the folder that holds it, which is the walked path, is asked with `std::fs::symlink_metadata`; an error ends the walk with that error. When the mode of the folder has both the sticky bit `0o1000` and the write bit for others `0o002`, and the owner in the record is neither `me` nor the owner of the folder, the walk ends with `WalkError::ForeignLink`, with the walked path of the entry as `link` and the owner in the record as `owner`. The link itself is not asked again. For a link that is not at the last part nothing is asked.
- L7. *The text is followed* (136 X3, X9). The count goes up by 1, for a record that is new and for one that is used again; when it passes 40, the walk ends with `WalkError::TooManyLinks`. An empty text ends the walk with an error of the kind `NotFound`. A text that starts with `/` sets the walked path back to `/`; any other text leaves it as it was before this part. The parts of the text are put in front of the parts that are still to go.
- L8. *A link that may not be read* (136 X14). When `read_link` of W3 or the open of L1 fails with `PermissionDenied`, the entry is asked with `std::fs::symlink_metadata`. When that answers and the entry is a link, the walk ends with `WalkError::UnreadableLink`, with the walked path of the entry as `link`. Otherwise: after `read_link`, the walk ends with the error of `read_link` (a folder of the walked path may not be searched); after the open, the attempt is out of date when the question answered, because the entry is no link any more, and the walk ends with the error of the open when it failed. Only macOS has a link that may not be read.
- L9. *One text for one link* (136 X12). Within one attempt every question about one link has one answer: the text and the owner of its record, however often and under whatever walked path the walk comes to it. What an attempt keeps ends with the attempt: a second attempt starts with no record.

### The attempts

- A1. *The look* (136 X6). The walked path is asked once with `std::fs::symlink_metadata`. An error ends the attempt with that error. A symbolic link ends it out of date. For `open_walked`, a regular file goes on to A2, and anything else ends the attempt as “not regular” with its kind; nothing is opened then. For `walk_path`, anything that is no link is the answer (P1).
- A2. *The open* (136 X7), in `open_walked` only: `open_regular(walked, LastLink::Refuse)`. `Ok` is the file of the attempt. `OpenError::NotRegular` with `EntryKind::Link` ends the attempt out of date; with any other kind it ends it as “not regular” with that kind. `OpenError::Io` ends the attempt with its `source`.
- A3. *Two attempts, never a third* (136 X8). A call makes one attempt, and a second one, from the path as given and with no record, in exactly two cases: the first ended out of date (L1, L4, L8, A1, A2); or it ended with an error of the kind `NotFound` when its count of links was at least 1. The result of the second attempt is the result of the call. A second attempt that ends out of date is `WalkError::Changed`.
- A4. `TooManyLinks`, `ForeignLink`, `UnreadableLink` and `NoFollowMount` end the call when they end an attempt: A3 gives them no second attempt (136 X9).
- A5. *Errors.* An error of a question or of the open is `WalkError::Io` with it as the `source`, unchanged. “Not regular” is `WalkError::NotRegular` with the kind, which is never `EntryKind::Link`. `path` in every error is the text as the call was given it, byte for byte. A text that does not start with `/`, the empty text included, is `WalkError::NotAbsolute`, and nothing is asked. The messages are those of section 4.
- A6. *Handles.* When the walk of an attempt has ended, by its last part or by an error, every handle on a link is closed, before the look, before the open and before a second attempt starts (D14).

### The two functions

- O1. `open_walked`: an attempt is the walk (W, L), the look (A1) and the open (A2). `Ok` is the `OpenedFile` of A2: its mode, owner, size and bytes are those of the one file that was opened (135 C1).
- P1. `walk_path`: an attempt is the walk and the look. `Ok` is a `WalkedPath` with the walked path, with the kind, the mode `& 0o7777` and the owner of the one answer of the look, and with the count of links. These three values are an answer about a path at one moment, not about a handle: they say what was there when the walk arrived.
- P2. `WalkedPath::path()` starts with `/`, has no empty part, no part `.` and no part `..`, and ends with `/` only when it is `/`. A folder mark of the given path is not in it; W4 has checked what it asks.
- P3. `walk_path` opens nothing but links (L1). It never reports an entry as a link: a link at the look is out of date (A1).

### What holds when the path changes during a call

The premise of every statement here, as 136 G3 has it and one clause more: a link is replaced by a rename of a newly made link over its name (136, section 13, item 3), and **a link that was replaced is not put back under a name on the path**: links are not exchanged, a link has no second hard link, and a link is not moved from one name to another. And no folder on a walked path is replaced by another entry during the call, which 136 has as its first limit. Section 14 says what follows where that does not hold.

- H1. *One file.* What `open_walked` hands out is one opened file with its own values, whatever is done to the path during the call (136 G1).
- H2. *One link that is replaced, under one walked path* (136 G3). A call answers for the target that the link had before the rename or for the one it has after it: it gives the file there, whole, or the refusal that the same call gives for that target when nothing moves. It never answers for a file that the path named at no moment. This holds for a link at the last part and for a link above, for a path that crosses the link once or many times, and for a link that is replaced many times during the call (M10).
- H3. *One link that the path reaches under two walked paths or more*: two spellings on a volume that ignores case or the form of a name, a file system that is mounted at two places, the second path of the data volume of macOS. H2 holds, with one answer more: `WalkError::Changed`, when the link was replaced at least twice during each of the two attempts. One replacement during a call never gives it, and neither does a swapper that moves at most once during a call (M11, M12). This closes the third limit of 136, section 14, for a read of one path.
- H4. *The link that is judged is the link that is followed.* The owner that L6 compares and the text that L7 follows are of one handle. Nobody can pass the rule of the sticky folder with a link of their own by putting another link under the name between two questions (136, section 14, “the rule of X13 asks two questions”).
- H5. *A link on a mount with `nosymfollow` is never followed.* The flags are those of the mount of the very link whose text would be followed.
- H6. *An old target that is removed* (136 G4). When a link is replaced by a rename and its old target is removed or moved away afterwards, a call that was on its way to the old target finds nothing there and walks again (A3); it then answers for the new target. One such replacement during a call never gives `NotFound`. Two of them during one call can.
- H7. *An entry that is itself replaced by a rename*, by a file, a link, a named pipe or anything else (136 G5): the call answers for one of the two entries, or with `Changed` when a link took the place during both attempts, or with the `Io` that `open_regular` gives when a link stood under the name at the open and a regular file again at its one question afterwards. No change of the path makes a call wait for another process.
- H8. *`walk_path` answers for a moment.* Its path leads to the entry in the old target or in the new one, by H2 and H3, and never to an entry of the folder that holds the link. What the returned path names later is the caller’s to deal with (section 13, 125).
- H9. Section 14 has what is not promised.

### A path that nobody changes

- G1. A call gives what the system itself gives for the path: `open_walked` the file that an open of the system opens, `walk_path` the place that the system resolves the path to; and where the system refuses the path, the call refuses it with an `Io` of the same kind. These are the differences, all of them:
  1. More than 40 links: `TooManyLinks`, on both systems (136 G2, 1).
  2. 33 to 40 links on macOS: read, where the system refuses (136 G2, 2).
  3. A path that ends in a link of another user in a folder that every user may write and that has the sticky bit, when the link does not belong to the owner of the folder: `ForeignLink`. Linux refuses it too while `fs.protected_symlinks` is 1; macOS reads it (136 G2, 3, with its corner for a text that ends with `/.`).
  4. On macOS a link that the user may not read: `UnreadableLink`, where the system follows it (136 G2, 4).
  5. On Linux a link on a mount with `nosymfollow`: `NoFollowMount`, where the system refuses with its own error for too many links. Both refuse; the fifth difference of 136 G2, by which the walk gave a file that the system refuses, is gone.
  6. A link whose text is not what the system follows, which are the links of `/proc` that stand for an open file or a folder of a process: the text is followed (136 G2, 6).
  7. A file whose path without links is longer than the system takes in one call (136 G2, 7).
  8. A folder that may not be searched, named with a `/` at its end: `Io` with `PermissionDenied`, by W4 (136 G2, 8).
  9. A path that does not start with `/`: `NotAbsolute`, where the system resolves it from the current directory (D12).
  10. A process that has no descriptor left: a path with a link fails with the error of the system for that, where the system’s own walk needs none for a link.

### Bounds, and what a caller must know

- N1. *Descriptors.* During an attempt at most 41 descriptors are open for links: the walk ends when its count passes 40 (L7), every record was counted when it was made, so at most 40 records are held when a link is opened, and the handle that is being asked is the forty-first; it becomes a record or is closed. They are open for the time of one walk (A6). When a call returns it holds no descriptor but the file inside the `OpenedFile` that it returns. Every descriptor is opened through `std`, which sets close-on-exec.
- N2. *Bounds.* A walk follows at most 40 links (L7), a call makes at most two attempts (A3), and the memory of a call is its records: at most 41, each with one link text and one walked path.
- N3. *Nothing waits, and nothing is kept.* Nothing in a call waits for another process, creates, changes, removes or locks anything, reads the clock, the environment or the current directory, or keeps anything after the call returns: there is no cache between calls. Of the process it reads the effective user id, and only in L6 for a link at the last part in such a folder (136 X11).
- N4. *The calls block.* They take the time of the file system: about one question for every part of the path and four more for every link (M14), 6 to 12 microseconds for a path with one or two links on ext4 and tmpfs, and 45 to 91 on APFS. On a volume that hangs, a call hangs with it, and it asks more questions than one open (135 N3). A call may be made on the thread of the daemon, as `open_regular` may. A caller that walks many paths in one go, or a path on a volume that may hang, decides for itself whether that goes to `tokio::task::spawn_blocking`; the three types are `Send`, so it can.
- N5. *A refusal names its reason.* `Changed` says that the links moved during both attempts, and nothing else says it. A caller that wants to try again later can tell it from a path that is refused for good.

### Workspace

- K1. `src/walk.rs` holds none of the texts `unsafe`, `target_os` and `libc::`. Every foreign call and every choice by system of this task is in `src/sys/` (the frozen cases 77 of `platform` and 26 of `platform_open`).
- K2. The manifest of the crate does not change, and no manifest of the workspace does (the frozen case 76 of `platform`).
- K3. `src/lib.rs` gets the line `mod walk;`, the public items of section 4 in a `pub use`, and their names in the sentence of the crate comment that lists what the crate offers.
- K4. `open_regular`, `OpenedFile`, `LastLink`, `EntryKind` and `OpenError` do not change, except the three lines of section 8.
- K5. No file outside `crates/pero-platform/` and `tests/acceptance/tests/platform_walk/` changes. `pero-config`, `pero-wrapper` and `pero-preflight` are as they were.

## 6. The calls to the system

Everything of this section is in `src/sys/`: the choice by system in `linux.rs` and `macos.rs`, behind one function of `mod.rs` that the rest of the crate sees (section 4). Both systems give the same value, so `src/walk.rs` has one path through it and is compiled and tested whole on both.

| What | Linux | macOS | `unsafe` |
| --- | --- | --- | --- |
| Open the link itself | `open` with `O_PATH` and `O_NOFOLLOW`, through `std::fs::OpenOptions` with `custom_flags`, as `set_socket_mode` does. The handle opens nothing: no permission of the entry is needed, and a named pipe or a device that took the name is not opened | `open` for reading with `O_SYMLINK`, `O_NONBLOCK` and `O_NOCTTY`, through `std::fs::OpenOptions` with `custom_flags`. It needs the read permission of the link (M7) | None |
| Kind, device, file number, owner | `File::metadata` of the handle | The same | None |
| The text | `libc::readlinkat` with the handle and an empty path | `libc::freadlink` with the handle | One block on each system |
| The flags of the mount | `libc::fstatvfs` with the handle; the bit `0x2000` of `f_flag`, which the headers of Linux call `ST_NOSYMFOLLOW` and `libc` 0.2.192 does not name, so the crate names it with a comment that says where it is from | Not asked | One block for the call, and one to read what it filled, as the lookups of `sys/mod.rs` do |

**What makes each foreign call sound.** The three conditions at the top of `src/sys/mod.rs` hold for the three calls, and each block has its `// SAFETY:` comment that says so for its call:

- `readlinkat` and `freadlink` are given a descriptor that the function holds open in a `File` for the whole call, a pointer into a local buffer of bytes that was filled with zeros, and the length of that buffer. `readlinkat` also gets a pointer to an empty C string that is a constant. The system writes at most the length it was given; the code reads the buffer as a slice up to the number that the call returned, which is checked to be no more than the length.
- `fstatvfs` is given the same kind of descriptor and a pointer to a local structure that was filled with zeros. The structure holds only integers, so the zeros are a valid value, and it is read only after the call returned 0.
- No pointer is kept after the function returns, and each call may be made from any thread.

**The text of any length.** The buffer starts at 1 024 bytes. When the answer fills it, the call is made again with a buffer of twice the size, up to 1 MiB; an answer that fills that too ends the walk with an error of the kind `InvalidData`. No file system of either system keeps a text that long.

**Where a system lacks a call.**

- *Linux before 3.6:* outside the floor of the crate (018 PM3). The handle is from 2.6.39, its `fstat` from 3.6, the text through the handle from 2.6.39.
- *Linux before 3.12:* the question for the flags of a handle that opens nothing fails with “bad file descriptor”. It is read as “no such option” (L2, D6): the option exists from 5.10. Read from the history of the kernel, not run.
- *Linux before 5.10:* the bit is never set, and no link is refused by L2.
- *A file system that does not answer the question for its flags:* the error ends the walk, so a path with a link on it is refused. None was met.
- *macOS before 13:* `freadlink` does not exist. A binary that names it does not start there: the loader finds no such name. Read from how such a name is bound, not run. Assumption A4.
- *A file system that gives one number to two files that are both there,* as some network and FUSE file systems may: L3 would take two links for one. Not run; section 14.

## 7. How it is tested

- T1. A test works in a new temporary folder, without a clock, without a runtime that waits and without the network. It never sleeps, reads the time or asserts how long something took. It waits only with `pero_acceptance::wait_for`, whose watchdog only ends a failing test.
- T2. Both systems run every case, and the acceptance crate has no `cfg(target_os)` and no `unsafe`. What depends on the system is asked of `pero_platform::Platform::current()`: the number of rounds of a swap case, and which of two expectations a case has where the systems differ.
- T3. *A case that cannot show its behaviour where it runs says so and proves nothing.* It writes one line directly to standard error, `platform_walk: case N did not run: <reason>`, and returns; it never passes by counting nothing, and it never reports a result. The reasons are fixed by `test-cases.md`: a volume that tells case apart (case 23); no second path to the temporary folder (case 24); no mount with `nosymfollow` that the test can write (case 14); a system that has no link that may not be read (case 9), or that makes no link with an empty text (case 11); no folder with links of another user (case 13). A case that depends on who runs it says what it did not check for the user id 0, in the form of 136 and 137.
- T4. *A swap case* is rounds, counted answers, a bound of zero for an answer that is not allowed, and a watchdog, in the form that 137 settled (`tasks/137-config-scan-links/test-cases.md`, “The swap”); `test-cases.md` of this task has it in full. A round ends only when the reader has made its floor of calls, the swapper its floor of moves, and the reader has seen the first and the second allowed answer at least once each. Every answer is decided at once. **A failure that names an answer is never flaky and is never run again.** The swap cases take turns.
- T5. *What the swap cases allow.* The cases 20 to 22, 25 and 28 allow two answers and no refusal, also with a swapper that is not paced: the read of one path has no end check (D9), and no refusal came in 22 600 000 such reads (M10, M13). The cases 23 and 24 allow `Changed` as a third answer (H3; 18 in 1 000 000 on APFS). The cases 26 and 27 have a paced swapper and allow two answers.
- T6. *Where each rule is held for certain, and where by number.* A unit test holds each rule on both systems, through the private trait of section 4, with a tree that the test changes between two questions or with an answer that it builds. A swap case catches a fault by number:

  | A fault | Caught by | How often it showed |
  | --- | --- | --- |
  | A walk that lets the system follow a link (`open_regular` with `Follow`, `std::fs::canonicalize`) | Case 20 and case 28, on ext4 only; case 3 on macOS, by the bound of the system | 27 decoys in 2 000 000 reads on ext4 (M10); never on tmpfs, overlayfs and APFS |
  | No kept text: every crossing asks the link again | Case 22, on every file system; unit case 42 | 74 207 in 4 000 000 on ext4 and almost every second read on tmpfs (136 M27) |
  | A link known by its walked path only (the walk of 136) | Case 23 where the volume ignores case, case 24 where the folder has a second path; unit cases 43 and 44 | 35 332 in 400 000 (M11); 567 271 in 1 000 000 and 47 971 in 400 000 (M12) |
  | A link known by its number, without the folder rule | The same cases | 352 581 in 400 000 (M11); 678 428 in 1 000 000 (M12) |
  | A folder rule that refuses two different links of one folder | Case 25; unit case 44 | 107 994 refusals in 400 000 (M13) |
  | No second attempt when the target is gone | Case 27; unit case 50 | Every round of that case (136 M16) |
  | The owner of a link from a second question | Unit case 46, by the count of its questions; case 13 where it runs | Not staged as a swap: it needs a second user |
  | `nosymfollow` not asked | Unit case 45; case 14 where a mount is found; the pull request check, once the step of section 12 is there | Not measured (M5) |
- T7. *`nosymfollow` without the user 0.* Three things hold it. Unit case 45 gives the walk a hold whose flag is set, and checks the refusal, its error, that nothing is followed and that no second attempt is made. Unit case 54 runs on the real system: on Linux the flags that the handle of a real link gives are compared with the options of its mount in `/proc/self/mountinfo`, so the call is seen to ask the right mount, and the value of the bit is a reading (case 62). And acceptance case 14 runs wherever `/proc/self/mountinfo` shows a mount with the option that the test can write: it makes its folder there and expects the refusal. No such mount exists on the Mac, in a container without privileges (M5), or on the runner of the pull request check as it is today, so there case 14 writes its line of T3. Section 12 asks the main session for one step of the check workflow that makes the mount. Until it is there, the verdict on this rule rests on the two unit cases and the reading, and no real mount has been seen to refuse; section 16 says so.
- T8. The unit tests of the crate run with `cargo test -p pero-platform`. The compiler sees `src/sys/linux.rs` on a Mac only through the lint for the other system (case 71, as 018 has it), and the pull request check builds and runs it.

## 8. The documentation comment of `open_regular`

136, section 13, handed the new text of the third limit to the next task of `pero-platform` that was published after it. That was 018 (018 PM10): the text stands in `src/open.rs`, and its first ten lines are held by the frozen case 25 of the target `platform_mode`. What is left of the note is its last sentence, which sends a caller to `std::fs::read_link` and to the reads of `pero-config`. With this task the crate has the function that the sentence describes, so the three lines that follow the ten frozen ones change, and nothing else of the comment does.

Old, the last three lines of the comment:

```text
///   by a rename. A caller that must read through a link that is replaced reads every link
///   itself, with `std::fs::read_link`, and calls with a path that holds none and with
///   [`LastLink::Refuse`], as the reads of `pero-config` do.
```

New:

```text
///   by a rename. A caller that must read through a link that is replaced calls
///   [`open_walked`](crate::open_walked), which reads every link itself and gives the system
///   a path that holds none.
```

It is true from the day this task is merged, whoever calls the function. The ten lines above it do not change, so the frozen case 25 of `platform_mode` stays green; the new lines hold none of the texts that the frozen case 26 of `platform_open` forbids in `src/open.rs`.

## 9. Files and the crate

The task owns `pero-platform`. It may touch:

- `crates/pero-platform/src/walk.rs`, new: the two functions, `WalkedPath`, `WalkError`, the private trait of the questions, and the unit tests of the walk.
- `crates/pero-platform/src/sys/mod.rs`, `src/sys/linux.rs`, `src/sys/macos.rs`: the hold of a link and its three calls, with their unit tests.
- `crates/pero-platform/src/lib.rs`: K3.
- `crates/pero-platform/src/open.rs`: the three lines of section 8, and nothing else.
- `tests/acceptance/tests/platform_walk/`, new, written by the acceptance test author: `main.rs` and its modules. The folder is a test target by its place; no manifest changes.
- `tasks/028-platform-link-walk/` and the section of this task in `docs/open-questions.md`.

By the prototype the walk is about 450 lines and the part in `src/sys/` about 120, tests not counted.

It touches nothing else. What other crates need is in sections 12 and 13, as tasks.

## 10. Dependencies, `unsafe` and cost

- **No new dependency**, of the crate or of the workspace (D16). `libc` gives `readlinkat`, `fstatvfs` and `freadlink`; `std` gives everything else.
- **`unsafe`:** three blocks on Linux and one on macOS, all in `src/sys/`, each one foreign call or the read of what one call filled (section 6).
- **Questions.** A part that is no link costs one question, as in 136. A link costs four more than in 136 on Linux and three more on macOS: the open, the question to the handle, the text, and on Linux the flags; the close is a fifth call. The rule of the sticky folder costs one question less. The folder rule (L4) asks nothing for the first link of an attempt; for a later link it asks about its folder, once about the folder of every held link, and one or two questions for every held link of the same folder.
- **Time, nothing moved** (M14). A read through one link takes 5.9 microseconds on ext4 where the walk of 136 takes 4.4 and the system 1.2; with two links in one folder 12.2 where the walk of 136 takes 6.4. On APFS, where every question costs more, the same two reads take 45.2 microseconds against 31.7, and 90.7 against 37.2. A step that starts reads one secrets file; a reload reads every workflow file once. An idle daemon makes no call. The lightness budget is not touched.
- **Descriptors.** At most 41 for the time of one walk, and none between calls (N1).
- **Memory.** At most 41 records for the time of an attempt (N2). Nothing is kept afterwards.

## 11. The seven rulings

1. **`nosymfollow` is honoured.** L2, H5, D6: every link that is opened is asked for the flags of its mount, through its handle, and a link on such a mount is refused with `NoFollowMount`. The fifth difference of 136 G2 is gone (G1, 5). What is not measured: a real mount (M5; T7; section 16).
2. **One link is known by its device and file number, and the third limit of 136, section 14, goes** for a read of one path. L3 and L4, H3, D5; measured in M11 and M12: where the walk of 136 gave a third file in up to 57 of 100 reads, this design gave none in 4 800 000. The number alone was measured too and does not close it; the folder rule does, and the handle is what keeps a number from coming back on ext4 (M3).
3. **The text and the owner of a link come from one handle.** L1, L6, H4, D4, D7; M1, M6. The gap of 136, section 14, between the two questions of X13 is closed.
4. **A link on macOS that may not be read is not followed.** D8: it stays the named refusal of 136 X14, now `UnreadableLink`. There is no handle on such a link (M7), and the one way through it gives up rulings 2 and 3 for that link. A point for the person.
5. **Comparing the link held open, and the bound.** For a read of one path every link is held (L5, N1). For the attempt of many walks, which is 033: the end check asks the walked path of every kept link for its device and file number and compares them with the record, and the bound of 10 000 stays a bound on kept links, of which the first 40 are held open (D17; section 12 has the numbers, what it costs, and what is left). How 138 keeps 137 E2, E4, L2 and E6 held for certain once its hook is gone is in section 13.
6. **The comment of `open_regular`.** 018 took the text of 136, section 8.5. What was left is one sentence, and section 8 changes it.
7. **The published limit of 137.** Section 12, “Who closes what”, says it exactly. In short: this task builds the handle and the number that both remedies stand on, and closes “one link under two spellings” for a read of one path, inside its own function. The limit as the person accepted it is about a scan, and for a scan it is closed by the end check of 033 once 138 has put the scan onto it. So three tasks close it, 028, 033 and 138, where the board says two; nothing of it is closed in the daemon before 138 is merged.

## 12. Split, and tasks elsewhere

**This task is the first of two.** By the prototype the walk of one path with its unit tests and its acceptance target is one pull request that a reviewer reads in one session. The attempt of many walks is as much again: its own type, its end check, a listing, the walk below a place, the bound, about fifteen unit cases and the swap cases of a scan. In the form of the board:

| Id | Part | Scope | Depends on | Who waits for it |
| --- | --- | --- | --- | --- |
| `033-platform-link-attempt` | Platform | New; the second half of the board line of 028. A public type of `pero-platform` for one attempt of many walks, with what 137, section 11, lists (“What 028 must offer, so that 138 is a swap”): one set of records over all walks of the attempt; a walk of an absolute text; a walk below a place that was reached, which carries the count of links (137 P2); the question about one entry of a folder, which costs one call for an entry that is no link (137 P6); the look at a place; the listing of the folder at a place; whether a folder may be entered (137 P8); the end check; and a bound on the records that the caller gives. It is built on the hold of a link, on L1 to L3 and L5 to L8, and on the private trait of 028; whether it applies the folder rule, L4, as well is for its design (below). Its end check compares every kept link with what its walked path names at the end, by device and file number (ruling 5). Its values are plain: every answer that the attempt gives can be built by a caller, so that 138 can put a double in its place (section 13). Unit tests; swap cases of a scan in the target `platform_walk` or in one of its own | 028 (one task of `pero-platform` at a time) | 138; 225 if its design wants one attempt for the lookup and its two questions |

Nothing else is split off. Ids 029 to 032 are taken on the board; 033 is free today.

**What 138 needs first.** Both. Its two reads need 028 alone and could be moved onto `open_walked` at once; its scan and its lookup need 033; and `src/links.rs` can leave the tree only when both are there. This design recommends that 138 stays one task behind 033. 125 needs 028 alone.

**What this design decided and measured for 033** (D17; ruling 5). Its designer starts from these and may change them with reasons.

- *The bound.* 137 E6 bounds the kept texts of an attempt at 10 000. It stays a bound on the records of an attempt, with the same number and the same error. A record without a handle is a walked path, a text, an owner and two numbers.
- *The handles.* The first 40 links that an attempt reads are held open until its end check is done; a link that comes later is opened, asked and closed. So an attempt holds at most 41 descriptors for links, as a read of one path does, and the frozen case 9 of 137, 10 000 links in one scan, passes (M15). The links that a deploy moves stand above a space folder, a source or an apps root, and an attempt reads those first.
- *The end check.* For every record the walked path of the link is asked with `symlink_metadata`: the same device and file number mean that the name still holds the very link that was read, for a link that is held; for one that is not held the text is read again and compared as well. Under the premise of section 5 this is exact for a held link: a link that left its name does not come back, and its number is not given to another while the handle is open. So a link that went there and back, with a new link each time, is seen: 137 H4, points 5 and 7, are closed for the links that are held.
- *The folder rule.* The attempt of the prototype knows a link by its number (L3) and does not apply L4. A link that is replaced between two crossings under two walked paths is then read as two links, and the end check throws the attempt away, because the first of them has left its name: no mix, and a refusal where a read of one path answers. Whether an attempt applies L4 too, and so answers more often, is for the design of 033; it was not measured.
- *What is left.* A link that an attempt reads after its fortieth, on a file system that gives a number again (ext4), that is replaced twice within the attempt by links with the same text: it can pass, as it passes today. By number alone, with nothing held, one mix came in 2 000 000 scans on ext4 (M16).
- *What it costs.* Four questions more for each of the first 40 links and for every later one, and one question for every record at the end where 137 has one. Nothing for a tree without links (M17: 64.4 microseconds against 62.9 for 100 plain files). With 100 workflow files that are all links, 609.8 microseconds against 446.3 on tmpfs.
- *It refuses more often when a link is moved without a pause.* The end check of 137 passes a link that went there and back; this one does not, and it must not. With a swapper that is not paced: ext4, one link above two files, 92 of 100 scans refused where the walk of 137 refused 80; tmpfs 98 where it refused 4; APFS, two links, 25 of 100 where it refused fewer than 1 (M16). With a paced swapper nobody refused. The frozen target `config_links` passed against the prototype on both systems (M15). Its cases that are not paced refused as follows, the prototype beside the walk of 137 on the same machine:

  | Case | ext4, of 60 000 scans or 1 000 000 lookups | tmpfs, the same | APFS, of 6 000 scans or 100 000 lookups |
  | --- | --- | --- | --- |
  | 20 | 19 958, and 24 580 | 17 784, and 17 167 | 4 161, and 1 785 |
  | 21 | 23 408, and 21 741 | 17 853, and 17 951 | 4 396, and 1 685 |
  | 22 | 16 553, and 13 687 | 18 185, and 16 180 | 3 509, and 1 089 |
  | 23 | 5 024, and 5 009 | 21 345, and 20 221 | 944, and 175 |
  | 24 | 20 728, and 19 621 | 16 271, and 15 407 | 326, and 745 |
  | 27 | 286 588, and 254 897 | 354 555, and 355 496 | 108, and 1 |
  | 28 | 398 547, and 468 994 | 306 707, and 292 168 | 6, and 0 |

  The paced cases 25, 26 and 29 refused nowhere. So in the frozen cases the rate stays what it is on Linux and rises on APFS, and under the faster swapper of the probe it rises on all three. The rate that the board saw on the runner of the pull request check (547 062 of 1 000 000 lookups in one case) will stay of that order or rise once 138 is merged; it is the designed answer to a swapper that never pauses, and one move of a deploy gives no refusal.

**Who closes what of the published limit of 137** (ruling 7). The limit that the person accepted on 2026-12-31 is 137 H4, points 5 and 7: a scan or a lookup can return a mix of two trees when two links each go there and back within one attempt, and when one link is reached under two spellings on a volume that ignores case and is replaced twice within one attempt.

| Part | Task |
| --- | --- |
| A handle on a link that gives its device, file number, owner and text, and that keeps the number from coming back | 028 |
| One link under two walked paths in a read of one path (136, section 14, the third limit): closed in `open_walked` and `walk_path` | 028 |
| The end check of an attempt by device and file number, which closes both points of 137 H4 for the links that are held | 033 |
| `pero-config` reads through `open_walked` and scans and looks up through the attempt; from that merge on the limit is gone from the daemon | 138 |
| Not closed by any of them: the second limit of 136, section 14, for a read of one path (D9); the first limit, a folder that gives way to a link; a link beyond the fortieth of an attempt on ext4 | Section 14 |

**For the main session: one step in the check workflow.** `.github/workflows/` is the main session’s. Before `scripts/check.sh`, on Linux: `sudo mkdir -p /mnt/pero-nosymfollow` and `sudo mount -t tmpfs -o nosymfollow,mode=1777 tmpfs /mnt/pero-nosymfollow`. Acceptance case 14 finds the mount by itself and then runs on every pull request, which is the only place of the loop where a real mount of that kind can be had (T7). It needs a kernel from 5.10; the runner has 7.0.

**For the backlog, and no task today.**

- *An open of a walked path that refuses every link on it:* `O_NOFOLLOW_ANY` on macOS from 11, through `std` and without `unsafe`; `openat2` with `RESOLVE_NO_SYMLINKS` on Linux from 5.6, one foreign call, with the plain open where the kernel does not know it. It would close the first limit of 136, section 14, for the open of `open_walked`. Not measured (D10).
- *A walk by folder handles* (D10).
- *Following a link on macOS that may not be read* (D8), if the person asks for it.

## 13. Notes for other tasks

- **The main session.**
  1. One row for the board: `033-platform-link-attempt` (section 12). 138 then depends on 028, 033 and 137; 125 on 028; 225 on 028 and, by its design, on 033.
  2. The published limit of 137 is closed by three tasks, not two (section 12). If the assembly waits for it, it waits for 033 and 138.
  3. One step for the check workflow (section 12).
  4. The freeze of this task is `tests/acceptance/tests/platform_walk/` alone.
  5. As for 136 and 137, the Linux cases should not be left to the pull request check alone: the integration tester runs the target in a container before the task is published (cases 72 to 74), with the temporary folder on the ext4 volume, which is mounted at two places so that case 24 runs, and with links of a second user so that case 13 runs. `tasks/028-platform-link-walk/probe/run/` has the model of the script.
  6. The points for the person are in section 15.
- **The acceptance test author.** The target `platform_walk` has a support module of its own; test targets share no code. Its swap support is that of `config_links`. The tests call `pero_platform::open_walked` and `pero_platform::walk_path` in process. Nothing of `tests/acceptance/src/` changes.
- **138 (`pero-config` calls the walk of `pero-platform`).**
  1. *What it gets from this task.* `open_walked` in the place of `links::open_file`, with `WalkError` in the place of `Refused`.
  2. *The errors, so that the frozen cases of 136 stay as they are.* 136, section 4, fixes four errors by kind and text, and its `Refused` has two arms. The mapping is exact:

     | `WalkError` | What 138 builds |
     | --- | --- |
     | `Io { source, .. }` | `Refused::Io(source)`: the error of the system, unchanged |
     | `NotRegular { .. }` | `Refused::NotAFile` |
     | `TooManyLinks` | The first row of 136, section 4: kind `Other`, `more than 40 symbolic links on the path` |
     | `Changed` | The second row: kind `Other`, `a symbolic link took the place of a part of the path while it was read` |
     | `ForeignLink { link, owner, .. }` | The third row, kind `PermissionDenied`, with `link` and `owner` in its text |
     | `UnreadableLink { link, .. }` | The fourth row, kind `PermissionDenied`, with `link` in its text |
     | `NoFollowMount { link, .. }` | New, for 138 to word. This design suggests the kind `PermissionDenied` and the text `the symbolic link <link> is not followed: it lies on a mount with the option nosymfollow` |
     | `NotAbsolute` | Cannot come: both reads are given absolute paths (136, section 5) |

     `link` is written as 136, section 4, says: read as UTF-8 with U+FFFD, and then by `one_line`.
  3. *The statements of 136 that it amends,* as marked changes in the way of 137, section 7: X3, X5, X13 and X14 (a link is opened, and its owner is of the handle); X12 (a link is known by its device and file number and by the folder rule, not by its walked path alone); D19 and section 14, “the rule of X13 asks two questions” (gone); D21, G2 point 5, A16, section 14 “a mount with `nosymfollow`”, and item 8 of the words for the operator in section 13 (honoured); section 14, the third limit (closed, with `Changed` as a possible answer: G3 gets that answer for a path that reaches one link under two walked paths); section 4, the table of built errors (one row more).
  4. *The statements of 137 that it amends,* once it uses the attempt of 033: E2 (the end check compares the device and the file number of a held link, and the text as well for one that is not held); H1, H2 and H4, points 5 and 7 (a link that gets back a text is seen); E6 (10 000 records, of which 40 are held); section 14, the line that carries the limits of 136 over; T6 and M12 (how often a call refuses).
  5. *How 137 E2, E4, L2 and E6 stay held for certain when the hook of its unit cases 40 to 48 is gone.* The hook is the private trait of the questions in `src/links.rs`, and it leaves with the file. Two kinds of statement were held through it, and each gets its own place. What is true *inside* an attempt, that every kept link is asked again at the end and one that changed makes the attempt out of date (E2), that the attempt keeps as many links as its bound and one more is its error (E6), and that all walks of an attempt share their kept links (L2, P3), becomes unit cases of 033 in `pero-platform`, through the private trait of this task, where a test changes the tree between two questions as the cases 44 and 45 of 137 do. What is true of *how `pero-config` uses* an attempt, that a result is taken only from an attempt that holds, that a second attempt is made only when the first is out of date and never a third (E4), and that all roots of a lookup are asked within one attempt (L2), stays with `pero-config`: its scan and its lookup take the attempt through a small private trait of their own, which `pero_platform`’s type implements and a scripted double of the test implements too. That needs one thing of 033, which section 12 asks of it: every value that an attempt gives back can be built by a caller.
  6. *One decision is 138’s:* whether the two reads take an end check through the attempt of 033, which would close the second limit of 136, section 14, at the price that 136 D18 and M16 name (137, section 11).
- **125 (the working directory in the wrapper).** It gets `walk_path`. It walks the text of the working directory, requires `is_folder()`, and starts the shell in `path()`, a path without a link, so the system has no link to follow when it changes into the folder. Between the walk and the start of the shell the folder can be removed by a deploy that cleans up at once; 125 then walks a second time, as 136, section 12, describes it, and `links()` tells it whether a link was on the way. The record of the step keeps the path as the workflow has it (134 D10); whether the walked path is recorded too is 125’s to decide. Which statements of 121 to 124 it amends is for its design.
- **225 (layer 2 of the preflight check).** Its two questions below a working directory (`crates/pero-preflight/src/environment.rs`, the program of a command and a schema file) can each be asked with `walk_path`: `is_file()`, `kind()` and `mode()` answer what `std::fs::metadata` answered, without the system following a link. Each call then answers for one moment of its own. If the two answers and the lookup must be of one moment, 225 needs the attempt of 033; its design decides.
- **033.** Section 12.
- **232 and 302 (install and the documentation).** After 138: item 8 of the words for the operator of 136, section 13, turns around: a symbolic link on a mount with the option `nosymfollow` is not followed by the daemon, and the error names the link. And two floors for the page of requirements: macOS 13 (A4), and Linux 3.6 as before (018 PM3).
- **200 (the engine).** Nothing changes for it with this task. After 138 a `SecretsError` or a `WorkdirError` whose cause is “the links changed during both attempts” is still a `Read` with a text; if the engine should ever act on that cause, 138 or a task of the contracts gives it a way to ask, which `WalkError::Changed` makes possible.

## 14. Known limits

- **A folder that gives way to a link, within one call** (136, section 14, the first limit). The walk asks every part once. A part that was a folder when it was asked is passed by the system in every later question; when a link has taken its place by then, the system follows that link. The folder rule (L4) asks folders by their walked paths as well and has the same limit. It takes an exchange of a folder and a link within the microseconds of one call. Section 12 names two remedies for the backlog.
- **Two different links of one path that are both replaced within one call, the outer one first** (136, section 14, the second limit). The call can answer for a file that the path named at no moment. `open_walked` has no end check (D9).
- **What the premise of section 5 excludes.** A link that is exchanged with another, that has a second hard link under a name on the path, or that is moved from one name to another can be taken for the link that was read, or for another one, by L3 and L4. A deploy that makes a new link and renames it over the old one does none of this. Linux lets only the owner of a link make a hard link to it while `fs.protected_hardlinks` is 1.
- **A file system whose file numbers are not one for each file** (section 6). Not run.
- **Two replacements with a removal within one call** can give `NotFound` (136 M17): there is no third attempt.
- **What is removed and not replaced is gone**, and a call says `NotFound` (136 G6). That includes the moment inside a command that removes a link and makes it again.
- **On macOS an entry that takes the name of a link is opened for a moment.** A handle there is an open for reading. When a link is replaced by a regular file, a folder, a named pipe or a device between `read_link` and the hold, that entry is opened without waiting and closed at once, and the attempt is out of date. What the entry does at an open and at a close still happens (135, section 12, the first limit). On Linux the handle opens nothing.
- **A named pipe or a device that comes under the name between the look and the open** is opened for a moment by `open_walked`, on both systems (136, section 14).
- **A process without a free descriptor** cannot walk a path with a link (G1, 10).
- **A link of another user in a sticky folder that stands for a folder above the file is followed,** as Linux follows it (136 D19).
- **On macOS a link that may not be read is refused** (D8).
- **The values of `walk_path` are of a moment,** and of a question about a path (P1). A caller that must judge a file by its owner or its mode opens it with `open_walked` and asks the handle.
- **A volume that hangs** holds the call (N4).
- **Beyond L6 the walk is no guard against a user who may write a link on the path** (136, section 14).
- **The swap cases catch by number**, and the fault of Linux only on ext4 (T6).

## 15. Assumptions, and what is for the person

The concept names the platforms, Linux and macOS, and says nothing about how a path behind a link that moves is read; the decision of the person of 2026-12-30 says it for a secrets file and a source. These assumptions carry it into the platform crate. Each is in `docs/open-questions.md`, under `## 028-platform-link-walk`.

- A1. The board line is split: this task is the walk of one path, and the attempt of many walks is `033-platform-link-attempt` (D3).
- A2. A link is known by its device and file number while a handle holds it, together with the folder rule; the premise is that a link that was replaced is not put back under a name on the path (D5; section 5).
- A3. The floor on Linux stays 3.6: a kernel that cannot answer for the flags of such a handle has no `nosymfollow` (D6).
- A4. The floor on macOS is 13, because of `freadlink` (section 6).
- A5. On macOS a link that may not be read stays refused (D8).
- A6. A path that does not start with `/` is refused (D12).
- A7. The text of a link that is not UTF-8 is followed, and a walked path is a `Path` (D13).
- A8. The read of one path has no end check, so the second limit of 136 stays for it (D9).
- A9. No walk by folder handles and no open that refuses every link: the first limit of 136 stays (D10).
- A10. For 033: the first 40 links of an attempt are held, and the bound stays 10 000 (D17).
- A11. A mount with `nosymfollow` is tested without a real mount until the check workflow makes one (T7).

For the person:

1. **The published limit of 137 takes three tasks to close, not two.** 028 builds what both remedies need and closes the limit of 136 for one path; the scan is closed by 033 and reaches the daemon with 138 (section 12). Nothing of it is closed in the daemon before 138.
2. **A daemon that is told to follow links on a `nosymfollow` mount will refuse, after 138.** The rule was never run against a real mount in this design: the container tool gives none without privileges (M5). One step in the check workflow would run it on every pull request (section 12). A second way was not tried, because it would leave a volume that this loop may not remove: a volume of the container tool with the type tmpfs and the option `nosymfollow`.
3. **macOS 13 becomes the floor of the binary** (A4). A build that names `freadlink` does not start on macOS 12 or older. If an older macOS must run Pero, the text of a link can be read by its path and checked against the handle, at one question more for every link and with the premise of section 5; that is a small change of this crate.
4. **The link that may not be read on macOS** (A5; point 9 of 136, section 15, which is still open). It stays a refusal with a named error and a one-line remedy. Following it is possible only by giving up, for that link, what this task adds. Is the refusal enough for the first version?
5. **The refusal under a swapper that never pauses becomes more frequent for a scan after 033 and 138**, because a link that went there and back is no longer passed (section 12). One move of a deploy gives none. A step whose lookup is refused does not start, and the retries of the step are what catches it (137, section 15, point 3).
6. **Two limits of 136 stay as they were published** (section 14): two different links of one path that are both replaced within one read, and a folder that gives way to a link. Each has a remedy that this design names and did not build.

## 16. Not verified, not measured

- **A mount with `nosymfollow`** (M5): no call of this design met one.
- **The cases were not written out as tests.** The probe is a program of its own and the prototype a scratch copy; an expected value of `test-cases.md` follows from the statements and from what both showed, and step 2a is the first time that the cases meet a compiler.
- **The prototype is not the product.** It is the walk of this design inside `pero-config`, with the foreign calls in a scratch module of `pero-platform`. The unit tests of `src/links.rs` were not run against it; the frozen acceptance targets were (M15). It differs from section 5 in three places. It judges the flag of `nosymfollow` only for a link that becomes a new record, where L2 judges it for every hold; no mount with the option was met, so no number depends on it. The probe asks a handle for its text and its flags only when the link becomes a new record, where L1 asks every handle for all three; that is one or two calls more for a link that is met under a second walked path, and none in the layouts of M14. And both give a refusal of the walk as an error of the system with a text, as 136 does, where the product has the variants of `WalkError`. The prototype applies the rule of the sticky folder with the owner of the hold; the probe only counts the question of that rule.
- **Linux before 3.12 and macOS before 13** (section 6): read, not run.
- **Nothing ran as the user 0**, and the rule of the sticky folder was not run against a link of another user with the walk of this design: the handle was seen to give the owner of such a link (M6), and 136 ran the rule itself (its M32).
- **A link that may not be read on macOS** had its mode taken away by its owner (M7), as in 136.
- **Not run:** xfs, btrfs, a network file system, a FUSE file system; a volume that ignores the form of a name without ignoring its case; a hard link to a symbolic link; an exchange of two links; `walk_path` under a swap (the walk that it shares with `open_walked` was); the open of section 12 that refuses every link.
- **Linux was one machine:** the kernel 7.0.12-linuxkit on arm64 in a virtual machine, 12 processors. The runner of the pull request check is another kernel on another processor.
- **The numbers of M14 and M17** say what the design costs beside the walk of 136 and 137 on that machine, not what a read costs on the disk of a server.
