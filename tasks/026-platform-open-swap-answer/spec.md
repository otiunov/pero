# 026-platform-open-swap-answer: specification

Design iteration 1.

**The cause is not established.** Nothing in this loop runs Linux, and the logs of the failing run print neither the kernel nor the file system of `/tmp` nor the number of processors. This design rests on three things and says where each ends:

1. **Reading.** In `open_regular` the answer `Folder` can arise only where the system calls a handle or a path a directory (3.1). The test support never puts a directory at or behind the name (3.2).
2. **Elimination.** Of the three suspects, the function, the test support and the system, only the system is left. This is not a reproduction.
3. **The one failing run.** Both failures came in the two cases that follow a symbolic link while it is replaced.

It does not rest on the mechanism of 3.4, which is written from memory of the kernel sources and was not checked. The decision is chosen so that it stays right whether or not that mechanism is the true one: the frozen expectation is widened by exactly the answer that was seen, and by nothing that the mechanism only predicts. Section 3.6 says what would prove or refute the inference on a Linux host, section 9.3 what happens when the next Linux run gives yet another answer, and section 13 what the person could provide.

Two questions are put to the design review in so many words: whether the verdict of D1 is carried by what section 3 shows, and whether a third allowed answer on Linux agrees with the rule of 135 and with the concept (section 4, “Agreement”).

## 1. Scope

The task, as the main session gave it: a top-priority fix. The frozen acceptance tests of 135-config-secrets-open, target `platform_open`, failed in the Linux check of a pull request of another task: the swap cases 24 and 25 got `NotRegular { kind: Folder }` for a name under which no folder ever is. By the standing rule of 135 (design review 2, finding 4; `tests/acceptance/tests/platform_open/main.rs`, lines 46 to 51) such a failure is a fault of the function or a wrong expectation of the case, never a flaky test, and it is not rerun until it passes. This task says which of the two it is and fixes that one. Nothing else is published until it is merged.

In scope:

- The verdict on the cause, with what is known, inferred and unknown (section 3).
- A change of the frozen expectation of the cases 24 and 25, a new strict case 44, and rounds that make a rare answer visible in one run (section 6).
- The documentation comment of `pero_platform::open_regular` (section 5).
- Amendments of the closed specification and test cases of 135, which hold from the merge of 026 (section 8).

Out of scope:

- Any change of the behaviour of `open_regular` (D2).
- The callers: 136-config-open, 115-state-log-open, and 018-platform-mode-nofollow. They get notes (section 10), no code.
- A step of the check job that prints the kernel and the file system of the runner. It is a change of CI, which is the main session’s (section 13).

## 2. What happened

Run 52703623407, attempt 1, of the job `check (ubuntu-latest)`, on a branch that changes neither `pero-platform` nor `tests/acceptance/tests/platform_open/`. From `target/evidence-026/linux-log-run-52703623407.txt`, lines 1582 to 1642:

- Case 24 (two regular files under one name, each by a symbolic link): `case 24: call 13330 of the reader gave an answer that is not allowed: NotRegular { path: "/tmp/.tmpo5TmBa/p", kind: Folder }`. The numbers of the reader: 13 330 calls returned, 4 379 moves, 6 196 times (a), 7 133 times (b).
- Case 25 (a regular file and a named pipe under one name, each by a symbolic link): `case 25: call 14897 of the reader gave an answer that is not allowed: NotRegular { path: "/tmp/.tmpnotOX7/p", kind: Folder }`. The numbers: 14 897 calls returned, 4 052 moves, 6 418 times (a), 8 478 times (b).
- Case 43 (`Refuse`; the file itself by a hard link, and a symbolic link, in turn) passed. The other 24 tests passed. `test result: FAILED. 25 passed; 2 failed`, finished in 0.17 s.

The main session reports six runs of the same job before it on the same day that passed `platform_open` with 27 of 27; the logs of two of them are in `target/evidence-026/`. On macOS the reviews of 135 made about 11 million calls and this design 240 rounds more, and the answer never came.

What the three logs print about the runner, in the groups at the top of each log:

| | 52703623407, failed | 52702606265, passed | 52698762829, passed |
| --- | --- | --- | --- |
| “Current runner version” | 2.338.2 | 2.338.2 | 2.338.2 |
| “Runner Image Provisioner” | Hosted Compute Agent, Version 20261207.648 | the same | the same |
| “Cloud”, “Region” | Azure, westus | AWS, us-east-1 | Azure, westus3 |
| “Operating System” | Ubuntu 26.04.1 LTS | the same | the same |
| “Runner Image” | Image ubuntu-26.04, Version 20261214.36.1 | the same | the same |
| Toolchain | 1.101.0-x86_64-unknown-linux-gnu | the same | the same |
| clippy, build, test build | 9.89 s, 8.50 s, 44.71 s | 6.93 s, 6.59 s, 31.55 s | 9.67 s, 8.90 s, 38.58 s |
| `platform_group_members` | 1.68 s | 1.17 s | 1.21 s |
| `platform_open` | 0.17 s, ended by the two failures | 0.11 s | 0.12 s |

So the number 20261207.648 is the version of the provisioner, and the version of the image is 20261214.36.1; both are the same in all three runs. The three runs differ in the cloud and the region, and the failing runner was the slowest. **No log prints the kernel, the file system of `/tmp` or the number of processors.** The job has no container (`.github/workflows/check.yml`), and the temporary folders were under `/tmp`.

A passing `platform_open` takes 0.11 to 0.12 s with three swap cases side by side, so one round of 20 000 calls is about 0.1 s on these runners.

## 3. The cause: known, inferred, unknown

### 3.1 Where the answer can arise in the function

`crates/pero-platform/src/open.rs`, lines 173 to 231 at main 18f3b9d. `EntryKind::Folder` comes only from `EntryKind::of(file_type)` when `file_type.is_dir()`, and `not_regular` is called in two places:

- **Place A, the handle** (`look`, line 219). The open succeeded, the handle was asked (`file.metadata()`), and the system said that the handle is a directory. So the open of `t/p` opened a directory.
- **Place B, the one question about the path** (O7 of 135, line 188). The open failed, and `std::fs::metadata(t/p)`, which follows links, said that the path is a directory.

Both need the system to resolve `t/p` to a directory. A needs one wrong resolution. B needs a failed open, for a name that is a link to an entry that can be opened, and then a wrong resolution. The message of the test cannot tell the two apart; A is the simpler.

### 3.2 The three suspects

**The function.** It has no `cfg`: the same lines run on macOS, where the answer never came. It asks nothing about the path before the open, and after an open that succeeded it asks the handle only. To answer `Folder` it must have been told “directory” by the system, for the handle or for the path. Ruled out as the origin of the answer by reading; not ruled out by a run on Linux, because there is none.

**The test support** (`support/swap.rs`, `swapped.rs`, `support.rs`, read line by line):

- Nothing makes a directory at `t/p` or at `t/next`. The swapper makes a new symbolic link `t/next` whose body is a fixed absolute path, `t/x`, `t/y` or `t/q`, none of them a directory, and renames it over `t/p`. Nothing else writes into the folder of a round.
- The folder of a round is a new `tempfile::tempdir()`; that another test of the process gets the same random name in the same instant is not a serious possibility.
- A mix-up of descriptor numbers would need code that closes a descriptor it does not own. The acceptance crate has no `unsafe` (`unsafe_code = "forbid"`), and the function holds its handle in a `std::fs::File` from the open to the question.

Ruled out by reading.

**The system.** What is left: Linux resolved the name `t/p`, a symbolic link that a rename was replacing, to a directory.

### 3.3 Known

- The function answers `Folder` only when the system reports a directory, for the handle or for the path.
- The test never puts a directory at or behind the name.
- Both failing cases call with `Follow` on a name that is a symbolic link and is replaced by another symbolic link.
- Both failures came in one run, on the slowest of the three runners whose logs were read; the image, the provisioner and the toolchain were the same as in the passing runs.

### 3.4 Inferred, not shown

