# 035-platform-open-slash-macos-26: specification

Design iteration 1.

A top-priority fix for a failure of merged code. In one run on a runner with macOS 26, `pero_platform::open_regular` with `LastLink::Refuse`, given the path of a symbolic link to a regular file followed by `/`, handed out the regular file behind the link. The specification of the function (135, L2 and K1) says that such a path never gives a file. The design finds that the function has nothing of its own behind that promise: it rests on the system refusing the path, and that system did not. The remedy is in the function: a path that asks for a folder gets no file, decided by the text of the path and by what the opened handle is, whatever the system answers. No frozen line changes; the task adds one acceptance target.

## 1. Scope

The board line: part “Platform” (crate `pero-platform`). In the macOS run 53032967790 on the branch of 028 (macOS 26.7.3; 028 changes only a comment in `open.rs`) the frozen target `platform_open` of 135, 026 and 034 failed in `links::case_15`: `open_regular` with `LastLink::Refuse` on the path of a link to a regular file followed by a slash answered `Ok` with the file behind the link, where `NotADirectory` is expected. No name is replaced in that case. It passed on the same system in runs 53028432763 and 53008539593, on macOS 27 and on Linux. Its design says what it means for the readers of secrets and workflow files, the cause as far as it can be known, the remedy, the frozen lines that change, and the condition of the merge.

In scope:

- What the failure means and its level (section 3), and the cause as far as it can be known without that system (section 4).
- A change of `open_regular`: a path that asks for a folder never gives a file (sections 5 to 8).
- A new acceptance target, `tests/acceptance/tests/platform_open_slash/`, with a case that asks the system itself and prints what it counted (section 9).
- The texts of 135 that the change makes untrue (section 11).
- The condition of the merge: one run of the workflow `check-macos` on the pushed branch (section 13).

Out of scope:

- Every frozen test. No line under `tests/acceptance/` that exists on main changes (section 10).
- The public interface of 135: no type, variant, field or signature changes.
- The unit test of 028 that failed in the same run (its case 53): that is the finding of 028.
- The walk of `pero-config` and the walk of 028: neither gives the function a path that asks for a folder (3.2).
- The text of a symbolic link that the system follows for a call with `LastLink::Follow`: a known limit (section 16).
- `set_socket_mode` of 018, the second function of the crate that is given a path with a `/` at its end and judges it by one answer of the system. By the reading of section 4 it has the same exposure; nothing of it was seen. The design proposes a task for it and does not change it here (D16, sections 14 and 15).
- A search of the whole product for questions to the system that end in `/` (section 14).

## 2. What happened

Read from the log of the run, from the frozen test and from the code. `<temporary folder>` stands for the temporary folder of the case on the runner.

- **H1.** Run 53032967790 of the workflow `check-macos`, on the branch `task/028-platform-link-walk` at 5dbc296, started by the publish session of 028. The job names the image `macos-26-arm64`, version 20261215.0569.1; the target `config_link_premise` wrote in the same log `config_link_premise: system macos, version 26.7.3, build 25G342, 3 processors`.
- **H2.** That branch holds main 723da82 and changes three lines of the documentation comment of `open_regular`. The code of `crates/pero-platform/src/open.rs` and of `crates/pero-platform/src/sys/` that the run built is the code of main.
- **H3.** The target `platform_open` ended with `test result: FAILED. 30 passed; 1 failed`. The failed test is `links::case_15_a_link_to_a_regular_file_is_followed_or_refused`, with the message `case 15: open(t/l/, R) behind a link to a regular file: expected Io with the kind NotADirectory, got Ok(OpenedFile { file: File { fd: 5, path: "<temporary folder>/real", read: true, write: false }, mode: 416, owner: 501, size: 4 })`.
- **H4.** The case (`tests/acceptance/tests/platform_open/links.rs`) writes `t/real` with four bytes and the mode `0o640`, makes the link `t/l` with the text `<temporary folder>/real` and the link `t/ll` to `t/l`, and calls `open(t/l, F)`, `open(t/ll, F)`, `open(t/l, R)`, `open(t/ll, R)`, then `open(t/l/, R)` and `open(t/l/., R)`. The first four calls passed in this run: the case failed at the fifth, the first with a `/` at the end, and the sixth was not made. The mode 416 is `0o640`, the size is 4 and the handle names `…/real`: the system opened the regular file behind the link.
- **H5.** Nothing is replaced in the case. One thread makes the entries once and then calls.
- **H6.** The test program of the target started at 20:29:57.687 UTC and the case had failed by 20:29:57.720, 33 milliseconds later. The 31 tests of the target run in threads of one process, on 3 processors, each in a temporary folder of its own below the same folder of the user.
- **H7.** In the same run: case 16, `t/ld/` and `t/ld/.` behind a link to a folder with `Refuse`, passed; case 21, `t/f/` on a regular file without a link, passed; case 43, which calls with `Refuse` on a name that is a file itself and a link to another file in turn, made 183 532 calls and got 7 225 times the file itself, 175 992 times `Link` and 315 times the `Io` of K5 of 135, and never the file behind the link. Case 15 of the target `platform_mode` (018), which gives `set_socket_mode` the paths `t/ls/` and `t/ls/.` behind a link to a socket, passed, as in the two runs before (section 14). The unit test of `pero-config` that calls `open_regular` with `Follow` for paths with a `/` at the end (case 41 of 136) passed. Cargo named two targets as failed: `platform_open`, and the unit tests of `pero-platform` with the case of H9.
- **H8.** Case 15 passed on the same image and release in the two runs before: 53028432763 (branch of 139, the whole check green) and 53008539593 (branch of 034). It passes on the Mac of the loop, macOS 27.3.1, and on Linux. So it failed once in three runs on that system, with unchanged code of the function.
- **H9.** In the same run a unit test of 028 failed (its case 53). That is the finding of 028 and no part of this task.

## 3. What it means, and the level

### 3.1 What the function promised

135, L2: “`Refuse`: the open itself does not follow a link at the last component (O2 d), so no `OpenedFile` is ever what such a link leads to, whatever the path names at that moment. A path that ends in `/` or `/.` does not have the link as its last component: the system resolves it through the link, and such a path can only reach a folder, never an `OpenedFile` (K1).” K1 has the row: a path that ends in `/` or `/.` behind a link to a regular file is `Io` with the kind `NotADirectory`, for `Follow` and for `Refuse`.

So the link in `t/l/` is not “a link at the last component”: by L2 the system resolves it, and `O_NOFOLLOW` does not apply to it. What `Refuse` asks of the open itself held in the failing run (H4, H7). But L2 promises more than that: such a path “can only reach a folder, never an `OpenedFile`”. The function handed out an `OpenedFile` for it. **The promise is that of the function, it rested on the system alone, and the system did not keep it.** For a caller the result is the one that `Refuse` exists to exclude: it asked for no link to be followed and got the file behind a link.

The frozen case is right. It states L2 and the row of K1, and the answer of the run contradicts both. It is no case that the documented contract leaves to the system: the contract names the answer.

### 3.2 Who can reach it

| Caller | The path it gives | Can the path ask for a folder? |
| --- | --- | --- |
| `open_step` in `crates/pero-config/src/links.rs`: the only caller of `open_regular` in the product. The read of the secrets file, the read of a workflow file (136) and the scan (137) go through it, with `Refuse` | The walked path. The walk builds it from the root, name by name (`with_name`); it has resolved every `.`, every `..`, every empty part and every link itself | No. It ends in a name. The one walked path that ends in `/` is `/` itself, and the look in front of the open refuses it as a folder. A path of an operator that ends in `/` or `/.` reaches the walk as a mark, which the walk asks of the system as `<walked path>/.`, never with a `/` at the end |
| `open_walked` of 028, not merged | `WalkedPath::path()`, with `Refuse` (its A2). By its P2 that path ends with `/` only when it is `/` | No |
| 115-state-log-open, waiting | The path of a log below the data root, built by the state store from names | Not as 135 describes it; its design decides |
| A call with `LastLink::Follow` | No caller in the product. One unit test of `pero-config` (case 41 of 136) calls it, also with paths that end in `/` | Only in that test |

So on main today **no secrets file and no workflow file can be read through a link that must be refused**, with any path that an operator can configure: the two reads never give the function a path that asks for a folder, and for a path that does not, `O_NOFOLLOW` held (H7). The paths that would do it are `<a link to a regular file>/`, with one or more slashes, given to `open_regular` unchanged by a caller that relies on `Refuse`. There is no such caller.

### 3.3 The level

**P1.** The function contradicts its specification (135, L2 and K1). It is not P0: no refusal that guards a secret or a workflow file can be passed in the product, because nothing in the product gives the function such a path. It would be P0 in the first caller that passed the path of an operator on unchanged. The function is public, and its comment promised the answer; so the fix belongs in the function and not in a rule for its callers.

## 4. The cause

Nothing in the loop runs macOS 26: the Mac runs macOS 27.3.1 and Docker runs Linux. No role session starts a workflow in the design step. So this section keeps apart what the log shows, what was read in published sources, what is deduced, and what is not known.

### 4.1 Read from the log

- The call `open` of the system, for the path `t/l/` and with `O_NOFOLLOW`, returned a handle of the regular file `t/real` (H3, H4). The function builds an `Ok` only from a handle that the open returned and that says it is a regular file (`look`, R3 of 135).
- No name was replaced (H5), so this is none of the instances of K5 of 135.
- A link at the last part of a path without a `/` behind it was not followed with `Refuse` in the same run (H4, H7).
- The same call was refused with `NotADirectory` in two other runs on the same image (H8).

### 4.2 Read from the published sources of the system

The kernel of macOS is published as XNU. The newest tag of the line of macOS 26 that is published is `xnu-12377.121.6`; the design read it, and the same places in `xnu-11417.140.69` of the line before. Which tag the build 25G342 of the runner has is not known, and no source of macOS 27 is published.