- **That the answer is a wrong expectation on Linux and not a fault of the function.** By elimination (3.2).
- **That it needs a symbolic link that is followed.** Case 43 passed in the same run, and it never follows the link at the last component (`O_NOFOLLOW`, and `symlink_metadata` after a failed open). This is weak by itself: one round of case 43 that passes says little when the answer came in 2 of 14 rounds that did follow a link. It is an inference from how a path is resolved, not from the count.
- **That it was place A.**
- **A mechanism, from memory of the kernel sources and not checked** (no network, no Linux and no kernel sources on this machine). The fast path walk of Linux (`fs/namei.c`, `pick_link`) checks that the directory entry of a link is still valid and then reads the body of the link from the inode, without holding the inode. For a short link, ext4 keeps the body in the inode itself, and `ext4_evict_inode` (`fs/ext4/inode.c`) erases it when the inode of a removed link is given up. A rename over the link removes the old link. A reader that is delayed between the check and the read, by an interrupt or because the host took its processor away, then reads an empty or a cut body. An empty body resolves to the folder of the link, which is `t`; a body cut at the end of a name resolves to a folder on the way to the target, `/`, `/tmp` or `t` again; a body cut inside a name finds nothing in the cache and falls back to the careful walk, which starts again and is right. On this reading a wrong resolution is always a prefix of the body of the old link, and in the folder of a round every prefix that exists is a folder. That fits what was seen: a folder and nothing else, only with `Follow`, rarely, on a slow host, never on macOS. Fitting is not showing.

### 3.5 Unknown

- The file system of `/tmp` on the runner, the kernel and how it preempts.
- Whether it was place A or place B, and which folder was opened.
- Whether the answer is a chance of every run or a property of the host that a run gets: both failures were in the same run.
- Whether `Folder` is the only wrong answer. In the folder of a round nothing else can be reached by a prefix of a link body. Elsewhere it could: if the mechanism of 3.4 is right, a link whose target path, cut short, is the path of another regular file could be opened as that other file in the instant in which the link is replaced. Not observed. `open_regular` could not tell: its values and its bytes would be those of the file that the system opened (V4 of 135), and no open in user space can exclude it other than by not following links.
- Whether the answer can come without any symbolic link on the path. Case 44 watches this (D4).

### 3.6 What would prove or refute it on a Linux host

Each is minutes of work on a Linux machine, a virtual machine or a container; none can be done here.

| Check | Supports the inference | Refutes it |
| --- | --- | --- |
| The file system of `/tmp` on the runner (`findmnt -T /tmp`) | ext4 | tmpfs, or any file system that frees the body of a link only after the readers have left: then the mechanism of 3.4 is wrong, and only the elimination of 3.2 stands |
| The round of case 24 many times on ext4 and on tmpfs of the same machine | `Folder` comes on ext4 and never on tmpfs | It comes on both, or on neither |
| The same round, with a second hard link kept to every link that is replaced, so that its inode is not given up | `Folder` no longer comes | It still comes |
| The same round, with link targets longer than 59 bytes, which ext4 keeps outside the inode | `Folder` no longer comes, or comes differently | No difference |
| A raw `open` and `fstat` in the reader, comparing a folder that was opened with `t`, `/tmp` and `/` | The folder is one of the three, mostly `t` | Another folder, or the open fails and a `stat` answers (place B) |
| The round of case 44, hard links only, many times | Never a third answer | A third answer: the answer needs no link, and D1 falls (9.3) |
| The kernel sources: `pick_link` and `ext4_evict_inode` | The body is read without a hold on the inode, and eviction erases the body of a short link | Either is not so in the kernel of the runner |

The first row can be had without a Linux machine: one step in the check job (section 13, point 2). If it is in place when 026 is published, the one Linux run of the publish answers it.

## 4. Decisions

- **D1. The verdict: a wrong expectation on Linux, not a fault of the function.** The specification of 135 listed, in section 14 (“Unverified”), what it expected of Linux without having run it, and one row says: “A symbolic link, and a hard link, can be renamed over another entry in one step, and a lookup of the name never fails meanwhile”, from `rename(2)`, first run by the cases 24, 25 and 43. Run 52703623407 showed that row wrong for a symbolic link that is followed while it is replaced. The same section says what follows: “A wrong expectation in a frozen test is then a change through specification review.” The verdict rests on 3.1 to 3.3 and stays an assumption (A1) until a Linux host shows the cause.
- **D2. The behaviour of `open_regular` does not change.** What a caller sees stays as 135 has it: the values and the bytes are of the handle (V4), a named pipe does not hold the call (N1), the one question about the path only chooses an error (O7), and one call is one open (O8). `NotRegular` with `Folder` is a refusal: no file is handed out, so no wrong grant follows from it. Three changes were considered and rejected:
  - *Open again when the handle is a folder and the caller said `Follow`.* It breaks O8. It builds an unproven cause into the function. It lowers a chance and promises nothing: the second open can meet the same instant. A caller that names a real folder would pay for a second open on every call. And it does nothing for the unknown of 3.5, a wrong regular file.
  - *Compare the handle with a question about the path.* That is the question that a swap can turn into a wrong answer, which 135 removed (D2 of 135).
  - *Resolve links in user space.* A new feature, and a new place for the same race.
- **D3. The expectation is widened only as far as the system was seen to force it.** In the cases 24 and 25, and on Linux only, a third answer is allowed: `NotRegular` with `Folder` and the path `t/p`. It need not come. macOS keeps the two answers of 135. Case 43 is not widened. No answer that the mechanism of 3.4 only predicts is allowed.
- **D4. A new strict case 44.** Two regular files take the name in turn by hard links, the call is with `Follow`, and only the two answers of case 24 are allowed, on both systems. The name is the file itself and no symbolic link is followed, so what `rename(2)` promises is all the case needs. It does two things: it keeps a strict check of V4 and C1 of 135 on Linux, which the cases 24 and 25 no longer are for the one answer `Folder`; and it is the watch for “the answer comes without a link” (3.5).
- **D5. Every swap case is several rounds, by the system.** 20 on Linux and 2 on macOS, chosen by `pero_platform::Platform::current()`; each round has a temporary folder and a wait of its own. The number is a count of rounds, not a time, and nothing asserts how long a round takes (`CLAUDE.md`, “Tests and time”). Why by the system: the answer was seen only on Linux, and a round costs about 0.1 s there and 0.45 to 0.7 s on macOS, where `scripts/check.sh` runs in every iteration of every task. Why the acceptance crate may ask: `CLAUDE.md`, “Platform module” (other crates ask which system they run on and get a value, so both branches are compiled on both systems).
- **D6. Every run prints the numbers of each swap case.** One line per case on standard error, for a passing case too, so that the one Linux run of the publish and every later check say how often each answer came.
- **D7. A round starts with `other` under the name in the way of the case** (`other.put(&name)`), so that a case of hard links starts with a hard link. For the cases 24, 25 and 43 nothing changes: their `other` is a symbolic link.
- **D8. The amendments of 135 hold from the merge of 026**, in the way 021 amended 013 and 019 amended 012: one pointer paragraph under the iteration line, the new text in place with a short mark, and statements here that the closed files hold exactly the new texts (section 8). The developer applies them; the designer writes no file of another task’s folder.
- **D9. No new unit test.** What the function answers when the system hands it a folder for a path that names a regular file is exactly the unit test of case 28 of 135, `look_refuses_a_folder_handle_when_the_path_names_a_regular_file` in `crates/pero-platform/src/open.rs`: `look` gets a handle of a folder whose path names a regular file by then, and answers `NotRegular` with `Folder`. That is the test double for place A, and it exists. Place B cannot be forced without a seam in the function, which D2 does not add; the acceptance case 12 (b) of 135 holds its mapping.

**Agreement with the rule of 135 and with the concept.**

- *The rule of 135.* The rule forbids calling such a failure flaky and rerunning it; it names two verdicts, and section 14 of 135 names the way for the second one, a change through specification review. This task takes that way. What the reviewer has to weigh is only whether the second verdict is the right one of the two (D1).
- *The concept, “Secrets”* (“an env file per space, separate from workflows, readable only by the daemon’s user”), and the purpose of 135, an open that a swap cannot turn into a wrong grant or into a daemon that waits. A refusal of the moment breaks neither: nothing is read, nothing is handed out, and the daemon is not held. What it costs is that a secrets file which is a symbolic link can be refused once, with a message that calls it a folder, in the instant in which that link is replaced; section 10 says what 136 does with it. The open point for the concept is not the answer that is allowed here but the unknown of 3.5, and it is listed for the person (section 13, point 5).

## 5. The function

No behaviour, no signature and no type changes. In `crates/pero-platform/src/open.rs` only the documentation comment of `open_regular` changes: line 165 at main 18f3b9d, and four lines after line 172.

Old, lines 164 to 172:

```text
/// The call checks no mode, no owner and no folder above the file, reads no byte and may be
/// called on the thread of the daemon. Two limits:
///
/// - It takes the time of the file system: finding the path, the open and one question. On a
///   volume that hangs, the call hangs with it.
/// - An entry that is not a regular file is opened for a moment, for reading and without
///   waiting, and closed at once. What the entry itself does at an open and at the last
///   close still happens: a writer that waited for a reader of a named pipe goes on, and a
///   device does what its driver does.
```

New:

```text
/// The call checks no mode, no owner and no folder above the file, reads no byte and may be
/// called on the thread of the daemon. Three limits:
///
/// - It takes the time of the file system: finding the path, the open and one question. On a
///   volume that hangs, the call hangs with it.
/// - An entry that is not a regular file is opened for a moment, for reading and without
///   waiting, and closed at once. What the entry itself does at an open and at the last
///   close still happens: a writer that waited for a reader of a named pipe goes on, and a
///   device does what its driver does.
/// - On Linux, a symbolic link on the path that is replaced by another during the call can
///   be answered as a folder: the system was seen to open a folder then, and the call is
///   `NotRegular` with [`EntryKind::Folder`] although the path names no folder before or
///   after. Nothing is handed out, and the next call is right.
```

The new lines hold none of the texts that the frozen case 26 of 135 searches the file for (`unsafe`, `target_os`, `libc::`).

## 6. The frozen tests: what changes

Everything under `tests/acceptance/` is frozen. The changes below are approved by the design review of this task and made by the acceptance test author in step 2a; the main session then records the new commit of the three files. No other file under `tests/acceptance/` changes.

**What binds.** Every line of the three files that is changed or removed is listed here with its number at main 18f3b9d, its old text, its new text and the reason. What is added is bound by the interface and the behaviour written here and by the statements of section 7. The whole change also exists as one unified diff against 18f3b9d, `frozen-change.diff` in this folder: it applies with `git apply` from the root of the worktree (`git apply --check` passed), and it is the text with which every measurement of section 9 was made. The author applies it, or writes the same; an author who departs from it in an added line says so in `notes.md`.

### 6.1 `tests/acceptance/tests/platform_open/main.rs`

| Change | Lines | Old | New | Why it cannot be avoided |
| --- | --- | --- | --- | --- |
| main-1 | 8 | `//! has one test: the cases 1 to 26 and 43. A case with several parts is one test that walks` | `//! has one test: the cases 1 to 26, 43 and 44. A case with several parts is one test that walks` | The header lists the cases of kind A, and case 44 is one |
| main-2 | 28 to 30 | See below | See below | Line 28 lists the swap cases. Lines 29 and 30 state T4, “no case expects different things of them”, which D3 and D5 make false as it stands |
| main-3 | 46 | `//! The cases 24, 25 and 43 give a name to one of two entries in turn while they call; their` | `//! The cases 24, 25, 43 and 44 give a name to one of two entries in turn while they call; their` | As main-1 |

main-2, old:

```text
//!   swap in the cases 24, 25 and 43 (T3).
//! - Both systems run every case and no case expects different things of them. The
//!   acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
```

main-2, new:

```text
//!   swap in the cases 24, 25, 43 and 44 (T3).
//! - Both systems run every case, and no case expects different things of them, with one
//!   exception that task 026 made: on Linux the cases 24 and 25 allow one answer more, and a
//!   swap case is more rounds there. The acceptance crate has no `cfg(target_os)` and no
//!   `unsafe`; a test that must know the system asks `pero_platform::Platform::current()` (T4).
```

The lines 46 to 51, which hold the standing rule, keep their words but for the list of cases in line 46.

### 6.2 `tests/acceptance/tests/platform_open/support/swap.rs`

| Change | Lines | What | Why it cannot be avoided |
| --- | --- | --- | --- |
| swap-1 | 1 | `cases 24, 25 and 43:` becomes `cases 24, 25, 43 and 44:` | The header names the cases of the module |
| swap-2 | 6 to 10 | The header says how a round starts and that the name “leads to one of the two at every moment”. New text below | Line 6 is false for case 44 (D7). Lines 9 and 10 are the expectation that the run showed wrong for a link, and a reader of the frozen file must find the reason for the third answer where the round is described |
| swap-3 | after 31 | A paragraph on the rounds. Text below | The header describes a round; D5 and D6 add what a case is |
| swap-4 | 43 | `use pero_platform::{LastLink, OpenError, open_regular};` becomes `use pero_platform::{LastLink, OpenError, Platform, open_regular};` | `rounds_of_a_case` asks the system (D5) |
| swap-5 | 46 | `use super::{Answer, at, link};` becomes `use super::{Answer, at};` | After swap-12 nothing here calls `link`, and an unused import fails the linter |
| swap-6 | after 50 | Two constants. Text below | D5 |
| swap-7 | 55 to 56 | The documentation of `Entry::HardLink`. Text below | It says “Only `one` of case 43”, which case 44 makes false |
| swap-8 | 61 to 66 | Removed: `fn path(&self) -> &Path { match self { Entry::Link(path) \| Entry::HardLink(path) => path, } }` and the empty line after it | After swap-12 nothing calls it, and dead code fails the linter |
| swap-9 | 188 | `/// The floor of moves: 3 000 in the cases 24 and 25, 2 000 in case 43.` becomes `/// The floor of moves: 3 000 in the cases 24 and 25, 2 000 in case 43, 1 000 in case 44.` | The floor of case 44 |
| swap-10 | after 238 | New items: `Counts`, `rounds_of_a_case`, a private guard, `rounds`. Interface below | D5, D6 |
| swap-11 | 403 to 404 | `/// joined.` and `pub fn round(t: TempDir, plan: Plan) {` become `/// joined. A round that passed returns its numbers.` and `pub fn round(t: TempDir, plan: Plan) -> Counts {` | The numbers of a round that passed must reach the line of D6 |
| swap-12 | 420 to 421 | The start of a round. Text below | D7: `link(&name, other.path())` makes a symbolic link whatever the entry is, so case 44 would start with a link |
| swap-13 | 475 | `(Outcome::Floors, Some(Ok(()))) => {}` becomes an arm that returns the `Counts` of the round. Text below | As swap-11 |

swap-2, old:

```text
//! - At the start `t/p` is a symbolic link to `other`.
//! - The swapper makes `t/next` and renames it over `t/p`, first for `one` and then for
//!   `other`, until a flag tells it to stop, and counts its moves. A rename puts the new entry
//!   in the place of the old one in one step, so the name leads to one of the two at every
//!   moment. The entries themselves are never changed.
```

swap-2, new:

```text
//! - At the start `t/p` is `other`, brought under the name as the case says: by a symbolic
//!   link, or by a hard link, so that the name is the entry itself.
//! - The swapper makes `t/next` and renames it over `t/p`, first for `one` and then for
//!   `other`, until a flag tells it to stop, and counts its moves. A rename puts the new entry
//!   in the place of the old one in one step, so the name is one of the two at every moment.
//!   The entries themselves are never changed. What the system opens through a symbolic link
//!   that is being replaced is another matter: Linux was seen to open a folder (task 026).
//!   So the cases 24 and 25, which move two links, allow that answer on Linux, and case 44
//!   moves two hard links and allows no third answer anywhere.
```

swap-3, inserted before the line `//! Nothing here sleeps or reads the time, and nothing asserts how long a round takes.`:

```text
//! A case is several rounds, one after the other, each in a temporary folder of its own and
//! with a wait of its own (task 026): [`rounds`] runs them and writes the numbers of the case
//! directly to standard error, so that the output of every run says how often each answer
//! came.
//!
```

swap-6, inserted after the constant `CALLS_FLOOR`:

```rust
/// The rounds of a case on Linux, where an answer that comes once in many thousand calls was
/// seen and one run of the check has to show it.
pub const ROUNDS_ON_LINUX: u64 = 20;

/// The rounds of a case on macOS: more than one, so that every run walks from one round to
/// the next.
pub const ROUNDS_ON_MACOS: u64 = 2;
```

swap-7, old and new:

```text
    /// `t/next` is a new hard link of the entry, so that the name is the file itself. Only
    /// `one` of case 43.
```

```text
    /// `t/next` is a new hard link of the entry, so that the name is the file itself: `one`
    /// of case 43 and both entries of case 44.
```

swap-10, the interface of what is added between `enum Outcome` and `struct Round`:

```rust
/// The numbers of the rounds of a case that passed.
pub struct Counts { /* private: the case, its answers, the rounds, the calls, the moves,
                       and how often each allowed answer came, in the order of the answers */ }

/// The rounds of a case on the system that runs the tests: `ROUNDS_ON_LINUX` for
/// `Platform::Linux`, `ROUNDS_ON_MACOS` for `Platform::Macos`.
pub fn rounds_of_a_case() -> u64;

/// A case: `rounds_of_a_case()` rounds, one after the other. `one_round` makes the temporary
/// folder and the entries of the case and runs one `round` in them.
pub fn rounds(one_round: impl FnMut() -> Counts);
```

`rounds` keeps the sum of the `Counts` of the rounds that passed in a private guard. When the guard is dropped, which is when the case has ended and also while a later round fails, and at least one round has passed, it writes one line with `writeln!` directly to `std::io::stderr()`, which the test runner does not hold back for a passing test, and ignores an error of the write:

```text
platform_open: case {N}: {P} of {R} rounds passed; the numbers of the reader: {C} calls returned, {M} moves, {K} times {answer}, {K} times {answer}
```

`N` is the number of the case, `P` the rounds that passed, `R` is `rounds_of_a_case()`, `C` and `M` are the sums of the calls and of the moves of those rounds, and there is one `{K} times {answer}` for each text of `Plan::answers`, in their order, joined by a comma and a space. When no round passed, nothing is written; the failing round writes its own lines, as before.

swap-12, old and new:

```text
    // At the start the name is a symbolic link to `other`.
    link(&name, other.path());
```

```text
    // At the start the name is `other`, brought under it as the case says.
    if let Err(error) = other.put(&name) {
        panic!("case {case}: the start of the round: {error}");
    }
```

swap-13, new:

```text
        (Outcome::Floors, Some(Ok(()))) => Counts {
            case,
            answers,
            rounds: 1,
            calls: round.numbers.calls.load(Ordering::Relaxed),
            moves: round.numbers.moves.load(Ordering::Relaxed),
            times: (0..answers.len())
                .map(|index| round.numbers.count(index))
                .collect(),
        },
```

Nothing else of the file changes: the floors, the three ends of the reader, `Seen`, `Judge`, `Plan`, the guard `Round` with its report of a failing round, the swapper and the reader are as they are.

### 6.3 `tests/acceptance/tests/platform_open/swapped.rs`

| Change | Lines | What | Why it cannot be avoided |
| --- | --- | --- | --- |
| swapped-1 | 1 | `//! Cases 24, 25 and 43:` becomes `//! Cases 24, 25, 43 and 44:` | The header names the cases of the module |
| swapped-2 | after 8 | A paragraph on the third answer. Text below | The header says “A correct function gives no answer that is not allowed”; a reader must find here which answer is allowed since 026 and why it is not the function’s |
| swapped-3 | 10 to 12 | The imports. Text below | `folder_on_linux` takes a `&Path` and a `&Seen` and asks `Platform`; the cases call `rounds` and return `Counts` |
| swapped-4 | after 18 | `FOLDER_ON_LINUX` and `folder_on_linux`. Text below | D3 |
| swapped-5 | 22 to 25 | Case 24: one sentence more in its comment, and the test function becomes `rounds(round_of_case_24);` with its old body in `fn round_of_case_24() -> Counts` | D5; the comment says “no error” |
| swapped-6 | 41 to 53 | Case 24: `FOLDER_ON_LINUX,` after line 41; line 43 `judge: Box::new(move \|seen, _name\| {` becomes `judge: Box::new(move \|seen, name\| {`; line 49 `None` becomes `folder_on_linux(seen, name, 2)`; line 53 `);` becomes `)` | D3: the judge is the frozen expectation that the run showed wrong; the last line returns the numbers |
| swapped-7 | 58 to 61, 77 to 92 | Case 25: one sentence more in its comment; the test function becomes `rounds(round_of_case_25);` with its old body in `fn round_of_case_25() -> Counts`; `FOLDER_ON_LINUX,` after line 77; line 88 `_ => None,` becomes `_ => folder_on_linux(seen, name, 2),`; line 92 `);` becomes `)` | As swapped-5 and swapped-6 |
| swapped-8 | 101 to 102, 142 | Case 43: the test function becomes `rounds(round_of_case_43);` with its old body in `fn round_of_case_43() -> Counts`; line 142 `);` becomes `)` | D5. Its plan, its answers and its judge are unchanged |
| swapped-9 | after 143 | Case 44. Plan below | D4 |

swapped-2, inserted after line 8:

```text
//!
//! One answer is allowed since task 026 that is not of the function: on Linux, and only
//! there, the cases 24 and 25 allow `NotRegular` with `Folder`. In both the name is a symbolic
//! link that is replaced while it is followed, and Linux was seen to open a folder then (K5).
//! In case 44 the name is the file itself, by a hard link, and no such answer is allowed on
//! either system.
```

swapped-3, old and new:

```text
use pero_platform::{EntryKind, OpenError};

use crate::support::swap::{Entry, Plan, round};
```

```text
use std::path::Path;

use pero_platform::{EntryKind, OpenError, Platform};

use crate::support::swap::{Counts, Entry, Plan, Seen, round, rounds};
```

swapped-4, inserted after the constant `Y`:

```rust
/// The third answer of the cases 24 and 25, as a text.
const FOLDER_ON_LINUX: &str = "(c) on Linux only: NotRegular(Folder) with the path t/p";

/// The third answer of the cases 24 and 25: on Linux, `NotRegular` with `Folder` and the path
/// `t/p`, which is then the answer with this index. On macOS it is not allowed.
fn folder_on_linux(seen: &Seen, name: &Path, index: usize) -> Option<usize> {
    if Platform::current() != Platform::Linux {
        return None;
    }
    match seen.refused() {
        Some(OpenError::NotRegular {
            path,
            kind: EntryKind::Folder,
        }) if same_path(path, name) => Some(index),
        _ => None,
    }
}
```

swapped-5 and swapped-7, the sentence added at the end of the comment of each of the two cases: `On Linux the answer (c) is allowed as well.`

swapped-9, the plan of case 44, in the test `case_44_two_files_themselves_under_one_name_give_one_file_and_no_error` and its `round_of_case_44`: `t/x` is `file(&x, &X, 0o600)`, `t/y` is `file(&y, &Y, 0o640)`, and

```rust
Plan {
    case: 44,
    last_link: F,
    one: Entry::HardLink(y),
    other: Entry::HardLink(x),
    moves_floor: 1_000,
    answers: &[
        "(a) Ok(0600, me, 10) whose file gives ten bytes x",
        "(b) Ok(0640, me, 20) whose file gives twenty bytes y",
    ],
    // The judge of case 24 as it is at 18f3b9d: (a), (b), and `None` for everything else.
}
```

The cases 24 and 25 keep `Entry::Link` for both entries and their floor of 3 000 moves. The floor of case 44 is 1 000, because every move needs a new hard link, which is slow to make on macOS (0.56 ms a move on APFS, measured).

### 6.4 Why not otherwise

- **Not the cases 24 and 25 by hard links, with a new case for links.** Tried first and measured on macOS. A round of hard links is bound by its moves, and the wrong shape “open without waiting, look at the handle, then take the values from the path” was first caught by the hard-link form of case 25 only at call 48 871 in one of ten runs: it would pass one round of 20 000 calls. With links the same shape is caught within the first hundred calls. Two files by hard links (case 44) catch it within the first thousand.
- **Not a test that hides the answer**, for instance by keeping the inode of every replaced link alive. That would build the unchecked mechanism of 3.4 into a frozen test; if the mechanism is wrong, the one Linux run of the publish fails again.
- **Not the same number of rounds on both systems.** With 10 rounds the four cases took 16.3 s together on macOS, against 3.0 s with 2 rounds and 1.1 s today.

## 7. Statements

After the task these hold.

The function:

- **F1.** `open_regular`, its types and its signature are those of 135. Of the files under `crates/`, only `crates/pero-platform/src/open.rs` differs from main 18f3b9d, and only by the lines of section 5, which are lines of a documentation comment.
- **F2.** The documentation comment of `open_regular` holds the new text of section 5, character for character.
- **F3.** When the system hands the function a handle of a folder for a path that names a regular file, the call is `NotRegular` with the path that was given and the kind `Folder`, the handle is closed, and nothing is handed out (O6 and V4 of 135). The unit test of case 28 of 135 holds this and is unchanged.

The swap cases:

- **S1.** Case 24. On macOS every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. On Linux every answer is (a), (b) or (c) `NotRegular` with the kind `Folder` and the path `t/p`. The answer (c) need not come.
- **S2.** Case 25. On macOS every answer is (a) the file of S1 (a), or (b) `NotRegular` with `NamedPipe` and the path `t/p`. On Linux every answer is (a), (b) or the (c) of S1. The reader of every round ends.
- **S3.** Case 43. Its entries, its answers and its floor of 2 000 moves are those of 135, on both systems.
- **S4.** Case 44. `t/x` and `t/y` are the files of case 24, each comes under the name `t/p` as a new hard link, the call is with `Follow`, and every answer is (a) or (b) of S1, on both systems. Its floor is 1 000 moves.
- **S5.** The answer (c) is that one shape and nothing wider: the variant `NotRegular`, the kind `Folder`, the path equal to `t/p` byte for byte. Every other answer that 135 did not allow fails its case on both systems, and (c) fails the cases 24 and 25 on macOS and the cases 43 and 44 everywhere.
- **S6.** A swap case is `rounds_of_a_case()` rounds, one after the other: 20 where `Platform::current()` is `Linux`, 2 where it is `Macos`. Each round makes its own temporary folder and its own entries and waits with its own call of `wait_for`. The first round that fails fails the test, and no later round runs.
- **S7.** A round ends as in 135: by the first answer that is not allowed; when the swapper has ended; or by its floors, which are at least 20 000 calls, at least the floor of moves of the case, and each of (a) and (b) seen at least once. A failing round writes the lines that it wrote before.
- **S8.** A swap case of which at least one round passed writes the line of section 6.2 to standard error once, whether the test then passes or fails.
- **S9.** At the start of a round the name is `other`, brought under it by `Entry::put`: a symbolic link in the cases 24, 25 and 43, a hard link in case 44.
- **S10.** Nothing in the target sleeps, reads the time or asserts how long something took. The acceptance crate has no `cfg(target_os)` and no `unsafe`; the system is asked only through `pero_platform::Platform::current()`.

The texts of 135:

- **M1.** `tasks/135-config-secrets-open/spec.md` holds the pointer paragraph and the new texts of section 8.1, character for character, and no other line of it differs from main 18f3b9d.
- **M2.** `tasks/135-config-secrets-open/test-cases.md` holds the pointer paragraph and the new texts of section 8.2, character for character, and no other line of it differs from main 18f3b9d.
- **M3.** The new texts hold from the merge of 026. Until then the old texts hold; nothing is built on either in between (section 10).

Proof and publish:

- **P1.** On macOS the target `platform_open` passes with 28 tests, 20 times in a row, and every run prints the four lines of S8 with `2 of 2 rounds passed`.
- **P2.** In the check of the pull request on Linux the target passes with 28 tests and prints the four lines with `20 of 20 rounds passed`. The developer session that publishes the task copies the four lines into `notes.md` and into its report, with the number of times (c) came in the cases 24 and 25.
- **P3.** A failure of a swap case that names an answer, in that run or in any later one, is a finding and is not rerun. Section 9.3 says for each answer what it means and what follows.

The workspace:

- **W1.** The task changes these files and no other: the three files of section 6; `crates/pero-platform/src/open.rs`; `tasks/135-config-secrets-open/spec.md` and `test-cases.md`; this task folder; and the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`, which the design wrote. `Cargo.toml`, `Cargo.lock`, the manifests of the crates and `CLAUDE.md` are unchanged. If the main session adds the step of section 13, point 2, to `.github/workflows/check.yml` on this branch, that step is the only difference of that file.
- **W2.** `scripts/check.sh` passes, and the lint for the target of the other system passes (case 38 of 135). Every acceptance target other than `platform_open` is unchanged.

## 8. Amendments of 135

The developer makes these changes and no other in the two files. A code block holds exact text: a whole paragraph, list item or table row, which is one line of the file, or, where the words above the block say so, one or two sentences of such a line. “Old” is the text at main 18f3b9d, and every old text stands exactly once in its file (checked by a script of this design, `notes.md`). Typographic quotation marks are part of the texts.

**From when.** The new text holds from the merge of 026. Until then the old text holds. Nothing is built on either in between: no task that calls `open_regular` writes its acceptance tests before 026 is merged (section 10).

### 8.1 `tasks/135-config-secrets-open/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the line `Design iteration 2.` (line 3), with an empty line before and after it:

```text
Task 026-platform-open-swap-answer changed statements of this specification after the first failure of the target `platform_open` on Linux (run 52703623407 of the pull request check, the cases 24 and 25), without a change of the function, of a type or of a signature. Changed: K5; W5; in section 7, point 3 of “From the handle”, the first paragraph of “What the count shows” and T4; in section 11, the notes for 136 and for 115; one new point in section 12; and the row of `rename(2)` in section 14. The old and the new text of each stand in section 8 of `tasks/026-platform-open-swap-answer/spec.md`. This file holds the new text, and it holds from the merge of 026.
```

**(b) K5** (line 179). Old:

```text
- K5. When the path comes to name something else during the call, an error may be the one of the entry before or of the entry after, and for a failed open the kind in `NotRegular` may be that of an entry that was not the one the open met. One instance has a case (43): with `Refuse`, when the open meets a link and the question of O7 then meets a regular file, the call is `Io` with the error of the open. That is the error of the system for a link that may not be followed, and it has the number that the system gives for a link in a circle. An `Ok` is never touched by any of this (V4, L2).
```

New:

```text
- K5. When the path comes to name something else during the call, an error may be the one of the entry before or of the entry after, and for a failed open the kind in `NotRegular` may be that of an entry that was not the one the open met. One instance has a case (43): with `Refuse`, when the open meets a link and the question of O7 then meets a regular file, the call is `Io` with the error of the open. That is the error of the system for a link that may not be followed, and it has the number that the system gives for a link in a circle. A second instance has cases (24 and 25), and it is the answer of neither entry: on Linux, when a symbolic link that the system follows on the path is replaced by another during the call, the system can open a folder, and the call is then `NotRegular` with `Folder` although the path names no folder before or after. It was seen in run 52703623407 of the pull request check and is not explained (026, section 3). Where no symbolic link on the path is replaced during the call, an error is the one of the entry before or of the entry after (case 44). An `Ok` is never touched by any of this (V4, L2). (Text of 026: the second instance and the sentence on a path without such a link.)
```

**(c) W5** (line 222). Old:

```text
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5; that of `open_regular` names N3 and the first point of section 12, and that of `mode()` names H5.
```

New:

```text
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5; that of `open_regular` names N3, the first point of section 12 and the point of section 12 on a link that is replaced, and that of `mode()` names H5. (Text of 026: the point on a link that is replaced.)
```

**(d) Section 7, point 3 of “From the handle”** (line 243). Old:

```text
3. By number, through the interface: a thread gives the path to one of two entries in turn, while another calls again and again (the cases 24, 25 and 43, with the convention “The swap” of `test-cases.md`). The entries are two files in case 24, a file and a named pipe in case 25, and in case 43, which calls with `Refuse`, a file itself and a symbolic link to another file. Every answer must be one that the case allows. In case 24 that is the mode, the size and the bytes of one and the same file. In case 25 it is that file or `NamedPipe`, and every call returns. In case 43 it is the file itself, `Link` or the one `Io` of K5, and never an `Ok` of the file behind the link. A correct function cannot fail these cases, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step. A function that asks the path and then opens it, or opens it and then asks the path, fails them by number. The precedent is case 84 of 014, a writer that is ended at a moment nobody chose.
```

New:

```text
3. By number, through the interface: a thread gives the path to one of two entries in turn, while another calls again and again (the cases 24, 25, 43 and 44, with the convention “The swap” of `test-cases.md`). The entries are two files in case 24, a file and a named pipe in case 25, and in case 43, which calls with `Refuse`, a file itself and a symbolic link to another file. In the cases 24 and 25 each entry comes under the name by a symbolic link; in case 44 the entries are the two files of case 24, and each comes under the name itself, by a hard link. Every answer must be one that the case allows. In case 24 that is the mode, the size and the bytes of one and the same file. In case 25 it is that file or `NamedPipe`, and every call returns. In case 43 it is the file itself, `Link` or the one `Io` of K5, and never an `Ok` of the file behind the link. In case 44 it is the mode, the size and the bytes of one and the same file, and nothing else on either system. On Linux, and only there, the cases 24 and 25 allow one answer more, `NotRegular` with `Folder`: the second instance of K5, an answer of the system for a link that is replaced while it is followed, which need not come. Apart from that answer a correct function cannot fail these cases, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step. A function that asks the path and then opens it, or opens it and then asks the path, fails them by number. The precedent is case 84 of 014, a writer that is ended at a moment nobody chose. (Text of 026: case 44, how the entries of the cases 24 and 25 come under the name, the answer of Linux, and the words “Apart from that answer”.)
```

**(e) Section 7, “What the count shows”** (line 247). Only the first two sentences of the paragraph change; the rest of the paragraph, from “The probe of iteration 2 holds”, stays as it is. Old, the first two sentences:

```text
**What the count shows.** A round of a swap ends when the reader has made 20 000 calls, the name was moved 3 000 times and the reader has seen both entries; in case 43 the floor is 2 000 moves, because every second move needs a new hard link, which is slow to make. A round ends at once at the first answer that is not allowed.
```

New, in their place:

```text
**What the count shows.** A round of a swap ends when the reader has made 20 000 calls, the name was moved 3 000 times and the reader has seen both entries; in case 43 the floor is 2 000 moves, because every second move needs a new hard link, which is slow to make, and in case 44, where every move needs one, it is 1 000. A round ends at once at the first answer that is not allowed. A case is several such rounds, one after the other, each in a temporary folder of its own and with a wait of its own: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says; and a case writes the numbers of the rounds that passed in one line to standard error. (Text of 026: the floor of case 44 and the two clauses on the rounds. What follows, and the table, are of iteration 2 and of single rounds on macOS; what was measured with the rounds is in section 9 of the specification of 026.)
```

**(f) T4** (line 276). Old:

```text
- T4. Both systems run every case. The acceptance crate uses no `cfg(target_os)` and no `unsafe`. No case expects different things of Linux and of macOS.
```

New:

```text
- T4. Both systems run every case. The acceptance crate uses no `cfg(target_os)` and no `unsafe`. No case expects different things of Linux and of macOS, with one exception: on Linux the cases 24 and 25 allow the answer `NotRegular` with `Folder` (K5), and a swap case is 20 rounds there and 2 on macOS. A test that must know the system asks `pero_platform::Platform::current()`. (Text of 026: the exception and the last sentence.)
```

**(g) Section 11, the note for 136** (line 315). Old:

```text
- **136-config-open.** Section 10, and `draft-136.md` for its designer.
```

New:

```text
- **136-config-open.** Section 10, and `draft-136.md` for its designer. With `Follow`, a secrets file or a workflow file that is a symbolic link, or that lies behind one, can on Linux be answered `NotRegular` with `Folder` in the instant in which that link is replaced (K5). A caller reports it as the refusal it is and keeps nothing of it; its next read is right. The draft cases 105 to 107 move a link under a reader and allow two answers: on Linux they can meet this answer, so 136 allows it there, as the cases 24 and 25 do, or moves the files themselves by hard links, as case 44 does. (Text of 026: everything after the first sentence.)
```

**(h) Section 11, the note for 115, its second point** (line 320). Old:

```text
  - A link at the place of a log is not always `NotRegular` with `Link`. When the path is given to another entry during the call, a link can be `Io` with the error of the system for a link that may not be followed (K5, case 43). So 115 takes only an `Io` of the kind `NotFound` as “the log is missing”, and every other `Io` as an error.
```

New:

```text
  - A link at the place of a log is not always `NotRegular` with `Link`. When the path is given to another entry during the call, a link can be `Io` with the error of the system for a link that may not be followed (K5, case 43). So 115 takes only an `Io` of the kind `NotFound` as “the log is missing”, and every other `Io` as an error. The second instance of K5, a folder for a link that is replaced, cannot come from the place of the log itself, because `Refuse` never follows a link there; links in the folders above are followed (L3), and nothing replaces one of those while the daemon runs. (Text of 026: the last sentence.)
```

**(i) Section 12, a new point** directly after the point that begins “**The kind in an error can be that of another entry**” (line 335):

```text
- **On Linux a link that is replaced while it is followed can be answered as a folder.** While a symbolic link on the path is being replaced by another, the system was seen to open a folder, and the call is then `NotRegular` with `Folder` although the path names no folder before or after (K5; the cases 24 and 25). It was seen twice in one run of the pull request check, in about 28 000 calls, and never on macOS; the cause is not established (026, section 3). It is a refusal: nothing is handed out, and the next call is right. Whether the system can in that instant open another regular file than the one the link leads to is not known: no test met it, and the function could not tell, because C1 is about the file that the system opened. Who replaces the file itself by a rename, and not a link to it, meets none of this (case 44). (Text of 026.)
```

**(j) Section 14, the row of `rename(2)`** (line 367). Old:

```text
| A symbolic link, and a hard link, can be renamed over another entry in one step, and a lookup of the name never fails meanwhile | `rename(2)` | 24, 25, 43 |
```

New:

```text
| A symbolic link, and a hard link, can be renamed over another entry in one step, and a lookup of the name never fails meanwhile. (Text of 026: run 52703623407 showed this wrong for a symbolic link that is followed while it is replaced: the open gave a folder in the cases 24 and 25. The row stands for a link that is not followed and for a hard link.) | `rename(2)` | 24, 25, 43; for hard links alone, 44 |
```

### 8.2 `tasks/135-config-secrets-open/test-cases.md`

**(a) The pointer paragraph.** A new paragraph directly under the paragraph that begins `Design iteration 2. The statement numbers refer to` (line 3), with an empty line before and after it:

```text
Task 026-platform-open-swap-answer changed cases of this file after the first failure of the target `platform_open` on Linux: the sentence on the cases of kind A below, the short form of T4, the convention “The swap”, the cases 24 and 25, a new case 44 of kind A, case 39, and the sections “What only one system can check”, “Coverage” and “Count”. The old and the new text of each stand in section 8 of `tasks/026-platform-open-swap-answer/spec.md`. This file holds the new text, and it holds from the merge of 026.
```

**(b) The cases of kind A** (line 5). The third sentence of the paragraph. Old:

```text
Case 43 was added in iteration 2 and is of kind A, so the cases of kind A are 1 to 26 and 43.
```

New:

```text
Case 43 was added in iteration 2 and case 44 by 026, and both are of kind A, so the cases of kind A are 1 to 26, 43 and 44.
```

**(c) The short form of T4** (line 24). Old:

```text
- Both systems run every case; no case expects different things of them, and the acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
```

New:

```text
- Both systems run every case; no case expects different things of them, with the one exception of T4, which is of 026: the answer of Linux in the cases 24 and 25, and the number of rounds of a swap case. The acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
```

**(d) The convention “The swap”** (lines 44 to 52). The points that change, each old and new; the other points stay.

Line 44, old and new:

```text
- **The swap** of the cases 24, 25 and 43, between two entries `one` and `other` under the name `t/p`:
```

```text
- **The swap** of the cases 24, 25, 43 and 44, between two entries `one` and `other` under the name `t/p` (the text of 026 in this convention: case 44, how a round starts, the sentence on what the system opens through a link, and the point on the rounds):
```

Line 45, old and new:

```text
  - At the start `t/p` is a symbolic link to `other`.
```

```text
  - At the start `t/p` is `other`, brought under the name as the swapper brings it: by a symbolic link, and in case 44 by a hard link.
```

Line 46, old and new:

```text
  - The swapper is a thread that, until a flag tells it to stop, does these two steps in turn, first for `one` and then for `other`: it makes `t/next`, then `rename(t/next, t/p)`; after each rename it adds 1 to a counter, the moves. `t/next` is a new symbolic link to the entry, `symlink(entry, t/next)`. Only for `one` of case 43 it is a new hard link of the entry, `std::fs::hard_link(entry, t/next)`, so that the name is the file itself. So the name leads to `one` and to `other` in turn, and at every moment to one of the two: a rename puts the new entry in the place of the old one in one step. The name never goes from one hard link of a file to another hard link of the same file, which a rename leaves undone. When a step fails, the swapper ends and keeps the error.
```

```text
  - The swapper is a thread that, until a flag tells it to stop, does these two steps in turn, first for `one` and then for `other`: it makes `t/next`, then `rename(t/next, t/p)`; after each rename it adds 1 to a counter, the moves. `t/next` is a new symbolic link to the entry, `symlink(entry, t/next)`. For `one` of case 43 and for both entries of case 44 it is a new hard link of the entry, `std::fs::hard_link(entry, t/next)`, so that the name is the file itself. So the name is `one` and `other` in turn, and at every moment one of the two: a rename puts the new entry in the place of the old one in one step. What the system opens through a symbolic link in the instant in which it is replaced is another matter (specification, K5): that is why the cases 24 and 25 allow one answer more on Linux, and case 44 none. The name never goes from one hard link of a file to another hard link of the same file, which a rename leaves undone. When a step fails, the swapper ends and keeps the error.
```