1. `bsd/vfs/vfs_cache.c`, `cache_lookup_path`: when the last part of the path that is being looked up is followed by slashes, they are cut off and the flag `NAMEI_TRAILINGSLASH` is set.
2. `bsd/vfs/vfs_lookup.c`, `lookup_handle_found_vnode`: a symbolic link is followed when the caller asked for it, or the flag is set, or the next character is `/`. So `t/l/` is followed in spite of `O_NOFOLLOW`, as L2 says.
3. `lookup_handle_symlink`: the text of the link takes the place of the path, and the lookup starts again. The flag stays set.
4. `lookup_handle_found_vnode`, under the comment “Check for bogus trailing slashes”: when the flag is set and the entry at hand is not a folder, the lookup fails with `ENOTDIR`; **otherwise the flag is cleared**. This runs for every entry that this function is given, also for a folder in the middle of the text of the link.
5. `cache_lookup_path` resolves by itself the parts that it finds in the name cache, and it hands a part to the longer way, which ends in the function of point 4, when the name is not in the cache, when the right to search the folder is not cached for this user, at a mount point, and in some other cases.
6. `bsd/vfs/vfs_subr.c`, `vn_authorize_open_existing`: for an entry that is not a folder the open fails with `ENOTDIR` when the flag is still set.

Both tags have the same logic in these places.

### 4.3 Deduced

For `t/l/` the flag is set at `l`. The text of the link, an absolute path of many parts, is then looked up with the flag still set. When every folder of that text comes from the name cache, the file at its end reaches point 4 with the flag set and is refused: the answer of the two runs that passed. When one folder of the text goes the longer way, point 4 clears the flag at that folder; the file at the end is found with no flag, point 6 has nothing to refuse, and the open returns the file: the answer of the run that failed.

- By this reading the fault is one of the system: its check for a `/` behind something that is not a folder is lost on the way through the text of a link. It does not depend on `O_NOFOLLOW`, and every call that takes a path has it: `open` with and without the flag, `stat` and `lstat`.
- Whether it comes depends on the state of the caches of the kernel for the folders of the text, at that moment. That fits H6 and H8: one call among the first of a process whose 31 tests each make a folder below the same folder, wrong once in three runs.
- By the same reading these are not affected: a path whose last part is `.` or `..` behind the link (`t/l/.`: no flag is set, and the dot is looked up in what is not a folder); a path that ends in `/` and holds no link (`t/f/`: the entry at hand is checked at once); a link at the last part with `O_NOFOLLOW` and no `/` (it is not followed at all). The run agrees with the last two (H7); the first was not reached (H4).
- The same reading says that the text of a link can do what the path does: a link whose own text ends in `/`, leading to a second link with a text of several parts, sets the flag at the second link. That reaches a call with `Follow` whose path does not end in `/` (section 16).

### 4.4 Not known

- Whether the build of the runner has the code that was read. The reading is of a tag, not of that build.
- Which of the conditions of point 5 acted in the run. Candidates by the reading: a folder of the text whose name was not in the name cache at that moment; a folder whose cached right to be searched had been dropped, or was held for another user.
- Why macOS 27.3.1 does not show it in any staging of the design (4.5): it may be fixed there, or the stagings may not do there what the reading expects of them.
- How often it comes on the runner. On record: one call in three runs, of two such calls in a run.
- Whether other releases have it. The line before has the same logic in its published source.

### 4.5 What the design ran

On the Mac of the loop (macOS 27.3.1, arm64, an ordinary user), three programs that ask the system directly, each in a temporary folder of its own (`notes.md` has the commands and the lines). Every question about a path that ends in `/` behind a link to a regular file was answered `ENOTDIR`, in every call:

- with nothing changed between the calls, ten questions, 200 calls each: `open` with and without `O_NOFOLLOW` for `l/` and for `l/.`; `open` with `O_NOFOLLOW` for `l//`, `l/./` and `l/..`; `stat`, `lstat` and `readlink` of `l/`;
- the same ten with the folder above the target renamed before each call, and with the mode of a folder of the text set again to the mode it has before each call, in five layouts: for a link with an absolute and with a relative text, 200 rounds each; and, with no link on the path, `open` of `f/` and of `f/.` for a regular file below folders whose mode is set again;
- the shape of case 15 in a new folder for every round, 2 000 rounds, alone and beside three threads that make and remove folders in the same place: `open` of `l/` with and without `O_NOFOLLOW`, and of `l/.` with it;
- `open` of `l/` both ways, `open` of `l/.` with `O_NOFOLLOW`, `stat` and `lstat` of `l/`, 200 rounds each: with the mode of a folder of the text changed before each call; with the folder above the target renamed to a new name before each call; with a folder of the text spelled in another case; and with a link to `/dev/null`.

The ways to leave the name cache that the reading names were among them: a name that is new, and a right to search that was dropped. **The fault was not reproduced.** Nothing ran on macOS 26. On Linux the prototype of section 12 ran, and every such question was refused there as well. Neither system is macOS 26.

### 4.6 What one run on the runner has to print

A premise case in the tests of this task, as 139 and 028 have one, asks the system itself and writes what it counted to the log of the one run at publish (case 1; section 9). It asks `std::fs::metadata`, `std::fs::symlink_metadata` and `std::fs::File::open` for `t/l/`, in three stagings: the shape of the failed case, a change of the mode of a folder of the text before each question, and a rename of a folder of the text before each question.

- **The reading is confirmed** when a staging counts “a regular file” for a question with a `/`: the system gives the file where it has to refuse. When the stagings `mode` and `name` count it in every round, the path through point 4 is confirmed as well.
- **The reading is not confirmed** when all three stagings count 0. The fault of H3 stays a fact of the log; its cause stays unknown.
- Either way the remedy does not depend on the answer (D2).

## 5. Decisions

- **D1. The verdict: a fault of the function against its specification, P1; the frozen case is right.** *From:* 135, L2 and K1; `CLAUDE.md`, “Findings and limits”: P1 contradicts the specification; section 3.
- **D2. The remedy does not rest on the cause.** The cause is read and not seen (4.4). The function must hold its promise whatever the system answers for such a path, and whatever made it answer so. *From:* the task: a remedy must not rest on the system doing the same thing every time; 034, D9.
- **D3. The function itself holds that a path that asks for a folder gets no file.** Whether a path asks for a folder is read from its text: it ends in `/`, or its last part is `.` or `..`. For such a path an opened handle that is not a folder is refused and closed, and the call is never `Ok`. *From:* 135, L2 and K1, which already promise this answer; `CLAUDE.md`, “Platform module”: the differences of the systems stay in this crate, so callers are not given a rule to keep.
- **D4. The rule holds for `Follow` and for `Refuse`.** K1 has the same answer in both columns, and the fault does not depend on `O_NOFOLLOW` (4.3). *From:* 135, K1.
- **D5. `.` and `..` at the end count, and so does a path that is only `.` or `..`.** L2 and K1 name `/.` already. A path whose last part is `.` or `..` can name only a folder on any system, so the rule is the same one. By the reading these paths are not affected by the fault; the rule costs one comparison and leaves nothing to a reading. *From:* 135, L2; D2.
- **D6. The refusal is an `Io` whose source the function makes: the kind `NotADirectory`, no number of the system, one fixed text.** It is the answer that K1 names and that frozen case 15 expects. No variant is added: the error enums are not `#[non_exhaustive]`, and a new variant would break every `match` of `pero-config` and of 028 for an answer that they cannot receive. “No number” tells it from an error of the system, as the `InvalidInput` of a path with a NUL byte is told (E2 of 135), and lets a run count how often the function refused what the system had opened. *From:* `CLAUDE.md`, “Errors”; 135, E2, K1; 034, D4.
- **D7. After an open that failed, such a path is named only as a folder.** The question of O7 can be answered wrongly by the same fault (4.3). Its answer is used for one thing: `NotRegular` with `Folder` when it names a folder. In every other case the call is `Io` with the error of the open. So a path that asks for a folder has two answers on every system: `NotRegular` with `Folder`, or `Io`. *From:* 135, O7, K1; D2.
- **D8. Nothing is added to what the call asks of the system.** One open, then one question to the handle or one question about the path (O8); the flags of O2; nothing before the open (O3). No second open, no comparison of the handle with the entry, no new flag. *From:* `CLAUDE.md`, the goal of few moving parts; 135, O3, O8; 034, D2.
- **D9. The private shape is bound, so that a unit test can give the function the situation of the failure.** A private function receives the opened handle and the path. A unit test gives it a handle of a regular file together with a path text that ends in `/`: that is what the system of the runner gave the function, and the test makes it on every machine, in every run. *From:* 135, R3 and section 7, “From the handle”, point 2; `CLAUDE.md`: tests do not depend on a system that is not at hand.
- **D10. No frozen line changes; the task adds one target.** Frozen case 15 states the contract and passes with the change, on a system with the fault too (section 12). The new cases are in `tests/acceptance/tests/platform_open_slash/`: fixed rows, the function under three stagings, and a premise case that asks the system and judges no answer of it. *From:* `CLAUDE.md`, “Tests”: frozen tests change only through specification review; 139, D8 and A6, for a case that tests the system and is there for its line.
- **D11. The target writes no line of the system of its own.** The release of a run is in the line of `config_link_premise`, which is on main and in the same log, and in the set-up of the job. *From:* 034, D7.
- **D12. The limit for `Follow` is written down and not closed.** With `Follow` the system follows a link at the last part, and the function does not read the text of that link. Closing it means reading every link, which is the walk of 136 and of 028, and `Follow` has no caller in the product. *From:* 135, section 12; 034, section 15, point 2.
- **D13. Every text keeps apart what was seen and what was read.** *Seen:* one call with `Refuse`, for the path of a link to a regular file followed by `/`, returned that file, on one release of macOS, once in three runs. *Read, not seen:* the same for a call with `Follow`, for the questions `stat` and `lstat`, and for the text of a link that ends in `/`. *Not seen and not expected by the reading:* a path without a link, and a path that ends in `/.`. No text names a release that a later run could prove wrong. *From:* 034, D9.
- **D14. The amendments of 135 hold from the merge of 035**, in the way 026, 136 and 034 amended it: a pointer paragraph, the new text in place with a mark, and statements here that the files hold exactly the new texts (section 11). The developer applies them. 026 and 034 are records and are not amended. *From:* 034, D10.
- **D15. The condition of the merge is the Linux check and one run of `check-macos` on the pushed branch**, by the rules that 139 and 034 used (section 13). One green run does not show that a failure of one in three is gone; what holds the fix is D3 with D9, and section 13 says what the run can add. *From:* the task; 139, section 11; 034, section 11.
- **D16. `set_socket_mode` is not changed in this task; a task is proposed for it.** The design found it while it read the log: the function of 018 gives the system the path as it is, and on macOS it judges the entry by one `std::fs::symlink_metadata` of that path. By the reading of 4.3 that question can name the socket behind a link for a path that ends in `/`, and the function would then change the mode of that socket, where L2 of 018 says `Io` with the kind `NotADirectory`. Nothing of this was seen: the frozen case 15 of `platform_mode`, which has that shape, passed in all three runs (H7); and no code of the product calls `set_socket_mode` yet. It is another function, with a specification and frozen tests of its own (018), and the failure on record is not its: so it is a row of its own, which takes the rule of this task over (section 15), and not a second half of this pull request. Case 1 of the new target counts the very question that function asks, `symlink_metadata(l/)`, so the one run of this task says how urgent that row is (section 13). *From:* `CLAUDE.md`, “Roles and the loop”: a task fits one pull request, and a change beyond it is recorded as a task; D13.

## 6. The remedies

The recommendation is **(a)**, and the sections that follow specify it.

| | What it is | Why, or why not |
| --- | --- | --- |
| **(a)** | The function refuses by the text of the path: for a path that asks for a folder, a handle that is not a folder is closed and the call is `Io` with a `NotADirectory` of its own | Holds on every system whatever the system answers, because it reads only the text of the path and the kind of the opened handle. Adds no question to the system. Changes no answer of a system without the fault, so every frozen case stays as it is. A unit test stages the failure on every machine |
| (b) | After the open, ask the path again and compare the entry with the handle | `lstat` of the same path goes wrong in the same way (4.3), so it would have to ask a path with the slashes cut off: a second question, against O8, and a second moment at which the name can change. The swap cases 43 and 44 would then get refusals that they do not allow, which is a change of frozen tests |
| (c) | Refuse, or ask the path, before the open | Without a question the function cannot tell a folder (`NotRegular` with `Folder`) from a path that names nothing; with one, it asks before the open, against O3, and the question can be answered wrongly by the same fault |
| (d) | Open such a path with `O_DIRECTORY` | The system then checks the entry itself, and what is not a folder is never opened. But the answer still rests on the system keeping one more promise; `open_flags`, R1 and unit case 29 of 135 change; and (a) would still be needed to hold the promise by construction. It adds nothing that (a) lacks |
| (e) | Open again when the answer is `Ok` | The system can answer the same again; the failure shows that it does not do the same thing every time |
| (f) | Leave the function, write a limit, and let frozen case 15 allow `Ok` on macOS, as 026 and 034 widened the cases 24 and 25 | There the answers were refusals: nothing was handed out. Here a file is handed out through a link under `Refuse`. A limit that says so would take L2 back |

## 7. The interface

### 7.1 Public: unchanged

As 135 has it, in `crates/pero-platform/src/open.rs`, re-exported from the crate root:

```rust
pub fn open_regular(path: &std::path::Path, last_link: LastLink) -> Result<OpenedFile, OpenError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastLink { Follow, Refuse }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind { Folder, NamedPipe, Socket, Device, Link, Other }

#[derive(Debug)]
pub struct OpenedFile { /* private */ }
impl OpenedFile {
    pub fn mode(&self) -> u32;
    pub fn owner(&self) -> u32;
    pub fn size(&self) -> u64;
    pub fn into_file(self) -> std::fs::File;
}

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot open {} for reading", path.display())]
    Io { path: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("{} is {kind}, not a regular file", path.display())]
    NotRegular { path: std::path::PathBuf, kind: EntryKind },
}
```

No exit code, file format or field name is touched by this task.

### 7.2 The one new answer

For a path that asks for a folder (F2), when the system opened something that is not a folder, the call is

```rust
OpenError::Io {
    path,   // the path that was given, byte for byte
    source, // std::io::Error::new(std::io::ErrorKind::NotADirectory, NOT_A_FOLDER)
}
```

with the private constant

```rust
const NOT_A_FOLDER: &str = "the path asks for a folder and the entry is not a folder";
```

So `source.kind()` is `std::io::ErrorKind::NotADirectory`, `source.raw_os_error()` is `None`, and `source.to_string()` is exactly that text. The message of the error is the one of every `Io`, `cannot open <path> for reading`, with this source as the next link of the chain.

### 7.3 Private: bound

Three private functions and the constant, in `src/open.rs` (R6 of 135 as amended):

```rust
/// Whether the text of a path asks for a folder. Asks the system nothing.
fn asks_for_a_folder(path: &Path) -> bool;

/// The answer for a handle that the system opened.
fn opened_answer(file: File, path: &Path) -> Result<OpenedFile, OpenError>;

/// The error after an open that failed.
fn failed_answer(path: &Path, named: Option<EntryKind>, source: std::io::Error) -> OpenError;
```

- `asks_for_a_folder` reads `path.as_os_str().as_bytes()` and nothing else (F2).
- `opened_answer` calls `look(file, path)` once and asks the system nothing else. For a path that does not ask for a folder it returns what `look` returned. For a path that asks for a folder it returns what `look` returned when that is `NotRegular` with `Folder` or an `Io`, and the `Io` of 7.2 when `look` returned `Ok` or `NotRegular` with any other kind. It is the only caller of `look` outside the tests.
- `failed_answer` is given the kind that the question of O7 named, `None` when the question failed or named a regular file, and the error of the open. It asks the system nothing. It returns `NotRegular` with that kind when there is one and either the kind is `Folder` or the path does not ask for a folder; in every other case it returns `Io` with the error it was given.
- `open_regular` is the open of R4, then `opened_answer(file, path)` for a handle, and for an error the one question of O7 and `failed_answer(path, <the kind that the question named>, <the error of the open>)`.
- `look`, `not_regular` and `sys::open_flags` are unchanged, and R1 to R3 and R5 of 135 hold as they are.

The prototype of the design, which the linter passed with warnings as errors; the statements bind, not this text:

```rust
fn asks_for_a_folder(path: &Path) -> bool {
    let bytes = path.as_os_str().as_bytes();
    match bytes.rsplit(|byte| *byte == b'/').next() {
        Some(last) => (last.is_empty() && !bytes.is_empty()) || last == b"." || last == b"..",
        None => false,
    }
}

fn opened_answer(file: File, path: &Path) -> Result<OpenedFile, OpenError> {
    let answer = look(file, path);
    if !asks_for_a_folder(path) {
        return answer;
    }
    match answer {
        Ok(_)
        | Err(OpenError::NotRegular {
            kind:
                EntryKind::NamedPipe
                | EntryKind::Socket
                | EntryKind::Device
                | EntryKind::Link
                | EntryKind::Other,
            ..
        }) => Err(OpenError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(std::io::ErrorKind::NotADirectory, NOT_A_FOLDER),
        }),
        folder_or_io => folder_or_io,
    }
}

fn failed_answer(path: &Path, named: Option<EntryKind>, source: std::io::Error) -> OpenError {
    match named {
        Some(kind) if kind == EntryKind::Folder || !asks_for_a_folder(path) => {
            OpenError::NotRegular { path: path.to_path_buf(), kind }
        }
        _ => OpenError::Io { path: path.to_path_buf(), source },
    }
}
```

### 7.4 The documentation comment

Four places of `crates/pero-platform/src/open.rs` change. Line numbers are those of the file at main 723da82. Lines 176 to 198, the third and the fourth limit, are unchanged: the first ten are held by the frozen case 25 of `platform_mode`, and lines 186 to 188 are the ones that 028 replaces.

**First place**, lines 25 and 26, the comment of `LastLink::Refuse`. Old:

```text
    /// The link is not followed: the call fails with [`EntryKind::Link`]. A path that ends in
    /// `/` or `/.` does not have the link as its last component; the system resolves it.
```

New:

```text
    /// The link is not followed: the call fails with [`EntryKind::Link`]. A path that ends in
    /// `/` or `/.` does not have the link as its last component; the system resolves it, and
    /// [`open_regular`] gives no file for a path that asks for a folder.
```

**Second place**, new lines after line 166 and before line 167:

```text
/// A path that asks for a folder gets no file. It asks for one when its text ends in `/`, or
/// when its last part is `.` or `..`; the function reads that from the text and asks the
/// system nothing for it. When the system opens a folder for such a path, or names one after
/// an open that failed, the call is `NotRegular` with [`EntryKind::Folder`]. When the system
/// opens anything else for it, a regular file too, the handle is closed and the call is an
/// `Io` whose source the function makes itself: an error of the kind
/// [`std::io::ErrorKind::NotADirectory`] that has no number of the system. After an open
/// that failed, such a path is an `Io` with the error of the open unless it names a folder.
/// The fifth limit below says why the function does not leave this to the system.
///
```

**Third place**, line 168. Old:

```text
/// called on the thread of the daemon. Four limits:
```

New:

```text
/// called on the thread of the daemon. Five limits:
```

**Fourth place**, new lines after line 198 and before the line `pub fn open_regular(`:

```text
/// - On macOS, a path that ends in `/` can be resolved through a symbolic link as if it did
///   not end so. Seen, on one release of macOS and not on the next: for such a path behind a
///   link to a regular file the system opened that file, with [`LastLink::Refuse`] too, where
///   it has to refuse the path because the file is not a folder. So the function judges a
///   path that asks for a folder by its text, as said above, and hands the file out on no
///   system. What it cannot judge is a text that it does not read: with
///   [`LastLink::Follow`], the system follows a link at the last part, and when the text of
///   that link ends in `/` and leads on through another link, the system can, by what was
///   read of its sources, open a regular file in the same way. With [`LastLink::Refuse`] the
///   system follows no link at the last part of a path that does not ask for a folder.
```

The new lines hold none of the texts that frozen cases forbid in this file: `unsafe`, `target_os`, `libc::` (case 26 of `platform_open`), `Not seen, and`, `replacing or removing no link on its path` (case 25 of `platform_mode`). No line is longer than 94 characters. The design built the documentation of the crate with these lines and with warnings as errors (section 12).

## 8. Statements

“The call” is one call of `open_regular(path, last_link)`. Statements of 135 are named with their letters there (O, K, L, E, R).

### The function

- **F1.** The public interface is that of 7.1, as on main 723da82: no item, variant, field, method, derive or signature is added, removed or changed, and the messages of `OpenError` are unchanged.
- **F2.** A path *asks for a folder* when its bytes, `path.as_os_str().as_bytes()`, end with `/`, or when its last part is `.` or `..`. The last part is the bytes behind the last `/` of the path, and the whole path when it holds no `/`. Nothing else asks for a folder: not the empty path, and not a name that only begins or ends with dots. So these ask for a folder: `/`, `//`, `a/`, `a//`, `/a/b/`, `.`, `..`, `a/.`, `a/..`, `/.`, `/..`, `./`, `../`, `a/./`, `a/../`; and these do not: the empty path, `a`, `/a`, `a/b`, `./a`, `../a`, `a/.b`, `a/b.`, `a/...`, `...`, `.a`, `a.`, `a/..b`, and a last part that is a dot with a space before or behind it. The system is not asked, and the bytes need not be UTF-8.
- **F3.** For a path that asks for a folder the call is never `Ok`, and it is `NotRegular` only with `EntryKind::Folder`: on every system, for `Follow` and for `Refuse`, and whatever the system opens or answers.
- **F4.** For such a path, when the open succeeds and the handle is a folder, the call is `NotRegular` with the path as it was given and the kind `Folder` (O6).
- **F5.** For such a path, when the open succeeds and the handle is anything else, a regular file included, the call is the `Io` of 7.2: the path as it was given, byte for byte; a source of the kind `NotADirectory`, without a number of the system, whose text is exactly `the path asks for a folder and the entry is not a folder`. The handle is closed before the call returns, and no byte was read from it.
- **F6.** For such a path, when the open succeeds and the question to the handle fails, the call is `Io` with the error of the question, as for every path (O4).
- **F7.** For such a path, when the open fails, the system is asked once what the path names, as O7 says. When it names a folder, the call is `NotRegular` with `Folder`. In every other case, which is a question that fails, a path that names a regular file, or a path that names anything else that is not a folder, the call is `Io` with the path as it was given and the error of the open, unchanged.
- **F8.** For a path that does not ask for a folder nothing changes: every statement of 135 holds for it as before, and every answer is the one of main 723da82. A regular file whose name is `...`, `a.`, `.b`, `..c` or `d..` is opened as any other.
- **F9.** The call asks the system what it asked before and nothing more: the one open with the flags of O2, and then either the one question to the handle or the one question about the path (O8). Nothing is asked before the open (O3). `sys::open_flags` is unchanged.
- **F10.** On a system that resolves such paths as POSIX has it, and when nothing changes the path during the call, the answers are, for `Follow` and for `Refuse` alike and each with the path as it was given:
  - (a) the path names something that is not a folder, which is a regular file, a link to one, a link to such a link, or a device, directly or behind a link, followed by `/`, `//`, `/.`, `/./` or `/..`: `Io` with the kind `NotADirectory`;
  - (b) the path names a folder, directly or behind a link, followed by one of those five tails, or is `.`, `..`, `./`, `../`, `/`, `//`, `/.` or `/..`: `NotRegular` with `Folder`;
  - (c) a folder that the user may neither read nor enter, followed by `/` or `//`: `NotRegular` with `Folder`, for an ordinary user by F7 and for the user 0 by F4;
  - (d) a name that is missing, or a link that leads nowhere, followed by one of the five tails: `Io` with the kind `NotFound`.
- **F11.** The private shape is that of 7.3: the three functions with these names and signatures and the constant with this text; `opened_answer` is the only caller of `look` outside the tests, and `open_regular` gives every opened handle to `opened_answer` and the error of every failed open to `failed_answer`.
- **F12.** The comment holds the four new texts of 7.4, character for character; lines 176 to 198 of main 723da82 are unchanged; the file holds none of the five texts that 7.4 names.
- **F13.** The call does not panic (E4), and the code that the task adds outside the tests has no `unwrap`, `expect` or `panic`, no `unsafe`, no `cfg(target_os)` and no `libc::`.

### The target `platform_open_slash`

- **Q1.** The target is the folder `tests/acceptance/tests/platform_open_slash/` with a `main.rs`. It uses `std`, `tempfile` and `pero_platform`, and nothing else. It has no `cfg(target_os)` and no `unsafe`, starts no process, uses no network and no clock, never sleeps and waits for nothing. Both systems run every case, and no case expects different things of Linux and of macOS.
- **Q2.** Every case makes its entries in folders of `tempfile::tempdir()`, which remove themselves. Outside them a case names `/dev/null`, `/`, `.` and `..`, through the function under test, and reads no byte of any of them. No case changes the current folder of the process. A case that takes the rights of a folder away gives them back before it judges an answer, so that a failing case leaves nothing that cannot be removed.
- **Q3.** A path is given to the function as the case writes it, byte for byte: `t/<rest>` is the path of the temporary folder, a `/` and `rest`, joined as bytes, so that a `/` or a `.` at the end reaches the function. A path in an error is compared with the path that was given by its bytes.
- **Q4.** Of an `Io` a case compares the path and `source.kind()`, never the text of the system and never a number. It asks `source.raw_os_error()` for one thing: to tell an error of the system, which has a number, from the error of F5, which has none; and when there is no number, the text of the source must be exactly the one of F5.
- **Q5.** A case that cannot make what it needs fails with a message that names what is missing: a link that cannot be made, a mode that the volume does not keep. No case passes without its check. A failure of a case names the call and the answer; in the cases 1 and 6 also the staging and the round. Such a failure names an answer: it is never flaky and is never run again to make it pass.
- **Q6.** The target has six tests, one for each of the cases 1 to 6 of `test-cases.md`, and the number in a test name is the number of its case.
- **Q7. The stagings.** A staging is a set of entries and a *step*, which is done before every single question or call of a round, so that every question is the first after its step. In each staging `t/l` is a symbolic link whose text is the absolute path of a regular file with the four bytes `body`, as `tempfile::tempdir()` names its folder, and `t/ls` is a symbolic link with the text `l/`.
  - `plain`: the step makes a new temporary folder `t` with the file `t/real`, the link `t/l` to it and `t/ls`; the folder of the step before is removed. This is the shape of the frozen case 15, new for every question.
  - `mode`: the entries are made once: the folders `t/x` and `t/x/dd`, the file `t/x/dd/real`, the link `t/l` to it and `t/ls`. Before the first round the mode of `t/x` is set to `0o700` and read back, then to `0o755` and read back, and the case fails when a mode that was read back is not the mode that was set (Q5). The step sets the mode of `t/x` to the one of the two that it does not have, and asks nothing about `t/x` afterwards.
  - `name`: the entries are made once: the folder `t/a`, the file `t/a/real`, the link `t/l` to it and `t/ls`. The step renames `t/a` to `t/b` and then `t/b` to `t/a`.
- **Q8.** The cases 1 and 6 run the three stagings one after the other, in the order `plain`, `mode`, `name`, with 200 rounds each, on both systems. The number of rounds is a constant of the target, and no environment variable changes it or anything else of the target. Both cases start with `plain`, so that with two test threads or more their folders come and go beside each other. The target starts no thread of its own.
- **Q9. Case 1 asks the system and judges none of its answers.** A round is six steps, each followed by one question: `std::fs::metadata(t/l/)`; `std::fs::symlink_metadata(t/l/)`; `std::fs::File::open(t/l/)` and, when it succeeds, `metadata()` of the handle; `std::fs::metadata(t/ls)`; `std::fs::symlink_metadata(t/l/.)`; and the control `std::fs::metadata(t/l)`. Each of the first five answers is counted as one of three: an error of the kind `NotADirectory`; a regular file; anything else. No count fails the case. The control must be a regular file of four bytes, and the case fails when it is not: then the staging has broken its own entries.
- **Q10. Case 6 calls the function.** A round is five steps, each followed by one call: `open_regular(t/l/, Refuse)`, `open_regular(t/l/, Follow)` and `open_regular(t/l/., Refuse)`, each of which must be `Io` with the kind `NotADirectory` and the path as it was given; then the controls `open_regular(t/l, Follow)`, which must be `Ok` with the size 4, and `open_regular(t/l, Refuse)`, which must be `NotRegular` with `Link` and the path `t/l`. Each of the first three answers is counted as refused by the system, when the source has a number, or as refused by the function, when it has none (Q4).
- **Q11. The lines.** The cases 1 and 6 write one line for every staging that ended, directly to `std::io::stderr()` and not with `eprintln!`, which the test runner holds back for a passing test. No other case writes a line. `<s>` is `plain`, `mode` or `name`, and `<n>` is the number of rounds:

  ```text
  platform_open_slash: case 1, staging <s>: <n> rounds; metadata(l/): <a> NotADirectory, <b> a regular file, <c> anything else; symlink_metadata(l/): <a> NotADirectory, <b> a regular file, <c> anything else; File::open(l/): <a> NotADirectory, <b> a regular file, <c> anything else; metadata(ls): <a> NotADirectory, <b> a regular file, <c> anything else; symlink_metadata(l/.): <a> NotADirectory, <b> a regular file, <c> anything else<first>
  platform_open_slash: case 6, staging <s>: <n> rounds; open(l/, R): <x> refused by the system, <y> refused by the function; open(l/, F): <x> refused by the system, <y> refused by the function; open(l/., R): <x> refused by the system, <y> refused by the function
  ```

  `<first>` is empty when no question counted “anything else”. Otherwise it is `; the first of anything else: <question> gave <answer>`, where `<question>` is written as in the line and `<answer>` is `the error kind <kind>`, with the kind as `Debug` writes it, or `an entry that is not a regular file`.