Line 47, its first sentence, old and new:

```text
  - The reader is a thread that makes the call of the case again and again: `open(t/p, F)` in the cases 24 and 25, `open(t/p, R)` in case 43.
```

```text
  - The reader is a thread that makes the call of the case again and again: `open(t/p, F)` in the cases 24, 25 and 44, `open(t/p, R)` in case 43.
```

Line 48, its sentence on the floor, old and new:

```text
The floor is 3 000 moves in the cases 24 and 25, and 2 000 in case 43, where a hard link is slow to make.
```

```text
The floor is 3 000 moves in the cases 24 and 25, 2 000 in case 43, where a hard link is slow to make, and 1 000 in case 44, where every move needs one.
```

A new point directly after the point that begins “Whenever the case fails, its output names the numbers of the reader” (line 51):

```text
  - A case is `rounds_of_a_case()` rounds of this kind, one after the other: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says. Each round has a `t`, entries and a wait of its own, and the first round that fails fails the case. When the case ends, by passing or by a round that fails, and at least one round has passed, it writes one line directly to `std::io::stderr()`: `platform_open: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times <answer>, …`, with the sums over the rounds that passed and one count for each allowed answer of the case.
```

**(e) The paragraph under “A path that is given to another entry while it is opened”** (line 104). Old:

```text
These three cases cannot fail for a correct function: the entries are never changed, only the name moves, and a rename is one step. What they catch is a matter of number (specification, section 7). Case 43 has its number because it was added in iteration 2.
```

New:

```text
These four cases cannot fail for a correct function, apart from the one answer of Linux that the cases 24 and 25 allow: the entries are never changed, only the name moves, and a rename is one step. What they catch is a matter of number (specification, section 7). Case 43 has its number because it was added in iteration 2, and case 44 because 026 added it.
```

**(f) Case 24** (line 108). Old:

```text
| 24 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. No error, and no `Ok` with the mode of one file and the size or the bytes of the other | V4, C1, O3 | A |
```

New:

```text
| 24 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. On Linux, and only there, a third answer is allowed and need not come: (c) `NotRegular(Folder)` with the path `t/p`, the answer of the system for a link that is replaced while it is followed (K5; text of 026). No other error, and no `Ok` with the mode of one file and the size or the bytes of the other | V4, C1, O3, K5 | A |
```

**(g) Case 25** (line 109). Old:

```text
| 25 | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; the swap between `one` = `t/q` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `NotRegular(NamedPipe)` with the path `t/p`. The reader ends: a call that waited in the open of the pipe would never return, and the watchdog ends the test | N1, O2, O3, O6, V4 | A |
```

New:

```text
| 25 | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; the swap between `one` = `t/q` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `NotRegular(NamedPipe)` with the path `t/p`. On Linux, and only there, a third answer is allowed and need not come: (c) `NotRegular(Folder)` with the path `t/p`, as in case 24 (K5; text of 026). The reader ends: a call that waited in the open of the pipe would never return, and the watchdog ends the test | N1, O2, O3, O6, V4, K5 | A |
```

**(h) Case 44.** A new row directly after the row of case 43 (line 110):