- **Q12.** The cases 2 to 5 are the rows of F10 and of F8, on entries that are made once and that nobody changes; `test-cases.md` has them.

### The amendments

- **M1.** `tasks/135-config-secrets-open/spec.md` holds the pointer paragraph and the new texts of 11.1, character for character, and no other line of it differs from main 723da82.
- **M2.** The same for `tasks/135-config-secrets-open/test-cases.md` and 11.2.
- **M3.** The new texts hold from the merge of 035. Until then the old texts hold.

### How it is shown

- **P1.** The unit cases 7 to 11 pass on both systems. Case 8 gives `opened_answer` a handle of a regular file and a path text that asks for a folder, and gets the `Io` of F5: the situation of H3, on every machine.
- **P2.** On macOS, in the worktree, the target `platform_open_slash` passes with 6 tests, 20 times in a row; every run prints the six lines of Q11; the counts are recorded. The targets `platform_open` (31 tests) and `platform_mode` (27 tests) pass unchanged.
- **P3.** On Linux the same three targets pass: in a container with the temporary folders on ext4 before the push, and in the check of the pull request.
- **P4.** A stand-in for the fault shows that the cases tell the change from its absence where the system misbehaves (case 22): in a scratch copy, an `open_regular` that opens a path that ends in `/` as if it did not, with links followed. When `open_regular` there uses the answer of `look` in place of that of `opened_answer`, the frozen case 15 fails with the message of H3, and the cases 2 and 6 fail; with the code of the task, `platform_open` and `platform_open_slash` pass and case 6 counts 200 refusals by the function for `open(l/, R)` and for `open(l/, F)` in every staging. The stand-in is never committed.
- **P5.** On macOS 26 the change is shown by one run of `check-macos` on the pushed branch, by section 13.
- **P6.** A failure that names an answer, in any run, is a finding and is not run again to make it pass.

### The work

- **W1.** The task changes these files and no other: `crates/pero-platform/src/open.rs`; the new folder `tests/acceptance/tests/platform_open_slash/`; the two documents of section 11; this task folder; and the section `## 035-platform-open-slash-macos-26` of `docs/open-questions.md`, which the design wrote. Every file under `tests/acceptance/` that exists on main is unchanged, `tests/acceptance/Cargo.toml` included: Cargo finds the target by its folder, and the crate has `tempfile` and `pero-platform` already. `Cargo.toml`, `Cargo.lock`, the manifests of the crates, `crates/pero-platform/src/sys/`, `crates/pero-platform/src/lib.rs`, `clippy.toml`, `CLAUDE.md`, `scripts/` and everything under `.github/` are unchanged.
- **W2.** `scripts/check.sh` passes, and the lint for the target of the other system passes (case 38 of 135).

## 9. The new acceptance target

Q1 to Q12 bind it; `test-cases.md` has the cases 1 to 6 with their entries, calls and expected answers. What the cases are for:

| Case | What it shows | Where it can fail |
| --- | --- | --- |
| 1 | What the system of the machine answers for a `/` behind a link to a file, under the three stagings; and for a link whose text ends in `/`, and for `/.` | Nowhere by an answer of the system. It is there for its lines (4.6) |
| 2 | F10 (a): what is not a folder, asked for as a folder, is `NotADirectory` in both modes | On a system with the fault, against a function without the change |
| 3 | F10 (b) and (c): a folder asked for as a folder is `Folder`, also when the path is only dots or `/`, and when the folder may not be read | Against a change that refuses too much |
| 4 | F10 (d): nothing behind the name stays `NotFound` | Against a change that names `NotADirectory` for everything |
| 5 | F8: names with dots that do not ask for a folder are opened | Against a rule that reads the dots too widely |
| 6 | F3 and F5 under the three stagings, with the count of who refused | On a system with the fault, against a function without the change |

On a system without the fault the cases 2 and 6 pass with and without the change: there the system refuses the path before the function could (section 16). What holds the change on such a system is the unit cases (P1) and case 22 (P4).

## 10. The frozen tests

**No frozen line changes**, so the task has no diff file for the acceptance test author to apply to an existing target.

- Case 15 of `platform_open` (135) stays as it is. It expects `Io` with the kind `NotADirectory` and the path as it was given, and it compares nothing else of the error. The `Io` of F5 is that answer, so the case passes where the system refuses and where the function does.
- The cases 16 and 21 of `platform_open`, the other two with a path that asks for a folder, expect `NotRegular` with `Folder` behind a link to a folder and `Io` with `NotADirectory` for `t/f/`: F4, F7 and F10.
- Case 26 of `platform_open` and case 25 of `platform_mode` read `open.rs` as a text; 7.4 keeps what they hold.
- No frozen case of any target expects `Ok`, or a kind other than `Folder`, for a path that asks for a folder: every frozen case passes on systems without the fault, and such a system gives neither.

The design ran the three targets against the change (section 12).

## 11. Amendments of 135

Each amendment gives the old text, which stands exactly once in its file at main 723da82, and the new text that takes its place. A new paragraph or a new point is given with the text after which it stands. Marks have the form “(Text of 035: …)” or, inside a table row, “(text of 035)”. The developer applies them.

### 11.1 `tasks/135-config-secrets-open/spec.md`

**(a)** A new paragraph after the paragraph that ends:

> This file holds the new text, and it holds from the merge of 034.

New paragraph:

> Task 035-platform-open-slash-macos-26 changed statements of this specification after the frozen case 15 of the target `platform_open` failed on a runner with macOS 26 (run 53032967790 of the workflow `check-macos`): for the path of a link to a regular file followed by `/`, opened with `Refuse`, the system opened the file, and the function handed it out. The function changed: a path that asks for a folder gets no file, whatever the system answers. No type and no signature changed. Changed: O5, O6 and O7; a new point O10; one row of K1; L2; E2; W5; R4 and a new point R6; one new point in section 12; and one row of section 14. The old and the new text of each stand in section 11 of `tasks/035-platform-open-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 035.

**(b)** O5. Old:

> - O5. The handle is a regular file: the call is `Ok` with an `OpenedFile` that holds this handle and the values V1 to V3 of that answer.

New:

> - O5. The handle is a regular file, and the path does not ask for a folder (O10): the call is `Ok` with an `OpenedFile` that holds this handle and the values V1 to V3 of that answer. (Text of 035: the words on a path that asks for a folder.)

**(c)** O6. Old:

> with the kind that the handle has (K2). The handle is closed before the call returns, and no byte was read from it.

New:

> with the kind that the handle has (K2), unless the path asks for a folder and the handle is not a folder (O10). The handle is closed before the call returns, and no byte was read from it. (Text of 035: the exception.)

**(d)** O7. Old:

> When it answers, and what it names is not a regular file, the call is `NotRegular` with that kind (K2). In every other case, which is a question that fails or a path that names a regular file, the call is `Io` with the error of the open, not of the question.

New:

> When it answers, and what it names is not a regular file, the call is `NotRegular` with that kind (K2); for a path that asks for a folder, only when what it names is a folder (O10). In every other case, which is a question that fails, a path that names a regular file, or a path that asks for a folder and names something that is not one, the call is `Io` with the error of the open, not of the question. (Text of 035: the two clauses on a path that asks for a folder.)

**(e)** A new point after the point:

> - O9. The call reads no byte of any file, writes nothing, creates and removes nothing, takes no lock and changes no mode.

New point, a list item of its own:

> - O10. A path asks for a folder when its bytes end with `/`, or when its last part, which is the bytes behind its last `/` or the whole path when it has none, is `.` or `..`. The empty path asks for none. This is read from the text of the path alone, and the system is not asked for it. For such a path the call is never `Ok`, and it is `NotRegular` only with `Folder`. When the open succeeds and the handle is a folder, O6 holds. When the open succeeds and the handle is anything else, a regular file included, the handle is closed before the call returns, no byte was read from it, and the call is `Io` with the path as it was given and a source that the function makes: its kind is `std::io::ErrorKind::NotADirectory`, it has no number of the system, and its text is `the path asks for a folder and the entry is not a folder`. When the open fails, O7 holds with its exception: the call is `NotRegular` with `Folder` when the question names a folder, and otherwise `Io` with the error of the open. The rule is the same for `Follow` and for `Refuse`, and it adds no question to those of O8. (Text of 035: the point. Its cases are in `tasks/035-platform-open-slash-macos-26/test-cases.md`.)

**(f)** K1, one row. Old:

> | A path that ends in `/` or `/.` behind a link to a regular file | `Io`, kind `NotADirectory` | the same |

New:

> | A path that ends in `/` or `/.` behind a link to a regular file | `Io`, kind `NotADirectory`: the error of the system, or the one of O10 where the system opens the file (text of 035) | the same |

**(g)** L2. Old:

> the system resolves it through the link, and such a path can only reach a folder, never an `OpenedFile` (K1).

New:

> the system resolves it through the link. Such a path asks for a folder, and the function itself holds that it reaches a folder or an error and never an `OpenedFile` (O10, K1): the system is not relied on for that, because one was seen to open the regular file behind the link for such a path (section 12). (Text of 035: these two sentences, which stand in the place of “the system resolves it through the link, and such a path can only reach a folder, never an `OpenedFile` (K1).”)

**(h)** E2. Old:

> One error does not come from the system: a path with a NUL byte is refused by `std` before the system is asked, with the kind `InvalidInput` and without a number.

New:

> Two errors do not come from the system. A path with a NUL byte is refused by `std` before the system is asked, with the kind `InvalidInput` and without a number. And for a path that asks for a folder, when the system opened something that is not a folder, the source is the one that the function makes, with the kind `NotADirectory` and without a number (O10). (Text of 035: “Two errors”, and the last sentence.)

**(i)** W5. Old:

> the first point of section 12 and the two points of section 12 on a link that is replaced, on Linux and on macOS, and that of `mode()` names H5. (Text of 026: the point on a link that is replaced. Text of 034: the second of the two points.)

New:

> the first point of section 12, the two points of section 12 on a link that is replaced, on Linux and on macOS, and the point of section 12 on a path that ends in `/`, and that of `mode()` names H5. (Text of 026: the point on a link that is replaced. Text of 034: the second of the two points. Text of 035: the point on a path that ends in `/`.)

**(j)** R4. Old:

> then `look` for a file; and for an error the question of O7, `std::fs::metadata` for `Follow` and `std::fs::symlink_metadata` for `Refuse`.

New:

> then `opened_answer` for a file, which is `look` and then the rule of O10 (R6); and for an error the question of O7, `std::fs::metadata` for `Follow` and `std::fs::symlink_metadata` for `Refuse`, whose answer goes to `failed_answer` (R6). (Text of 035: `opened_answer` and `failed_answer`.)

**(k)** A new point after the point:

> - R5. The question of O7 is the only place of the file that asks about a path.

New point, a list item of its own:

> - R6. Three private functions and one constant hold O10. `asks_for_a_folder(path: &Path) -> bool` reads the bytes of the path and asks the system nothing. `opened_answer(file: std::fs::File, path: &Path) -> Result<OpenedFile, OpenError>` calls `look(file, path)` once and asks the system nothing else; for a path that asks for a folder it turns an `Ok`, and a `NotRegular` with a kind other than `Folder`, into the `Io` of O10; it is the only caller of `look` outside the tests. `failed_answer(path: &Path, named: Option<EntryKind>, source: std::io::Error) -> OpenError` is given the kind that the question of O7 named, `None` when the question failed or named a regular file, and the error of the open; it asks the system nothing. `NOT_A_FOLDER` is the text of O10. (Text of 035: the point.)

**(l)** Section 12, a new point after the point that ends:

> a caller that reads through such a link may call again. (Text of 034: the point.)

New point, a list item of its own:

> - **On macOS a path that ends in `/` can be resolved through a symbolic link as if it did not end so.** Seen (case 15), in run 53032967790 of the workflow `check-macos`, on a runner with macOS 26: for the path of a link to a regular file followed by `/`, opened with `Refuse`, the system opened that file, where it has to refuse the path because the file is not a folder. No name was replaced. It came once, at the first such call of the run; the same case passed in two other runs on that system, and it was never seen on macOS 27 or on Linux. Until 035 the function handed that file out. From 035 on it judges a path that asks for a folder by its text (O10) and hands the file out on no system. Read from the sources of that system and not seen: every call that takes a path can be answered so, the question of O7 among them, which O10 covers; and a link whose own text ends in `/` and leads on through another link can be resolved in the same way. The function reads no text of a link, so with `Follow` such a link at the last part of a path can still give the file behind it. With `Refuse` the system follows no link at the last part of a path that does not ask for a folder. A caller that must not misread such a link gives the function no link to follow, as the point on Linux says. (Text of 035: the point.)

**(m)** Section 14, one row. Old:

> and a regular file behind it is `NotADirectory` | `path_resolution(7)` | 15, 16 |

New:

> and a regular file behind it is `NotADirectory`. (Text of 035: run 53032967790 of the workflow `check-macos` showed the last part wrong on macOS 26, where the system opened the regular file. The function no longer rests on it: O10.) | `path_resolution(7)` | 15, 16 |

### 11.2 `tasks/135-config-secrets-open/test-cases.md`

**(a)** A new paragraph after the paragraph that ends:

> This file holds the new text, and it holds from the merge of 034.

New paragraph:

> Task 035-platform-open-slash-macos-26 changed two rows of this file, after the frozen case 15 failed on a runner with macOS 26 and the function was changed: the reading case 30, and one new row in the section “Coverage”. No case of kind A changed. The old and the new text stand in section 11 of `tasks/035-platform-open-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 035.

**(b)** Case 30. Old:

> `open_regular` is the open and then `look`.

New:

> `open_regular` is the open and then `opened_answer`, which is `look` and then the rule of O10 and asks the system nothing else (text of 035; R6).

**(c)** “Coverage”, a new row after the row:

> | R1 to R5 | 26, 29, 30 |

New row:

> | O10, R6 (text of 035) | the cases of `tasks/035-platform-open-slash-macos-26/test-cases.md` |

## 12. How it is tested

`test-cases.md` has the cases. By kind:

- **Acceptance** (kind A): the six cases of the new target. The frozen targets `platform_open` and `platform_mode` run with them, unchanged.
- **Unit** (kind U): five cases in `src/open.rs`, for the three private functions. The unit tests 27, 28 and 29 of 135 are unchanged and still pass.
- **Code review** (kind R): by reading, the order of `open_regular`, that nothing else asks the system, that every refusal closes the handle, the comment, the amended documents, the files that changed; and by a run in a scratch copy, the stand-in for the fault (case 22).
- **Commands** (kind C): the check, the lint for the other system, the new target 20 times on macOS, the frozen targets and their unchanged files, the tests of `pero-config`, the documentation, and the three targets on Linux on ext4.
- **Integration** (kind I): the check of the pull request on Linux and the run on the macOS runner (section 13).

**What is testable before the runner.** That the function refuses a regular file that the system opened for a path that asks for a folder (unit case 8, on both systems); that it names only a folder after a failed open (unit case 11); that the text rule is exactly F2 (unit case 7, and case 5 through the interface); that no answer of a system without the fault changes (the frozen targets, the cases 2 to 5, the tests of `pero-config`); that the cases tell the change from its absence under a stand-in for the fault (case 22). **What is not:** that the system of the runner gives the file again, and what else it answers under the stagings. The run of section 13 is the first test of that.

**What the design ran**, in a scratch copy of the tree at 723da82 with the prototype of 7.3, the comment of 7.4 and a one-file prototype of the target (`notes.md` has the commands and the lines):

- macOS 27.3.1, arm64, an ordinary user. The unit tests of `pero-platform` with three prototype tests of the three functions: 88 passed. `cargo clippy -p pero-platform --all-targets -- -D warnings`: clean. `cargo doc -p pero-platform --no-deps` with warnings as errors: clean. `cargo test -p pero-config`: 128 passed, case 41 of 136 among them. `platform_mode`: 27 passed, with its case 25. `platform_open`: 31 passed, with its cases 15, 16, 21 and 26. The prototype of the new target passed; with 200 rounds a staging it took 0.8 to 1.3 seconds. Every question of the premise was answered `NotADirectory` in every round of every staging, and every refusal of the function’s calls was counted as one of the system: 0 by the function.
- Linux, `ubuntu:26.04` on arm64 in a container, kernel 7.0.12-linuxkit, 12 processors, an ordinary user, the temporary folders on ext4 and on tmpfs, each twice: the unit tests of `pero-config` (128) and of `pero-platform` (82) passed; `platform_mode` 27, `platform_open` 31 and the prototype target passed; the counts were as on the Mac; the target took 1.2 to 1.4 seconds on ext4.
- The stand-in for the fault (P4), on the Mac: without the rule, `platform_open` ended with 29 passed and 2 failed, case 15 with the message of H3 and case 21, because the stand-in also opens `t/f/` as `t/f`, which is more than the fault does; the prototype target failed in its rows of F10 (a) and at `staging plain, round 0, Refuse`. With the rule, `platform_open` passed with 31 and the prototype target passed, counting `0 refused by the system, 200 refused by the function` for `open(l/, R)` and `open(l/, F)` in each staging, and 200 by the system for `open(l/., R)`.
- A first shape of the prototype target ran two threads beside the staging `plain` that made and removed folders without end. On the loaded Mac one run took 27 seconds and the next 9; without those threads, 0.9 to 1.3. The target has no such threads (Q8).
- Not in the prototype: the split of the target into six tests; the lines in the exact form of Q11; and the rows of a named pipe, which the prototype had and the target has not, because it starts no process (Q1). The fifth question of case 1, `symlink_metadata(l/.)`, was added after the container runs and ran on the Mac only; the case judges no count.

## 13. The run on macOS 26

The loop has no macOS 26. The first run of this change against that system is on the runner of GitHub, and the task is pushed once (`CLAUDE.md`, “Push once per task”). The model is section 11 of the specifications of 139 and 034; this section repeats their rules so that it stands alone.

**What is on record** (139, section 11). `gh workflow run` is not among the commands that `.claude/settings.json` allows: the publish session issues it and the person approves it at the prompt, as with the push. All runs of the workflow are in one group with `cancel-in-progress`, so a new run ends one that is in progress, whichever branch either is for. The job has a limit of 30 minutes. The nightly runs were created between 10:55 and 11:18 UTC. The test step has `--no-fail-fast`, so a run goes through every target whatever fails.

**What one run can show, and what it cannot.** The failure came once in three runs, in one call. A run in which case 15 passes therefore shows nothing by itself: two runs passed with the fault in place. The run can show more than that only through the counts of the new target: when case 1 counts a regular file for a question with a `/`, the system of that run had the fault, and when case 6 then counts refusals by the function and no `Ok`, the change held against it, in that many calls. When the counts are 0, the run met no fault, and it shows only that the change breaks nothing on that system. **What makes the fix hold is not a count.** The refusal is decided by the text of the path and by the kind of the opened handle (F2, F5); neither depends on how the system resolved the path, and unit case 8 gives the function the very situation of the failure on every machine. The run is a check of that reasoning against the real system, and a source of facts about that system for 028, 033 and 138.

- **V1. Before the push** everything that can be known locally is known: `scripts/check.sh` is green in the worktree on macOS 27; the integration tester has run the new target 20 times on macOS (case 17) and the three targets once on Linux on ext4 in a container (case 21); the lines of Q11 of those runs are in `integration-N.md`.
- **V2. The publish session and the run.** The session does what `CLAUDE.md` gives it: it updates the branch with main, runs the check, pushes once, opens the pull request and waits for the check on Linux. For this task the main session gives it one job more, in words, when it starts it: the run of `check-macos` for the pushed branch, by the five points below. It reports the Linux check and that run together. No other role session starts a workflow run.
  1. *When a run counts.* The step that runs the check is the step `Build, formatting, linter and tests` of the job `check (macos-latest)`. A run **ran** when that step started and ended by itself: `gh run view <id> --json status,conclusion,jobs` shows it with the conclusion `success` or `failure`. A run **did not run** when that step never started: the job has no step, a step in front of it failed, or the run was cancelled before it. A run was **cut off** when the step started and did not end by itself. Where the record leaves open whether a cancelled step had started, its log decides: the script writes `==> dashboard: install` first. The conclusion of the run as a whole decides nothing.
  2. *Before a start* two things hold. The time, read with `date -u`, is not between 10:30 and 12:00 UTC. And `gh run list --workflow check-macos.yml --limit 10 --json databaseId,status,event,headBranch,createdAt` shows no run whose status is other than `completed`; when it shows one, the session waits until that run is completed and looks again. It cancels no run.
  3. *The start* is `gh workflow run check-macos.yml --ref task/035-platform-open-slash-macos-26`. The command waits for the person. The session issues it once for a start; it does not rephrase it, wrap it or issue it again while it waits. A start that the person refuses is reported, and the outcome is “no run ran”.
  4. *The wait.* The session finds the run with `gh run list --workflow check-macos.yml --branch task/035-platform-open-slash-macos-26 --event workflow_dispatch --limit 1 --json databaseId,status,createdAt` and looks at it with `gh run view` until its status is `completed`. When it is not completed 45 minutes after it was created, the session stops waiting, cancels nothing, reports the id as a run that is still waiting, and makes no further start; the outcome is “no run ran”, and the main session looks at that run later.
  5. *A second and a third start.* A run that did not run is no result. The session starts the workflow again, by the points 2 and 3, at most two times more: three starts in all, each approved by the person, and none at or after the first 10:30 UTC that follows the push. A run that was cut off is read first: when its log shows a failure, or the `test result` lines of `platform_open` and of `platform_open_slash`, it is reported as a run that ran; otherwise it showed nothing and is started again within the same three starts. A run that ran is never started again, whatever it shows. The session uses neither `gh run rerun` nor `gh run cancel`.
- **V3. What is reported,** for every start: the id of the run, the commit, and which of the three kinds it was. From a run that ran:
  1. The conclusion of the step, and whether the parts of the script in front of its tests passed.
  2. The image of the runner and the release of macOS: from the set-up of the job, and the line `config_link_premise: system …` of the same log.
  3. The six lines of `platform_open_slash`, word for word.
  4. The `test result` lines of `platform_open` and of `platform_open_slash`.
  5. The list of the targets that failed, as Cargo prints it at the end of the test step, or that there is none; and for every target that failed its `test result` line and every line of it that names an answer.

  The main session copies the lines of point 3 and the release to the board, for 028, 033 and 138.
- **V4. The condition of merge.** The task is merged when the Linux check is green and one run of `check-macos` on the pushed branch ran with both targets passed: the `test result` line of `platform_open` says `ok. 31 passed; 0 failed` and that of `platform_open_slash` says `ok. 6 passed; 0 failed`. What other targets did in that run is no part of the condition (V5, V7). When no run showed the two targets either way, the task is merged on the Linux check alone; it then stays open on the board, and the first nightly run on main that ran decides. No run showed them when three starts did not run, a start was refused, a run is still waiting, the first 10:30 UTC after the push has come, or the run that ran failed in front of its tests.
- **V5. What follows each outcome.** A run that ran is read by what its log shows, and nothing is run again to make it pass.

  | Outcome | It means | What follows |
  | --- | --- | --- |
  | Both targets passed, and case 6 counts refusals by the function for `open(l/, R)` or `open(l/, F)` | The system of the run had the fault, and the function refused what the system had opened, that many times, with no `Ok` | V4 is met; the task is merged. The board says that the fix was shown against the fault, with the counts and the stagings |
  | Both targets passed, case 1 counts a regular file for a question with `l/`, and case 6 counts 0 by the function | The system gave the file to the questions of case 1 and not in the calls of case 6 | V4 is met; the task is merged. The reading of 4.3 is confirmed; the board says that the function did not meet the fault in that run |
  | Both targets passed, and every count of a regular file and of a refusal by the function is 0 | The run did not meet the fault. Its cause stays unknown (4.6) | V4 is met; the task is merged, and the board says that the fix was not shown against the fault and holds by the unit cases. The next nightly runs are read for the counts |
  | In a run that passed, case 1 counts a regular file for `metadata(ls)` | The limit of `Follow` (section 16) is real on that system | V4 is met; the task is merged. Reported to the person with the question on `LastLink::Follow` (section 17) |
  | In a run that passed, case 1 counts a regular file, or anything else, for `symlink_metadata(l/.)` | A dot behind the `/` does not make the system refuse either, against the reading of 4.3 | V4 is met; the task is merged: the function refuses such a path by F5. It is news at once for the walk of `pero-config` and for 028, which ask the system with `/.`: a top-priority task of its own, with the line |
  | In a run that passed, case 1 counts a regular file for `symlink_metadata(l/)` | That question is the look of `set_socket_mode` on macOS (D16): on that system it can name what lies behind a link | V4 is met; the task is merged. The task proposed in section 15 is opened at top priority, with the line |
  | Both targets passed, and case 15 of `platform_mode` failed with an `Ok` or a changed mode | By the reading, the fault of this task in `set_socket_mode`, which this task does not change (D16) | V4 is met; the task is merged. The task proposed in section 15 is the fix task, at top priority, with the message |
  | Case 15 of `platform_open` fails with `Ok` again; or case 2 or case 6 names an `Ok` | The function is not what F3 and F11 say: an opened handle reached the caller without `opened_answer` | No merge. A finding, P1, against F3 and F11, with the message. Development |
  | Case 2, 3, 4, 5 or 6 names another answer: a kind that the case does not expect, a text, a failed control | Either the function is not as specified, or the system of the runner answers a fixed row otherwise than F10 expects | No merge. A finding, P1, against the statement that the case names. Development says whether the function is as specified; when it is, the expectation is wrong for that system, development cannot close it, and the main session decides between the one return to design and a block |
  | Case 1 failed | Its control failed: a staging broke its own entries on that system, and the message names the staging and the round | No merge. A finding, P1, against Q7 and Q9: a wrong expectation of a new frozen test |
  | Both targets passed, and another target or package failed | A fault of other merged code on that system | V4 is met; the task is merged. Each such target gets a top-priority fix task of its own (`CLAUDE.md`, “Tests”) |
  | The step failed in front of its tests | Nothing about the fix | No further start. For the merge it is “no run showed the targets” |
  | No run ran | Nothing is known of that system | V4: the merge on the Linux check, the task open on the board, and the first nightly run on main that ran decides |
  | After the merge: a nightly run on main that ran shows both targets passed | As the first three rows, by its counts | The task is closed on the board, if it was open |
  | After the merge: a nightly run on main that ran is red in one of the two targets | A red main | A new top-priority fix task with the lines that name an answer; this task is closed with a pointer to it |

- **V6. The unit cases are part of every such run.** The unit tests of `pero-platform` run in the same step. A failure of one of the cases 7 to 11 on the runner is a finding against the statement that the case names, and no merge.
- **V7. This task and 028.** Neither waits for the other, and they are published one at a time (`CLAUDE.md`, “Publish one task at a time”); the runs of both share the one group, so the main session starts no `check-macos` run between the push of a task and its publish report. The branch of this task does not hold 028, so the unit case of 028 that failed in run 53032967790 is not in its run. Until 035 is merged and the branch of 028 holds it, a run on the branch of 028 can fail in case 15 of `platform_open` again, by chance: that is the fault this task fixes, it holds nothing of 028, and it opens no new task. The design recommends that this task is published before 028 is published again, so that the next run of 028 is not red by this fault.

## 14. Notes for other tasks