```text
| 44 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x`, each of which comes under the name as a hard link, so as the file itself | The reader of the swap, with `F` | Every answer is one of two, on both systems: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. No error, and no `Ok` with the mode of one file and the size or the bytes of the other. No symbolic link is followed, so the third answer of the cases 24 and 25 is not allowed (case of 026) | V4, C1, O3, K5 | A |
```

**(i) Case 39** (line 144). In its cell “Expected”, `A failure of case 24, 25 or 43 is reported` becomes `A failure of case 24, 25, 43 or 44 is reported`. The rest of the row stays.

**(j) “What only one system can check”** (line 156). Old:

```text
Nothing. Every case runs on both systems and expects the same of both (T4). What differs is who runs the tests: the cases 6, 11, 12 (b), 22 and 23 give their verdict for an ordinary user only, and say so when they are run as the user 0 (T5). Every run of this loop is a run of an ordinary user, on both systems.
```

New:

```text
One answer: (c) of the cases 24 and 25 is allowed on Linux only, so only a run on Linux can meet it, and it need not come (text of 026). Apart from it every case runs on both systems and expects the same of both (T4). What differs besides is the number of rounds of a swap case, 20 on Linux and 2 on macOS, and who runs the tests: the cases 6, 11, 12 (b), 22 and 23 give their verdict for an ordinary user only, and say so when they are run as the user 0 (T5). Every run of this loop is a run of an ordinary user, on both systems.
```

**(k) “Coverage”.** Four rows, each old and then new.

```text
| O3 | 24, 25 and 43 by number; 30 by reading |
```

```text
| O3 | 24, 25, 43 and 44 by number; 30 by reading |
```

```text
| K5 | 43 for the one instance that a test can meet; the rest is stated as a limit |
```

```text
| K5 | 43 for the instance with `Refuse`; 24 and 25 allow the answer of Linux for a link that is replaced, and 44 holds that a path without such a link gets no third answer (026); the rest is stated as a limit |
```

```text
| V4 | 6, 7, 24, 25, 27, 28, 30, 43 |
```

```text
| V4 | 6, 7, 24, 25, 27, 28, 30, 43, 44 |
```

```text
| C1, C2 | 7, 8, 24 |
```

```text
| C1, C2 | 7, 8, 24, 44 |
```

**(l) “Count”** (line 204). Old:

```text
43 cases: 27 of kind A (1 to 26 and 43), 3 of kind U (27 to 29), 7 of kind R (30 to 36), 5 of kind C (37 to 41), 1 of kind I (42).
```

New:

```text
44 cases: 28 of kind A (1 to 26, 43 and 44), 3 of kind U (27 to 29), 7 of kind R (30 to 36), 5 of kind C (37 to 41), 1 of kind I (42). Case 44 is of 026, whose own cases, from 45 on, are in `tasks/026-platform-open-swap-answer/test-cases.md`.
```

## 9. How the fix is proven

### 9.1 On macOS, in this design

All on this Mac, in a scratch workspace under `target/design1-026/` that builds the frozen target with `frozen-change.diff` applied, against a stand-in of `pero_platform` that calls the real `open_regular` or, on request, a wrong shape of it. The numbers are in `notes.md`.

- The changed target builds without a warning and is clean under `cargo clippy --all-targets -- -D warnings` with the `clippy.toml` of the worktree and under `rustfmt --check`.
- With the real function the four swap cases passed 30 of 30 runs side by side (240 rounds), in 2.9 to 4.2 s a run, and again in 5 of 5 runs of the whole target (40 rounds more); the answer (c) was counted 0 times, as it must be on macOS, where it is not allowed. In the scratch layout two other tests of the target cannot pass, for reasons of that layout alone: case 14, because the path of its socket under the scratch folder is longer than a socket path may be, and case 26, because it reads the source of the crate by a path from the real acceptance crate. Neither file is changed. The whole target in its place is case 52.
- Wrong shapes of the function still fail, by an answer and in the first round, in every one of ten runs each: a function that takes its values from a second look at the path, with or without a wait in the open, fails the cases 24 and 44; one that never asks the handle fails 24, 25 and 44. A shape that may wait in the open of a pipe fails case 25 by the watchdog. A shape that may wait but takes its values from the handle passes 24 and 44, as it must: only case 25 can fail it.
- What macOS cannot show: the answer of Linux, its absence in case 44 there, and the branch of `folder_on_linux` that answers `Some`. That branch is held by reading (case 49) and by the one Linux run.

### 9.2 In the one Linux run of the publish

- `platform_open` passes with 28 tests (P2).
- The four lines say `20 of 20 rounds passed` and how often (c) came in the cases 24 and 25. Case 44 has passed 20 strict rounds, and case 43 its 20.
- If the step of section 13, point 2, is in the check by then, the same run prints the kernel, the file system of `/tmp` and the number of processors, and so answers the first row of 3.6.

How a rare answer is made visible in one run. In the seven runs of that day the answer came in 2 of 14 rounds that follow a link. If every such round has the same chance, about 0.14, the 40 rounds of the cases 24 and 25 show (c) at least once with a chance of about 99.8 %, and the 20 strict rounds of case 44 would catch an answer that needs no link with a chance of about 95 %. If the answer is instead a property of the host that a run gets, 1 run in 7, no number of rounds makes it visible in one run. Which of the two holds is unknown (3.5), so a run without (c) proves nothing and a run with it proves that the answer recurs.

### 9.3 What follows from the next Linux run

This holds for the run of the publish and for every later check. By the standing rule, a failure that names an answer is never rerun to make it pass.

| The run shows | What it means | What follows |
| --- | --- | --- |
| 28 passed; (c) came in case 24 or 25; case 44 strict | The answer recurs and is not one fault of one host. Consistent with D1 | Merge. The counts are in `notes.md` and in the report |
| 28 passed; (c) never came | Neither proof nor refutation (9.2) | Merge. The lines of every later check are the watch |
| Case 44 fails with `Folder`, or with any third answer | The answer needs no symbolic link. The inference of 3.4 is refuted, `rename(2)` does not hold for a hard link either or the function is at fault, and D1 is open again. The state store and the log read, which replace regular files by a rename, are then exposed (section 10) | Not merged, not rerun. The task goes back to design with the output of the run as the finding; the notes of section 10 on merged code become findings of their own |
| Case 24 or 25 fails with an error other than (c), such as `Io` with `NotFound` or `NotRegular` with another kind | A second wrong answer of the system, or a fault of the function. Nothing here predicts it for the folder of a round | Not merged, not rerun. Back to design. The expectation is not widened again without a new verdict |
| A swap case fails with an `Ok` that is not (a) or (b): the mode of one file with the bytes of the other, or a file that is neither | V4 or C1 of 135 is broken. A P0 finding against the function until shown otherwise | Not merged, not rerun. Back to design and development |
| Case 43 fails with an answer that is none of its three | The inference that a link which is not followed is safe is refuted | As for case 44 |
| (c) on macOS, in a local run or in the nightly run | The answer is not allowed there: the case fails. Either the function, or a new behaviour of macOS | A finding; a top-priority fix task |
| A round ends by the watchdog and its output shows the calls stopped | A call was held: N1 of 135 is broken | A P0 finding against the function |
| A round ends by the watchdog and its output shows all numbers still rising | The machine was too slow for the floors; the one failure that 135 allows to be rerun | Rerun once, and recorded, as `CLAUDE.md` says of a flaky test |

### 9.4 Unproven after the merge, and who watches

- Unproven: the cause; that the answer needs a link that is followed (by inference, and by 20 strict rounds a run); that `Folder` is the only wrong answer; that the system never opens another regular file (3.5).
- The watch: every later run of the check prints the four lines. The developer session that publishes a task reads them when a check is red. A failure that names an answer is a finding by the standing rule, with section 9.3 as the table of what it means. The first run after the merge in which (c) is counted is worth a line in the report of the main session, because it settles the first row of 9.3.

## 10. Notes for other tasks

Notes, not scope. Nothing here is built by this task.

- **Merged code that reads a name which a rename replaces.** The state store and `write_atomic` replace regular files by a rename, and the log read of 112 reads a regular file that is appended to. No symbolic link is replaced, so what they rest on is the promise of `rename(2)` for the file itself, which case 44 now runs on Linux in every check. If case 44 ever gets a third answer, these are exposed (9.3).
- **`pero-config` as merged: the secrets read of 132 and `WorkflowFile::read` of 134.** Both look at the path with links followed and then open it. When the path is a symbolic link, or lies behind one, and that link is replaced in that instant, the look or the open can on Linux meet a folder: a refusal of that one read, never a grant. A clone that a `git checkout` rewrites is not read atomically in any case, and the reload keeps the last valid version.
- **136-config-open.** The interface of `open_regular` does not change, so the design of 136 may start before 026 is merged. Its acceptance tests (step 2a) are written only after the merge, because the texts of 135 they are written against change with it. What its design must take in:
  - `NotRegular` with `Folder` for a secrets file or a workflow file can be the answer of Linux for a link that is being replaced. It is reported as the refusal it is, nothing of it is kept, and the next read is right. Whether the caller calls once more after such an answer is its decision; the function does not (D2).
  - Its draft swap cases 105 to 107 (`tasks/135-config-secrets-open/draft-136.md`) move a link, `EF(prod)` or `pero/a.yaml`, under a reader and allow two answers. On Linux they can meet the third. They allow it there, as the cases 24 and 25 do, or they move the files themselves by hard links, as case 44 does; a wrong shape is caught faster with links (6.4).
  - The unknown of 3.5 is about a secrets file that is a link: if the path of what the link leads to, cut short, is the path of another file that the daemon’s user owns with a mode that passes, that file could be read in the instant in which the link is replaced. The owner check and the mode check of 136 are made on the handle, so they hold for whatever file the system opened. What the documentation of 232 and 302 should say: replace the secrets file itself by a rename, and do not replace a link to it while the daemon runs.
- **115-state-log-open.** With `Refuse` the link at the last component is never followed, so the answer cannot come from the place of the log. Links in the folders above are followed; nothing replaces one of those under a running daemon. The new sentence of 8.1 (h) says so.
- **018-platform-mode-nofollow.** It opens nothing and follows no link at the last component. If it writes a test that replaces an entry under a call, it replaces the entry itself, by a hard link or a regular file, and not a link that is followed.
- **Every later task that tests a swap.** A name that is a followed symbolic link and is replaced by a rename can be a folder for an instant on Linux. A strict test moves the entries themselves.
- **The main session.** The three files of section 6 are frozen files of 135; after step 2a of this task their recorded commit is that of 026.

## 11. Files

| Who | Files |
| --- | --- |
| The acceptance test author, step 2a | `tests/acceptance/tests/platform_open/main.rs`, `support/swap.rs`, `swapped.rs`, with the changes of section 6; the list of the tests in `notes.md` |
| The developer, step 3 | `crates/pero-platform/src/open.rs`, the comment of section 5; `tasks/135-config-secrets-open/spec.md` and `test-cases.md`, the texts of section 8; `notes.md` |
| The design | `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md` in this folder; the section `## 026-platform-open-swap-answer` of `docs/open-questions.md` |

The crate that the task owns is `pero-platform`. The acceptance target `platform_open` is the target of that crate’s open.

## 12. Dependencies and split

No new dependency: the acceptance crate already depends on `pero-platform` and on `tempfile`. No split: 225 added and 36 removed lines of test code, 5 lines of a comment in the crate, and the texts of 135, in one pull request.

## 13. Assumptions, and what is for the person

Each is also in `docs/open-questions.md`, under `## 026-platform-open-swap-answer`.

- A1. The answer `Folder` is an answer of Linux for a symbolic link that is replaced while it is followed, and not a fault of the function (D1). By reading and elimination; not reproduced.
- A2. The function does not change; in particular it does not open a second time (D2).
- A3. The cases 24 and 25 allow the third answer on Linux only, and exactly that answer (D3).
- A4. A new strict case 44 moves two files by hard links (D4).
- A5. A swap case is 20 rounds on Linux and 2 on macOS, and prints its numbers in every run (D5, D6).
- A6. No new unit test: the unit test of case 28 of 135 is the double for a folder handle (D9).
- A7. The amendments of 135 hold from the merge of 026 (D8).
- A8. The design of 136 may start before the merge of 026; its acceptance tests may not (section 10).

For the person:

1. **A Linux host settles the cause in minutes.** A Linux machine, a virtual machine or a running container tool, on which the checks of 3.6 can be run. Or one approved push of a branch that only measures.
2. **A step in the check job that prints the runner.** For the main session, which owns CI: before `scripts/check.sh`, a step that runs `uname -sr`, `nproc` and `findmnt -T /tmp`. The logs lack all three, and the file system alone answers the first row of 3.6. It is most useful on the branch of 026 before the publish, because that run is the one Linux run this task gets; W1 allows it.
3. **Whether the function should open again after a `Folder` answer through a link.** Rejected here (D2). It would make the refusal rarer and would not remove it.
4. **A check of the kernel sources named in 3.4**, by someone who has them: whether `pick_link` reads the body of a link without a hold on the inode, and whether `ext4_evict_inode` erases the body of a short link.
5. **The unknown of 3.5 for a secrets file that is a link.** If the mechanism is right, a link that is replaced under a running daemon could for an instant be read as another file whose path is a prefix of the link’s target. Whether a secrets file may be a symbolic link at all (132, D7 says yes) is a decision of 136 and of the person; this task changes nothing about it.