**028-platform-link-walk** (code review 2; pull request #59 open):

1. *Nothing of the interface changes.* `open_regular`, `OpenedFile`, `LastLink`, `EntryKind` and `OpenError` are as 135 has them, with no new variant. K4 of 028 stands.
2. *`open_walked` is not touched by the rule.* It calls with a walked path, which by its P2 ends with `/` only when it is `/`, and which has no part `.` or `..`. `/` asked for a folder before and was `NotRegular` with `Folder`; it is still. So no answer of `open_walked` changes.
3. *The comment.* This task changes lines 25 and 26 of `open.rs`, adds a paragraph after line 166, changes “Four limits:” to “Five limits:” on line 168 and adds a fifth limit after line 198. It leaves lines 176 to 198 as they are; the three lines that 028 replaces, 186 to 188, are among them. The two changes do not meet, so whichever is merged second merges without a conflict; that was read from the two changes and not tried.
4. *What may not be asked of the system.* On macOS 26 a `/` at the end of a path does not reliably demand a folder when the system follows a link for that path. W4 of 028 asks with `<walked path>/.`: a dot, on a path without a link. By the reading of 4.3 that is right twice over. Case 1 of the new target counts `symlink_metadata(l/.)`, through a link, on every machine that runs the check; V3 brings the line of the runner to the board.
5. *Its next run on macOS:* V7.

**033-platform-link-attempt and 138-config-links-platform.** Nothing changes for them. Point 4 above holds for both: a question that must demand a folder ends in `/.`, as the merged walk asks it, and never in `/` alone. 138 takes over or drops the unit test of `pero-config` that calls `open_regular` with `Follow` for paths with a `/` at the end (case 41 of 136); from 035 on those calls are answered by O10 and no longer by the system alone, so that test no longer depends on the fault.

**`pero-config` as merged.** `open_step` is unchanged. It passes an `Io` on as a read error, so it would pass the `Io` of F5 on like any other; it cannot receive it, because a walked path does not ask for a folder (3.2).

**115-state-log-open.** With `Refuse`, a path that asks for a folder gives no file from 035 on. Nothing follows for its design.

**Every later caller of `open_regular`.** The path of an operator may be given unchanged: a `/` at its end is refused by the function, or answered as a folder. With `Follow`, section 16 names what the function cannot hold.

**`set_socket_mode` (018), and the task proposed in section 15.** The function gives the system the path as it is. On Linux it holds the entry with a handle that opens nothing and follows no link, and judges the handle. On macOS it judges the entry by one `std::fs::symlink_metadata` of the path and then changes the entry with that number. L2 of 018 says of a path that ends in `/` or `/.` what L2 of 135 said: the system resolves it, and a link to a socket written so is `Io` with the kind `NotADirectory`. By the reading of 4.3 the look can be answered with the socket behind the link when the path ends in `/`; the function would then answer `Ok(())` and the socket behind the link would have the new mode. That is a link followed by a function that promises to follow none, and here it is a change and not a read. What is known: the frozen case 15 of `platform_mode` asks exactly this (`t/ls/` and `t/ls/.` behind a link to a socket, and the mode of the socket afterwards) and passed in all three runs on macOS 26; no code of the product calls `set_socket_mode` yet, so nothing can reach it today; the design of the bind that will call it is not written. What is not known: whether the system of the runner ever answers that look so. Case 1 of the new target counts that look in every run (`symlink_metadata(l/)`, for a link to a regular file). The remedy is the rule of this task: a path that asks for a folder changes no mode. `asks_for_a_folder` is private to `open.rs` here; that task makes it reachable inside the crate. `write_atomic`, the third function of the crate that takes a path, renames a temporary file to the path as it is given; its callers build that path from names. Whether a `/` at the end can make the rename replace what lies behind a link was not read; the proposed task reads it.

**For the backlog, not a row.** The design searched the crates for code that builds a path ending in `/` and found two places outside tests, `with_name` in `crates/pero-config/src/links.rs` and one loop in `crates/pero-ops/src/prune/root.rs`; both put a name behind the `/`. It did not follow every path of an operator, with a `/` at its end, to every question of the system. Such a path can be answered wrongly on macOS 26 only where a link to something that is not a folder is taken for that thing, and code that then expects a folder refuses it. Whether to search further is for the person (section 17).

## 15. Files, the crate, dependencies, split

The task owns the crate `pero-platform`.

| Who | Changes |
| --- | --- |
| The design | `spec.md`, `test-cases.md`, `notes.md` in this folder; the section `## 035-platform-open-slash-macos-26` of `docs/open-questions.md` |
| The acceptance test author | The new folder `tests/acceptance/tests/platform_open_slash/`, with `main.rs` and the modules it wants; the list of the tests in `notes.md`. No existing file under `tests/acceptance/` |
| The developer | `crates/pero-platform/src/open.rs`: the code of 7.3, the comment of 7.4, the unit cases 7 to 11; the two documents of section 11; `notes.md` |
| The publish session | Nothing in the tree; the run of section 13 and its report |

No new dependency. No change elsewhere is needed, so no task is listed for another crate. The task depends on no unmerged task.

No split. The change is about 45 lines of code and 21 new lines of comment in one file, five unit tests, one new target of about 550 lines (the one-file prototype has 492), and the texts of two documents: one pull request that a reviewer reads in one session.

**A task proposed, for the design reviewer to rule on and the main session to add** (section 14 has the reasons):

| Id suggestion | Scope | Depends on |
| --- | --- | --- |
| `036-platform-mode-slash-macos-26` | Part “Platform” (crate `pero-platform`). `set_socket_mode` of 018 judges its path on macOS with one look, `std::fs::symlink_metadata`, and gives it to the system unchanged. By the reading of 035 that look can name the socket behind a link for a path that ends in `/`, and the mode of that socket is then changed, against L2 of 018; the frozen case 15 of `platform_mode` has that shape and passed in every run so far. Not seen; no caller in the product. Its design gives `set_socket_mode` the rule of 035 (a path that asks for a folder changes no mode), and reads `write_atomic`, the third function of the crate that takes a path, for the same question | 035, for `asks_for_a_folder` and for the line of its case 1 on the runner |

## 16. Known limits

- **The cause is read and not seen** (4.4). The remedy does not rest on it.
- **On a system without the fault, no test through the interface tells the change from its absence.** There the system refuses such a path before the function could, so the cases 2 and 6 pass on main as well. The unit cases 7 to 11, the reading case 12 and the stand-in of case 22 hold the change; the run on the runner may or may not meet the fault (section 13).
- **`Follow`, and the text of a link.** With `Follow` the system follows a link at the last part of the path, and the function does not read the text of that link. By the reading of 4.3, a link whose text ends in `/` and leads on through another link to a regular file can make the system open that file for a path that does not ask for a folder; the function then hands it out. Not seen; case 1 counts the question on every machine. `Follow` has no caller in the product. With `Refuse` the system follows no link at the last part of a path that does not ask for a folder, so the rule of F2 covers every way to the fault that the reading knows.
- **What is not a folder is opened for a moment** for a path that asks for a folder, on a system with the fault: the system opens it before the function can judge it, as the first point of section 12 of 135 says of every path. A named pipe behind such a path is opened without waiting and closed.
- **The source of F5 has no number.** A caller that reads `raw_os_error()` to know `ENOTDIR` gets `None` for it. Callers compare kinds (T7 of 135), and no code of the product reads the number of an error of `open_regular`.
- **The tests cannot tell one release of macOS from another**, so no case expects of macOS 26 what it does not expect of macOS 27.
- **As the user 0 the staging `mode` stages nothing**, by the reading: that user is not asked for a cached right. Every run of the loop and of the runner is a run of an ordinary user.
- **`set_socket_mode` keeps the exposure** until the task proposed in section 15 is done: on macOS, by the reading, a path that ends in `/` behind a link to a socket can change the mode of that socket. Not seen, and no caller in the product (D16).
- **Other questions of the product that end in `/`** were searched for by pattern only (section 14).

## 17. Assumptions, and what is for the person

The assumptions are also in `docs/open-questions.md`, section `## 035-platform-open-slash-macos-26`.

- **A1.** The failure is the system losing its check for a `/` behind what is not a folder, on the way through the text of a link; the code of the function did what it was written to do (4.3; by reading, not by a run).
- **A2.** The level is P1: against 135, L2 and K1, and reachable by no caller of the product (D1, 3.2).
- **A3.** The function holds the promise itself, by the text of the path; for `Follow` and `Refuse`; with `.` and `..` at the end (D3, D4, D5).
- **A4.** The refusal is an `Io` with a source of the function, of the kind `NotADirectory` and without a number; no variant is added (D6).
- **A5.** After a failed open such a path is named only as a folder (D7).
- **A6.** No frozen line changes. The task adds a target, and one of its cases asks the system and judges none of its answers (D10), as 139 has one.
- **A7.** The limit of `Follow` is written down and not closed (D12).
- **A8.** The macOS of the runner is a system that Pero supports (034, A7; 139, A1).
- **A9.** The run on the runner follows the numbers of 139: three starts, 45 minutes, no start between 10:30 and 12:00 UTC (139, A7).
- **A10.** The specification of 135 is amended in place, with marks (D14).
- **A11.** `set_socket_mode`, which by the reading has the same exposure and of which nothing was seen, is left to a task of its own (D16).

For the person:

1. **Which releases of macOS Pero supports.** The concept names none. This is the third fault that only the runner with macOS 26 showed (139, 034, 035), and the loop runs macOS 27.
2. **The starts of `check-macos`** for the pushed branch need the approval of the person at the prompt, up to three, as section 13 says.
3. **`LastLink::Follow`.** It has no caller in the product (034 asked whether it stays). This task adds a reason to take it out: with `Follow` the function cannot hold “a path that asks for a folder gets no file” for the text of a link that the system follows (section 16). Removing it would be a task of its own.
4. **A wider search** for questions to the system that end in `/` (section 14). In the crate of this task the design found one more function with the exposure, `set_socket_mode`, and proposes a task for it (section 15). In the other crates it searched by pattern only, found no code that gives the system such a path, and proposes no task. Nothing is asked unless the person wants a search of every path of an operator.
5. **The order of two publishes.** Until this task is merged and the branch of 028 holds it, a macOS run on the branch of 028 can fail in case 15 again, by chance (V7). The design recommends that this task is published before 028 is published again.

## 18. Not verified

- Nothing ran on macOS 26. Whether the fault comes under the stagings, and what else that system answers, is first known from the run of section 13.
- The sources that were read are of a published tag, not of the build of the runner; no source of macOS 27 is published.
- No staging of the design made macOS 27.3.1 or Linux give the file. So the path of the function that refuses an opened regular file ran only in unit tests and under the stand-in.
- The cases of the new target ran as a one-file prototype with three tests, not as the six tests of Q6; its lines had another wording than Q11; and the fifth question of case 1 did not run on Linux.
- `set_socket_mode` was read, not run: that its look on macOS can be answered wrongly is the reading of 4.3 applied to its code (D16).
- The amendments of section 11 were checked as texts: each old text stands exactly once in its file at 723da82 (`notes.md`). They were not applied.
- That the changes of this task and of 028 in `open.rs` merge without a conflict was read from the two changes and not tried.
- The lint for the target of the other system was not run for the prototype.
