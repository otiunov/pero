# 037-platform-mode-slash-macos-26: specification

Design iteration 1. The task is a top-priority fix for merged code of 018, and of 014 for one more function that the design found on the way. `notes.md` has what the design read and ran.

The statements of section 8 carry letters: G (the function `set_socket_mode`), N (the function `write_atomic`), Q (the new acceptance target), M (the amendments), P (how it is shown) and W (the work). H is section 2, D section 5 and V section 13. Statements of other tasks are named with their task: “018, L2”.

## 1. Scope

The line of the board: “Confirmed by design review 1 of 035 (c247376, ruling 6): `set_socket_mode` of 018 has, by reading, the same exposure as `open_regular` had: on macOS it judges the path with one `symlink_metadata`, so a path that ends in a slash behind a link to a socket could change the mode of that socket. Not seen (frozen case 15 of `platform_mode` passed in every run on macOS 26); no product caller yet. Ordinary priority; TOP PRIORITY at once if the macOS run of 035 counts a regular file for `symlink_metadata(l/)` or case 15 of `platform_mode` fails. The first task that calls `set_socket_mode` must depend on it NOW TOP PRIORITY (2027-01-01), by its own condition: the macOS 26 run of 035 (53061345296) counts a regular file for `symlink_metadata(l/)`: 17 of 200 in the staging `plain`, 200 of 200 in `mode` and in `name`. Case 15 of `platform_mode` passed in that run.” H2 has the lines of that run. By the row of design review 1 of 035, its design “gives `set_socket_mode` the rule of 035, a path that asks for a folder changes no mode, amends 018 in place, and reads `write_atomic` for the same question”.

In scope:

- `pero_platform::set_socket_mode`: a path that asks for a folder changes no mode, whatever the system answers for it (section 8, G).
- `pero_platform::write_atomic`: the design read it, as the row asks, and found the same exposure by reading. A path that asks for a folder is refused before anything is created (section 8, N). It is three lines of code; section 15 says how the part is taken out if the design reviewer rules so.
- The list of every other function of `pero-platform` that takes a path from a caller, each with a ruling (section 4), so that this is the last task of its kind in the crate.
- One new acceptance target, `platform_mode_slash`, with a case that asks the system itself and prints what it counted, and a case that counts who refused, the system or the function.
- The amendments of the specifications of 018, 014 and 135, in place (section 11).

Out of scope, each with where it belongs:

- The call of `set_socket_mode` in `Listener::bind` of `pero-api`: 164-api-socket-mode, which 300 waits for. Section 14 says what they may rely on.
- The walk of 028 and its bound on macOS 26: 036-platform-walk-bound-macos-26, designed at the same time. Nothing of `crates/pero-platform/src/sys/` or of `walk.rs` is touched here.
- The temporary file of `write_atomic`: 029-platform-write-atomic-new-file. This task changes only what the function does before it builds the temporary name.
- The private writer of the wrapper, `write_result` in `crates/pero-wrapper/src/newfile.rs`, which is a copy of `write_atomic` in another crate (section 14).
- `LastLink::Follow` of `open_regular` and its limit, which 035 wrote down.
- Which releases of macOS Pero supports: a question for the person since 139.

## 2. On record

Read from the log of the run, from the code on main 07828a7 and from the documents of 018 and 035. Nothing in the loop runs macOS 26: the Mac runs macOS 27.3.1 and Docker runs Linux.

- **H1.** Run 53061345296 of the workflow `check-macos`, on the branch of 035 at dc35e44, which holds the change of 035. The same log names the system: `config_link_premise: system macos, version 26.7.3, build 25G342, 3 processors`.
- **H2.** Case 1 of the target `platform_open_slash` asks the system itself, for a symbolic link `l` to a regular file, in three stagings (035, Q7). Its lines in that run, word for word:

  ```text
  platform_open_slash: case 1, staging plain: 200 rounds; metadata(l/): 185 NotADirectory, 15 a regular file, 0 anything else; symlink_metadata(l/): 183 NotADirectory, 17 a regular file, 0 anything else; File::open(l/): 187 NotADirectory, 13 a regular file, 0 anything else; metadata(ls): 185 NotADirectory, 15 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
  platform_open_slash: case 1, staging mode: 200 rounds; metadata(l/): 0 NotADirectory, 200 a regular file, 0 anything else; symlink_metadata(l/): 0 NotADirectory, 200 a regular file, 0 anything else; File::open(l/): 0 NotADirectory, 200 a regular file, 0 anything else; metadata(ls): 0 NotADirectory, 200 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
  platform_open_slash: case 1, staging name: 200 rounds; metadata(l/): 0 NotADirectory, 200 a regular file, 0 anything else; symlink_metadata(l/): 0 NotADirectory, 200 a regular file, 0 anything else; File::open(l/): 0 NotADirectory, 200 a regular file, 0 anything else; metadata(ls): 0 NotADirectory, 200 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
  ```

  So on that system `std::fs::symlink_metadata` of a path that ends in `/` behind a link to a regular file named the regular file: in 17 of 200 rounds when every question had a new folder, and in 200 of 200 rounds when the mode of a folder of the link’s text was changed, or that folder was renamed, before the question. A path that ends in `/.` was refused in all 600 rounds.
- **H3.** Case 6 of the same target calls `open_regular` under the same stagings and counts who refused. In that run: `plain`, `open(l/, R): 189 refused by the system, 11 refused by the function`; `mode` and `name`, `0 refused by the system, 200 refused by the function`, for `Refuse` and for `Follow`; `open(l/., R)`, 200 by the system in each staging. So the rule of 035 was shown against the fault in 825 calls, and the fault is constant under two of the three stagings.
- **H4.** In the same run the frozen target `platform_mode` of 018 passed: `test result: ok. 27 passed; 0 failed`, with `links::case_15_a_path_that_ends_in_a_slash_or_a_dot_is_resolved_by_the_system ... ok`. That case gives `set_socket_mode` the paths `t/ls/` and `t/ls/.` behind a link to a socket, once each, in a folder that is new for the case. It passed in the three runs on that system before as well: 53008539593, 53028432763 and 53032967790 (035, H7 and H8).
- **H5.** `set_socket_mode` on main (`crates/pero-platform/src/mode.rs`, `src/sys/`): the mode is checked, then the path goes to the system part as it is. On macOS that part asks `std::fs::symlink_metadata(path)` once; when the answer is a socket, it changes the mode of the entry with the device and the number of that answer, through `/.vol` (018, R5). On Linux it opens the path with `O_PATH | O_NOFOLLOW`, asks the handle what it is, and changes the mode through the handle (018, R3).
- **H6.** `write_atomic` on main (`crates/pero-platform/src/fs.rs`): the temporary name is built from `path.file_name()`, which for `dir/l/` and for `dir/l/.` is `l`; the temporary file is created beside it; and `std::fs::rename(temporary, path)` is given the path as it was given.
- **H7.** No code outside `crates/pero-platform/` names `set_socket_mode` (searched). `Listener::bind` in `crates/pero-api/src/server/socket.rs` does not call it yet, and refuses in its first step, by the text, a socket path that ends in `/`. The two callers of `write_atomic` in the product, `crates/pero-state/src/file/io.rs` and `crates/pero/src/store.rs`, give it paths that the state store builds from names.
- **H8.** What was not counted in any run: what that system answers for a `/` behind a link to a *socket*; what it answers for a `/` behind an entry that is reached through no link at its last part; what `rename` does with such a path.

## 3. Is `set_socket_mode` exposed

**Yes, on macOS, by reading; for a regular file the wrong answer of its look was seen, for a socket nothing was counted.**

### 3.1 What each call gets, and what the function then does

The path is `t/l/`, with one or more slashes, where `t/l` is a symbolic link. “Refuses” is what POSIX has and what macOS 27.3.1 and Linux answered in every round of the design (section 12). “Names the target” is what the system of H1 answered for a link to a regular file: in 17 of 200 rounds in the staging `plain`, in 200 of 200 in `mode` and in `name`.

On macOS, the code of main:

| `t/l` leads to | The look `symlink_metadata(t/l/)` | The change by number | The answer of the function | Right by 018? |
| --- | --- | --- | --- | --- |
| A socket, the system refuses | `ENOTDIR` | Not made | `Io` with the kind `NotADirectory` | Yes (L2) |
| A socket, the system names the target | The socket behind the link, with its device and its number | Made: **the socket behind the link gets the mode** | `Ok(())` | **No.** L2 names `Io` with `NotADirectory`; the function followed a link, which is what it exists to exclude (L1, S1) |
| A regular file, the system refuses | `ENOTDIR` | Not made | `Io` with `NotADirectory` | Yes (P2) |
| A regular file, the system names the target (seen, H2) | The regular file | Not made: the kind is not a socket | `RegularFile` | Wrong answer, nothing changed: P2 names `Io` with `NotADirectory` for a regular file where a folder is expected |
| A folder | The folder, on every system | Not made | `NotASocket` with `Folder` | Yes (L2) |
| Nothing (a link that leads nowhere) | `ENOENT` | Not made | `Io` with `NotFound` | Yes (P1) |

On Linux the handle is opened with the same path; Linux refused such a path in every round, so the rows “the system refuses” are the only ones there. Nothing about Linux was seen to be wrong.

For `t/l/.` and `t/l/..` the system of H1 refused in all 600 rounds (H2), as the reading of 035 expects (035, 4.3), so these paths are not exposed by what was seen. The rule covers them all the same (D3).

A link at the last part of a path that does **not** ask for a folder is not followed by the look, on any system: `lstat` follows no link there, and on the system of H1 that held in every run: the cases 14, 23, 24 and 50 of `platform_mode`, which give the function a link at the last part, are among the 27 that passed (H4). So `set_socket_mode` has no limit like the one that `LastLink::Follow` has for `open_regular`: the function follows a link at the last part only when the text of the path asks the system to, and those texts are exactly the ones of the rule.

**The worst outcome:** the mode of a socket that the caller did not name is changed, through a link, with `Ok(())`. With the mode `0o666` that opens a socket of the daemon’s user to every user of the machine.

### 3.2 Why case 15 of `platform_mode` passed with the fault in the same run

The case makes one call for `t/ls/`, in a folder that is new for the case: the shape of the staging `plain`. In that staging the system of H1 gave the wrong answer in 17 of 200 rounds (H2), about one call in twelve, and that for a regular file. So even if a socket is answered like a regular file, each run had about eleven chances in twelve to pass, and four runs in a row pass in about seven cases of ten. **The four green runs say almost nothing.** Case 15 of `platform_open`, which has the same shape, failed once in three runs by the same draw (035, H3, H8).

Whether the look is answered wrongly for a socket at all is not known (H8). The reading of 035 (its 4.2, 4.3) makes no difference between kinds: the check that is lost is “the entry is not a folder”. The new target counts it (Q9).

### 3.3 The level, and who can reach it

**P1.** On a system with the fault the function contradicts its specification (018, L2; and for the changed mode L1 and S1). It is by reading for a socket and seen for a regular file, where the harm is a wrong error name.

It is not P0: nothing in the product can reach it today. No code calls the function (H7), and the bind that will call it refuses a socket path that ends in `/` by its text. It would be P0 in the first caller that gave the function a path of an operator unchanged: so the fix belongs in the function, and the first task that calls it waits for this one (the board has that on the row).

### 3.4 Linux

Nothing about Linux was seen to be wrong, and nothing is read to be wrong. For a path that asks for a folder the code of main opens the path with `O_PATH | O_NOFOLLOW` and asks the handle. The design ran every row of the cases 2 to 5 on Linux, on ext4, twice: through the way of main, with the rule taken out of the prototype, and through the code of the task (section 12). Both gave the same answer in every row: `Io` with the kind `NotADirectory` for a socket, a regular file, a link to one of them and a link to such a link, followed by any of the five tails of G11; `Folder` for a folder and for a link to one; `Io` with the kind `NotFound` for a missing name and for a link that leads nowhere. Every refusal was one of the system: it carried a number.

The remedy stands in the part of the function that both systems share (D7). What it changes on Linux, for a path that asks for a folder and for no other:

- The function asks the path once, with `lstat`, where it opened a handle and asked the handle. The answers are the same in every row that was measured, so every frozen case and every row of G11 has the answer of main.
- No descriptor is made for such a path. A process that has no free descriptor got `Io` with the error of the open for it; it now gets the answer of the question. That is the one difference that a caller could observe, and it takes no refusal of a wrong entry away: such a path never changed a mode on Linux.
- `/proc` is not touched for such a path, so `NoProc` cannot come for it. It could not come before either: it needs a socket behind the handle, and Linux gave no handle of a socket for such a path.

For every other path the Linux way is the one of main, byte for byte (G10).

## 4. The other functions of the crate

Every public function of `pero-platform` that takes a path from a caller, and the private ones that ask the system about a path, with one ruling each. “Exposed” means: on a system with the fault of H2, a path that asks for a folder can make the function do what its specification excludes.

| Function | What it asks the system, with which path | Ruling |
| --- | --- | --- |
| `open_regular` (135) | One open of the path as it is given, then the handle | **Already fixed by 035**: a path that asks for a folder gets no file. Its limit for `LastLink::Follow` and a link whose own text ends in `/` stands (035, section 16); H2 counts `metadata(ls)` as a regular file, so that limit is real on the system of H1. `Follow` has no caller in the product |
| `set_socket_mode` (018) | macOS: `symlink_metadata` of the path as it is given. Linux: an open of it with `O_PATH \| O_NOFOLLOW` | **Exposed** on macOS, section 3. Fixed by this task |
| `write_atomic` (014) | `File::create` of the temporary name beside the path; `rename(temporary, path)` with the path as it is given | **Exposed, by reading; not seen** (H8). For `dir/l/` with `l` a link to a regular file, a system that loses the `/` behind the link would let the rename replace the file behind the link, or the link, where every other system refuses; 014, AW3 says of a link that “the file it pointed to is not changed”, and AW9 that after an error what was at the path is unchanged. Its two callers build their paths from names (H7), so nothing reaches it today. Fixed by this task (N) |
| `open_walked`, `walk_path` (028) | Every question is about a *walked* path that the walk builds itself from `/`, name by name (`with_name` in `crates/pero-platform/src/walk.rs`): `std::fs::symlink_metadata` of it, `sys::hold_link` of it, and `open_regular` of it with `Refuse`. `parts` drops empty parts and `.`, and a `..` is a step up in the walked path. A `/` at the end of the text is kept as a mark and asked as `<walked path>/.` | **Not exposed.** Confirmed from the code: no question ends in `/`. A walked path ends in a name; the only question with a dot is the mark, on a path without a link at its last name, and H2 shows `/.` refused in 600 of 600 rounds even behind a link. The answer of that mark is used to refuse what is not a folder |
| `FileClock::open`, `clock_from_env` | `std::fs::read_to_string` of the path of `PERO_TEST_CLOCK` | **Not exposed.** The read follows links by design and promises no refusal; it is the test clock, and it changes nothing |
| `sys::hold_link` (private) | An open of the path it is given, for the link itself | **Not exposed.** Its one caller is the walk, with a walked path and a name |
| `sys::proc_fd::set_mode`, `change_by_number`, and the reads of the state of a process and of a group on Linux (private) | Paths that the crate builds from numbers: `/proc/self/fd/<n>`, `/.vol/<device>/<number>`, `/.vol/<device>/@`, `/proc/<pid>/stat` | **Not exposed.** No part of such a path comes from a caller |
| `process_start`, `process_is_alive`, `process_group_has_members`, `send_signal`, `user_by_uid`, `current_uid`, `host_name`, `Pid::current` | No path | Not exposed |

After this task no public function of the crate gives the system a path of a caller that asks for a folder and then acts on what the system names for it, with the one written limit of `Follow`.

## 5. Decisions

- **D1. The verdict: a fault of the function against its specification on a system that Pero runs on, P1; the frozen case 15 is right.** *From:* 018, L2, L1, S1; `CLAUDE.md`, “Findings and limits”; section 3.
- **D2. The remedy does not rest on what the system answers.** For a socket nothing was counted, and for a regular file the system answered differently from round to round. The function must hold its promise whatever the system answers for such a path. *From:* 035, D2; the task.
- **D3. The rule is the rule of 035, with the same function.** A path asks for a folder when its bytes end with `/`, or when its last part is `.` or `..`; the empty path asks for none (135, O10; 035, F2). `set_socket_mode` and `write_atomic` call `asks_for_a_folder` of `src/open.rs`, which becomes visible inside the crate. One rule and one function for the three functions of the crate that take the path of a caller: a second copy could drift. `.` and `..` at the end count although the system of H1 refused them: the rule costs one comparison and leaves nothing to a reading. *From:* 035, D3, D5; design review 1 of 035, ruling 6.
- **D4. A path that asks for a folder changes no mode, and the part that changes a mode is not called for it.** The function does not ask the system part and then mistrust its answer: a change cannot be taken back. It answers such a path before, in `src/mode.rs`, on both systems. *From:* 018, M4 (an `Err` means that nothing was changed), S1.
- **D5. Such a path is asked about once, and the answer is trusted for one thing: a folder.** 018, K3 and L2 and the frozen case 15 name `NotASocket` with `Folder` for a folder written with a `/`, so the function must tell a folder from the rest, and that needs one question. It is the question that macOS asked before, `std::fs::symlink_metadata` of the path as it was given. When it names a folder, the answer is `Folder`; when it fails, `Io` with its error; in every other case the `Io` of D6. A wrong answer of the system can then change the name of a refusal and nothing else. *From:* 018, K3, L2; 035, D7.
- **D6. The refusal is an `Io` whose source the function makes: the kind `NotADirectory`, no number of the system, the fixed text of 035.** It is the answer that 018, L2 names and that the frozen case 15 expects, and it is the same error as `open_regular` makes, with the same constant. No variant is added to `SocketModeError`: the enum is not `#[non_exhaustive]`, and 164 will match it. “No number” tells the refusal of the function from one of the system, so that a run can count who refused. *From:* `CLAUDE.md`, “Errors”; 035, D6; 018, L2, E1.
- **D7. The rule stands in `src/mode.rs`, for both systems, and `src/sys/` is not touched.** Linux was not seen to be wrong. But the rule is text and needs no choice by system; a rule in `src/sys/macos.rs` would be compiled and tested on one system only and would make `set_socket_mode` answer a path by two different ways. For such a path Linux now asks the one question that macOS asks and makes no handle; its answers are the same (section 12). It also keeps this task out of the files that 036 works in. *From:* `CLAUDE.md`, “Platform module” (both branches are compiled and tested on both systems); 018, W2.
- **D8. The mode is checked first, as before.** A mode beyond the nine bits is `Mode` for every path, a path that asks for a folder included, and the system is not asked. *From:* 018, B1, M1.
- **D9. The private shape is bound, so that a unit test can give the function the situation of the runner on every machine.** The question about the path is a parameter of a private function. A unit test gives it an answer that names a socket for a path that asks for a folder: that is what the system of H1 is expected to answer, and the test then sees that no mode is changed. The code review of 035 found no test that ran its rule through the public function on a machine without the fault (its P3 finding 1); this closes the same gap here. *From:* 035, D9; `CLAUDE.md`: tests do not depend on a system that is not at hand.
- **D10. `write_atomic` refuses a path that asks for a folder with `NoFileName`, before it creates anything.** Such a path names no file. On a system without the fault the call never succeeded for it: the rename is refused (section 12), after a temporary file was made and removed. So the change takes no success away; it changes which error names the refusal, from `Rename` or `Create` to `NoFileName`, and it makes the refusal the function’s own. No variant is added. *From:* 014, AW6, AW3, AW9; D2, D3.
- **D11. No frozen line changes; the task adds one target.** Case 15 of `platform_mode` states the contract and passes with the change, on a system with the fault too (section 12). Case 66 of `platform` names paths that had no file name before. *From:* `CLAUDE.md`, “Tests”.
- **D12. The new target has a case that asks the system and judges none of its answers, and a case that counts who refused.** The first says, in one run, what the system of that run answers for a `/` behind a link to a socket, for a `/` behind the socket itself, for `/.`, and what a rename does. The second says how often the function refused what the system had named, and checks the mode of the socket after every call. Both run the three stagings of 035, under two of which the fault was constant (H2): so one run can show the fix against the fault. *From:* 035, D10, Q7 to Q11; 139, D8.
- **D13. The target gives the function no path outside its temporary folders.** `set_socket_mode` changes entries and `write_atomic` writes. The paths that are only dots or `/` are held by unit cases that give them to private functions which ask nothing. *From:* 018, T2.
- **D14. Every text keeps apart what was seen and what was read.** *Seen:* on one release of macOS, `symlink_metadata` of a path that ends in `/` behind a link to a regular file named that file. *Read, not seen:* the same for a link to a socket, and that `set_socket_mode` would then change that socket; the same for `rename`. *Seen to be refused:* `/.` behind such a link. No text names a release that a later run could prove wrong. *From:* 035, D13.
- **D15. The specifications of 018, 014 and 135 are amended in place, with marks**, as 035 amended 135: a pointer paragraph, the new text with a mark, and statements here that the files hold exactly the new texts. 035 is a record and is not amended. *From:* 035, D14.
- **D16. The condition of the merge is the Linux check and one run of `check-macos` on the pushed branch**, by the rules of 139, 034 and 035 (section 13). What makes the fix hold is D4 with D9; the run checks that against the real system and brings its counts to the board. *From:* the task; 035, D15.

## 6. The remedies

The recommendation is **(a)**, and the sections that follow specify it.

| | What it is | Why, or why not |
| --- | --- | --- |
| **(a)** | For a path that asks for a folder, by its text: one question, and never the part that changes a mode. A folder is `Folder`, a failed question is its error, everything else is an `Io` of the function’s own | Holds on every system whatever the system answers, because no change is ever made for such a path. Changes no answer of a system without the fault, so every frozen case stays. One rule for both systems, tested on both. A unit test stages the answer of the runner on every machine |
| (b) | Refuse every such path by its text alone, with the `Io` of the function, and ask nothing | Simpler by one question. But a folder written with a `/` would be `Io` and no longer `NotASocket` with `Folder`: against 018, K3 and L2, and three rows of the frozen case 15 would change |
| (c) | Keep the system part and refuse afterwards when the path asked for a folder | The mode is changed by then. An error after a change is against 018, M4 |
| (d) | The rule in `src/sys/macos.rs` only, where the look is | The smallest diff on the system that showed the fault. But the rule would be compiled and tested on macOS alone, `mode.rs` would still hand such a path to a part that can change, and the file is one that 036 may change. Nothing about the rule is of one system |
| (e) | On macOS, cut the slashes off and look at the rest | Then `t/l/` is the link `t/l` and would be refused as `Link`, where L2 names `Folder` for a link to a folder; and the function would judge a path other than the one it was given |
| (f) | Leave the function, write a limit, and let the first caller refuse such paths | The bind already refuses a `/` at the end (H7). But the function is public and its specification names the answer; a rule for callers is what `CLAUDE.md` keeps out of them (“Platform module”), and 035 decided the same for `open_regular` |
| (g) for `write_atomic` | Leave it and write a limit: its callers build their paths from names | True today. But the function would then replace a file through a link on a system with the fault, with `Ok`, and the rule is three lines that take nothing away on a system without it. Section 15 says how this part is taken out if the reviewer rules for (g) |

## 7. The interface

### 7.1 Public: unchanged

No public item, variant, field, derive, signature or message of `pero-platform` is added, removed or changed. As on main 07828a7:

```rust
pub fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError>;

#[derive(Debug, thiserror::Error)]
pub enum SocketModeError {
    Mode { path: PathBuf, mode: u32 },
    RegularFile { path: PathBuf },
    NotASocket { path: PathBuf, kind: EntryKind },
    NoProc { path: PathBuf, #[source] source: std::io::Error },
    NoVol { path: PathBuf, #[source] source: std::io::Error },
    Io { path: PathBuf, #[source] source: std::io::Error },
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), AtomicWriteError>;

#[derive(Debug, thiserror::Error)]
pub enum AtomicWriteError {
    NoFileName { path: PathBuf },
    Create { temp: PathBuf, #[source] source: std::io::Error },
    Write { temp: PathBuf, #[source] source: std::io::Error },
    Rename { temp: PathBuf, path: PathBuf, #[source] source: std::io::Error },
}
```

The messages are those of main, which 018, section 4 and the specification of 014 name: `cannot change the mode of the socket <path>` for `Io`, `<path> is a folder, not a socket` for `NotASocket` with `Folder`, `cannot write to <path>: the path has no file name` for `NoFileName`.

### 7.2 The answers for a path that asks for a folder

A path *asks for a folder* when `path.as_os_str().as_bytes()` ends with `/`, or when its last part is `.` or `..`. The last part is the bytes behind the last `/`, and the whole path when it holds no `/`. The empty path asks for none. These ask for a folder: `/`, `//`, `a/`, `a//`, `/a/b/`, `.`, `..`, `a/.`, `a/..`, `/.`, `/..`, `./`, `../`, `a/./`, `a/../`. These do not: the empty path, `a`, `/a`, `a/b`, `./a`, `../a`, `a/.b`, `a/b.`, `a/...`, `...`, `.a`, `a.`, `a/..b`. It is 135, O10, and the same private function.

`set_socket_mode`, for such a path, in this order:

| What holds | The answer |
| --- | --- |
| The mode has a bit outside `0o777` | `Err(SocketModeError::Mode { path, mode })`; the system is not asked |
| The one question, `std::fs::symlink_metadata(path)`, names a folder | `Err(SocketModeError::NotASocket { path, kind: EntryKind::Folder })` |
| The question fails | `Err(SocketModeError::Io { path, source })` with the error of the question, unchanged |
| The question names anything else: a socket, a regular file, a symbolic link, a named pipe, a device | `Err(SocketModeError::Io { path, source })` with a source that the function makes |

The made source is `std::io::Error::new(std::io::ErrorKind::NotADirectory, "the path asks for a folder and the entry is not a folder")`: `source.kind()` is `NotADirectory`, `source.raw_os_error()` is `None`, and `source.to_string()` is exactly that text. It is the constant `NOT_A_FOLDER` of `src/open.rs`. The whole error prints `cannot change the mode of the socket <path>`.

In every row `path` is the path that was given, byte for byte, with its `/` or its dots. Nothing on the file system is changed in any row, and the answer is never `Ok(())`, `RegularFile`, `NoProc`, `NoVol`, or `NotASocket` with a kind other than `Folder`.

`write_atomic`, for such a path: `Err(AtomicWriteError::NoFileName { path })`, with the path that was given, byte for byte. The system is not asked and nothing is created.

### 7.3 Private: bound

In `crates/pero-platform/src/open.rs` two items become visible inside the crate, with no other change than the two words and the comment of 7.4:

```rust
pub(crate) const NOT_A_FOLDER: &str = "the path asks for a folder and the entry is not a folder";

pub(crate) fn asks_for_a_folder(path: &Path) -> bool;
```

In `crates/pero-platform/src/mode.rs`, two private functions with these names and signatures. The bodies are those of the prototype; the developer may write them otherwise as long as the statements hold.

```rust
use std::fs::FileType;
use std::io;

use crate::open::{EntryKind, NOT_A_FOLDER, asks_for_a_folder};

pub fn set_socket_mode(path: &Path, mode: u32) -> Result<(), SocketModeError> {
    set_with(path, mode, |path| {
        std::fs::symlink_metadata(path).map(|seen| seen.file_type())
    })
}

/// [`set_socket_mode`] with the question about a path that asks for a folder given as `look`.
/// The mode is checked first. A path that asks for a folder is asked about once, with `look`,
/// and is answered by [`folder_answer`]: the system part, which changes a mode, is never
/// called for it. Every other path goes to the system part as it is, and `look` is not called.
fn set_with(
    path: &Path,
    mode: u32,
    look: impl FnOnce(&Path) -> io::Result<FileType>,
) -> Result<(), SocketModeError> {
    if mode & !PERMISSION_BITS != 0 {
        return Err(SocketModeError::Mode {
            path: path.to_path_buf(),
            mode,
        });
    }
    if asks_for_a_folder(path) {
        return Err(folder_answer(path, look(path)));
    }
    sys::set_socket_mode(path, mode).map_err(|failure| error_of(path, failure))
}

/// The error for a path that asks for a folder, from what the one question about it named: a
/// folder is `NotASocket` with the kind `Folder`, a question that failed is `Io` with its
/// error, and anything else is the `Io` that the function makes itself. Asks the system
/// nothing.
fn folder_answer(path: &Path, seen: io::Result<FileType>) -> SocketModeError {
    let path = path.to_path_buf();
    match seen {
        Ok(file_type) if file_type.is_dir() => SocketModeError::NotASocket {
            path,
            kind: EntryKind::Folder,
        },
        Ok(_) => SocketModeError::Io {
            path,
            source: io::Error::new(io::ErrorKind::NotADirectory, NOT_A_FOLDER),
        },
        Err(source) => SocketModeError::Io { path, source },
    }
}
```

`set_socket_mode` is one call of `set_with` with the closure above and nothing else. `set_with` is the only caller of `folder_answer` and of `sys::set_socket_mode` outside the tests. `error_of`, `PERMISSION_BITS`, `SocketModeError` and everything of `src/sys/` are unchanged.

In `crates/pero-platform/src/fs.rs` the check stands in front of everything else of `write_atomic`, in the place of the `let … else` that returns `NoFileName` today:

```rust
let file_name = match path.file_name() {
    Some(file_name) if !crate::open::asks_for_a_folder(path) => file_name,
    _ => {
        return Err(AtomicWriteError::NoFileName {
            path: path.to_path_buf(),
        });
    }
};
```

Nothing else of the function changes: the temporary name, `File::create`, the write, the rename and `remove_temporary` are as on main.

### 7.4 The comments

Six places. Each new text is given character for character; the lines are those of main 07828a7. The design built the documentation of the crate with these texts, with warnings as errors (section 12).

**(1)** `src/mode.rs`, the module comment, lines 3 and 4. Old:

```rust
//! This file checks the mode and turns the failure of the system part into the public error.
//! How the entry is judged and changed differs by system and lives in `crate::sys`.
```

New:

```rust
//! This file checks the mode, answers a path that asks for a folder by itself, and turns the
//! failure of the system part into the public error. How the entry is judged and changed
//! differs by system and lives in `crate::sys`.
```

**(2)** `src/mode.rs`, the comment of the variant `SocketModeError::Io`: its five lines stay, and four lines are added after the line that ends `Nothing was changed.`:

```rust
    ///
    /// The value is also the answer for a path that asks for a folder and names something
    /// that is not one: the source is then an error that the function makes itself, of the
    /// kind `NotADirectory` and without a number of the system. Nothing was changed.
```

**(3)** `src/mode.rs`, the comment of the field `source` of that variant. Old:

```rust
        /// The error of the call that failed.
```

New:

```rust
        /// The error of the call that failed, or the error that the function makes for a
        /// path that asks for a folder and names something that is not one.
```

**(4)** `src/mode.rs`, the comment of `set_socket_mode`: a new paragraph between the paragraph `**Links.**`, which ends `The path is given to the system as it is.`, and the paragraph `**The mode.**`. Both stay as they are.

```rust
/// **A path that asks for a folder** changes no mode, on either system and whatever the
/// system answers for it. A path asks for a folder when it ends in `/`, or when its last part
/// is `.` or `..`. The function then asks the system one question about the path and changes
/// nothing: a folder is refused with [`SocketModeError::NotASocket`] and
/// [`EntryKind::Folder`], a question that fails with its error, and everything else that the
/// question names, a socket included, with a [`SocketModeError::Io`] of the kind
/// `NotADirectory` that the function makes itself and that carries no number of the system.
/// The refusal does not rest on the system. One release of macOS was seen to answer the
/// question about a path that ends in `/` behind a symbolic link to a regular file with that
/// file, where a system has to refuse. Had it answered so for a link to a socket, a function
/// that trusted the answer would have given that socket the mode.
///
```

**(5)** `src/open.rs`, the comment of the constant `NOT_A_FOLDER`, lines 19 and 20. Old:

```rust
/// The text of the error that [`open_regular`] makes itself, for a path that asks for a
/// folder when the system opened something that is not one.
```

New:

```rust
/// The text of the error that [`open_regular`] and [`crate::set_socket_mode`] make
/// themselves, for a path that asks for a folder when what the system opened or named is not
/// one.
```

**(6)** `src/fs.rs`. A new paragraph at the end of the comment of `write_atomic`, after the line `/// permissions of a newly created file.`:

```rust
///
/// A path that asks for a folder names no file: one that ends in `/`, or whose last part is
/// `.` or `..`. It is refused with [`AtomicWriteError::NoFileName`] before anything is created,
/// and the system is not asked, so the rename is never given such a path and the answer does
/// not rest on what a system makes of a `/` behind a symbolic link.
```

And the comment of the variant `AtomicWriteError::NoFileName`. Old:

```rust
    /// The path names no file, as `/`, `..` and the empty path do.
```

New:

```rust
    /// The path names no file: it has no file name, as `/`, `..` and the empty path, or it asks
    /// for a folder, as `a/` and `a/.` do.
```

Nothing else of the three files changes outside the tests. `src/mode.rs` and `src/open.rs` hold none of the texts `unsafe`, `target_os` and `libc::`, in a comment either (018, W2; case 22 of `platform_mode`, case 26 of `platform_open`), and `src/open.rs` keeps what case 25 of `platform_mode` and 035, F12 read in it.

## 8. Statements

“The call” is one call of `set_socket_mode(path, mode)` in the statements G, and one call of `write_atomic(path, bytes)` in the statements N.

### `set_socket_mode`

- **G1.** The public interface is that of 7.1, as on main 07828a7: nothing is added, removed or changed, and the messages of `SocketModeError` are unchanged.
- **G2.** Whether a path asks for a folder is decided by `asks_for_a_folder` of `src/open.rs`, by the text of the path alone (7.2; 035, F2). The system is not asked for it, and the bytes need not be UTF-8.
- **G3.** The mode is checked first: a mode with a bit outside `0o777` is `Mode` with the path and the mode as they were given, also for a path that asks for a folder, and then the system is asked nothing (018, B1).
- **G4.** For a path that asks for a folder the call changes no mode and nothing else on the file system, and it is never `Ok(())`: on every system, and whatever the system answers for the path. The system part `sys::set_socket_mode`, which is the only code of the crate that changes a mode, is not called for such a path.
- **G5.** For such a path, when the mode is accepted, the call asks the system exactly one question, `std::fs::symlink_metadata` of the path as it was given, on both systems. It makes no handle, opens nothing, and touches neither `/proc` nor `/.vol`.
- **G6.** When the question names a folder, the call is `NotASocket` with `EntryKind::Folder`.
- **G7.** When the question fails, the call is `Io` with the error of the question, unchanged: with its number when the system gave one, and for a path with a NUL byte the error of the kind `InvalidInput` without a number that `std` makes before it asks the system (018, P3).
- **G8.** When the question names anything that is not a folder, a socket and a regular file included, the call is the `Io` of 7.2: a source of the kind `NotADirectory`, without a number of the system, whose text is exactly `the path asks for a folder and the entry is not a folder`.
- **G9.** So for a path that asks for a folder the call is one of `Mode`, `NotASocket` with `Folder`, and `Io`. It is never `RegularFile`, `NoProc`, `NoVol`, or `NotASocket` with another kind.
- **G10.** For a path that does not ask for a folder nothing changes: every statement of 018 holds for it as before, every answer is the one of main 07828a7, and the question of G5 is not asked. A socket whose name is `...`, `a.`, `.b`, `..c` or `d..` gets the mode as any other.
- **G11.** On a system that resolves such paths as POSIX has it, and when nothing changes the path during the call, the answers are, each with the path as it was given and for a mode that is accepted:
  - (a) what is not a folder, which is a socket, a regular file, a link to one of them or a link to such a link, followed by `/`, `//`, `/.`, `/./` or `/..`: `Io` with the kind `NotADirectory`;
  - (b) a folder, directly or behind a link, followed by one of those five tails; a folder that the user may neither read nor enter, followed by `/` or `//`; and the paths `.`, `..`, `./`, `../`, `/`, `//`, `/.` and `/..`: `NotASocket` with `Folder`;
  - (c) a name that is missing, or a link that leads nowhere, followed by one of the five tails: `Io` with the kind `NotFound`.

  These are the answers of main on such a system, on macOS and on Linux: the task changes none of them.
- **G12.** The `path` of every error is the path that was given, byte for byte (018, E1).
- **G13.** The private shape is that of 7.3: `set_with` and `folder_answer` with these names and signatures; `set_socket_mode` is one call of `set_with` with `std::fs::symlink_metadata` as the question; `set_with` checks the mode, then the text of the path, and calls the system part only for a path that asks for no folder; `folder_answer` asks the system nothing. `asks_for_a_folder` and `NOT_A_FOLDER` are `pub(crate)` and are not copied.
- **G14.** The comments hold the texts (1) to (5) of 7.4, character for character. The two new private functions have comments that say what 7.3 says of them, in words that the developer may choose. No other comment that `src/mode.rs` and `src/open.rs` have on main changes.
- **G15.** The call does not panic, and the code that the task adds outside the tests has no `unwrap`, `expect` or `panic`, no `unsafe`, no `cfg(target_os)` and no `libc::`. Nothing under `crates/pero-platform/src/sys/` changes.

### `write_atomic`

- **N1.** The public interface is that of 7.1; the messages of `AtomicWriteError` are unchanged.
- **N2.** A path that asks for a folder (G2) gives `AtomicWriteError::NoFileName` with the path that was given, byte for byte. The system is asked nothing: no temporary file is created, nothing is written, renamed or removed, and what the path or a link on it names is unchanged.
- **N3.** For every other path nothing changes: 014, AW1 to AW11 hold as before, and a path without a file name is `NoFileName` as before. A file whose name is `...`, `a.`, `.b`, `..c` or `d..` is written as any other.
- **N4.** The check of N2 stands in front of everything else of the function (7.3), and the comments hold the two texts (6) of 7.4, character for character. Nothing else of `src/fs.rs` changes outside the tests.
- **N5.** On a system that resolves such paths as POSIX has it, no call of main succeeded for a path that asks for a folder: the rename was refused, and the answer was `Rename` or `Create` (section 12). So N2 turns no success into a refusal.

### The target `platform_mode_slash`

- **Q1.** The target is the folder `tests/acceptance/tests/platform_mode_slash/` with a `main.rs`. It uses `std`, `tempfile` and `pero_platform`, and nothing else. It has no `cfg(target_os)` and no `unsafe`, starts no process and no thread, uses no network and no clock, never sleeps and waits for nothing. Both systems run every case, and no case expects different things of Linux and of macOS.
- **Q2.** Every case makes its entries in temporary folders that remove themselves. A temporary folder is `tempfile::tempdir()`; when its path has more than 80 bytes it is dropped and `tempfile::tempdir_in("/tmp")` is taken; when that path has more than 80 bytes too, the case fails with a message that names the length (018, T3: a socket path has a limit of about 104 bytes on macOS and 108 on Linux). The longest path of a bind in the cases is the folder and 7 bytes, `/x/dd/s`. **No path outside such a folder is given to `set_socket_mode` or to `write_atomic`**, and no case names an entry outside its folders in any other call. No case changes the current folder of the process. A case that takes the rights of a folder away gives them back before it judges an answer.
- **Q3.** A path is given to a function as the case writes it, byte for byte: `t/<rest>` is the path of the temporary folder, a `/` and `rest`, joined as bytes, so that a `/` or a `.` at the end reaches the function. A path in an error is compared with the path that was given by its bytes, `as_os_str().as_bytes()`.
- **Q4.** Of an `Io` a case compares the path and `source.kind()`, never the text of the system and never a number. It asks `source.raw_os_error()` for one thing: to tell an error of the system, which has a number, from the error of G8, which has none; and when there is no number, the text of the source must be exactly the one of G8.
- **Q5.** A case that cannot make what it needs fails with a message that names what is missing: a socket that cannot be bound, a link that cannot be made, a mode that the volume does not keep. No case passes without its check. A failure names the call and the answer; in the cases 1 and 5 also the staging and the round. Such a failure names an answer: it is never flaky and is never run again to make it pass.
- **Q6.** The target has six tests, one for each of the cases 1 to 6 of `test-cases.md`, and the number in a test name is the number of its case.
- **Q7. The stagings.** A staging is a set of entries and a *step*, which is done before every single question or call of a round, so that every question is the first after its step. In each staging `S` is a socket file with the mode `0o755`: `std::os::unix::net::UnixListener::bind(S)`, the listener dropped at once, then the mode set and read back. `F` is a regular file with the four bytes `body`. `t/ls` is a symbolic link whose text is the absolute path of `S`, and `t/lf` one whose text is the absolute path of `F`, each as the temporary folder is named, not made canonical.
  - `plain`: the step makes a new temporary folder `t` with `S` = `t/s`, `F` = `t/real` and the two links; the folder of the step before is removed.
  - `mode`: the entries are made once: the folders `t/x` and `t/x/dd`, `S` = `t/x/dd/s`, `F` = `t/x/dd/real`, and the two links in `t`. Before the first round the mode of `t/x` is set to `0o700` and read back, then to `0o755` and read back, and the case fails when a mode that was read back is not the mode that was set. The step sets the mode of `t/x` to the one of the two that it does not have, and asks nothing about `t/x` afterwards.
  - `name`: the entries are made once: the folder `t/a`, `S` = `t/a/s`, `F` = `t/a/real`, and the two links in `t`. The step renames `t/a` to `t/b` and then `t/b` to `t/a`.

  These are the stagings of 035, Q7, with a socket beside the file. Under `mode` and `name` the system of H1 gave the wrong answer in every round (H2).
- **Q8.** The cases 1 and 5 run the three stagings one after the other, in the order `plain`, `mode`, `name`, with 200 rounds each, on both systems. The number of rounds is a constant of the target, and no environment variable changes it or anything else of the target.
- **Q9. Case 1 asks the system and judges none of its answers.** It never calls `set_socket_mode` or `write_atomic`. A round is five steps, each followed by one question:
  1. `std::fs::symlink_metadata(t/ls/)`;
  2. `std::fs::symlink_metadata(t/ls/.)`;
  3. `std::fs::symlink_metadata(S/)`, the path of the socket itself followed by `/`;
  4. the rename: after the step the file `t/n` is written with the three bytes `new`, then `std::fs::rename(t/n, t/lf/)`. The file lies in `t` itself, so writing it asks the system nothing about a folder of the text of a link, and the rename is the first question after the step that does;
  5. the controls: `std::fs::symlink_metadata(t/ls)` is a symbolic link; `std::fs::symlink_metadata(S)` is a socket with the mode `0o755`; `std::fs::read(t/lf)` gives `body`.

  Each of the first three answers is counted as one of three: an error of the kind `NotADirectory`; a socket; anything else. The rename is counted as one of four: an error of the kind `NotADirectory`; *the file behind the link replaced*, which is `Ok` with `F` holding `new` and `t/lf` still a symbolic link; *the link replaced*, which is `Ok` with `t/lf` no longer a symbolic link and `F` holding `body`; anything else. After the rename is counted, and before the next step, the case puts its entries back: `t/n` is removed when it is there, `t/lf` is made again as the link to `F` when it is no symbolic link, and `F` is written with `body`. No count fails the case. A control that does not hold fails it: then the staging has broken its own entries.
- **Q10. Case 5 calls the function.** A round is five steps, each followed by one call:
  1. `set_socket_mode(t/ls/, 0o600)`;
  2. `set_socket_mode(t/ls/., 0o600)`;
  3. `set_socket_mode(S/, 0o600)`;
  4. the control `set_socket_mode(t/ls, 0o600)`, which must be `NotASocket` with `Link` and the path `t/ls`;
  5. the control `set_socket_mode(S, 0o640)`, which must be `Ok(())`, after which the mode of `S` must be `0o640`; then the case sets the mode of `S` back to `0o755` and reads it back.

  After each of the first four calls the case reads the mode of `S` first, with `std::fs::symlink_metadata(S)`, and fails when it is not `0o755`, with a message that names the mode and the answer of the call. Then each of the first three answers must be `Io` with the kind `NotADirectory` and the path as it was given, and it is counted as refused by the system, when the source has a number, or as refused by the function, when it has none (Q4). Any split of the 200 between the two passes.
- **Q11. The lines.** The cases 1 and 5 write one line for every staging that ended, directly to `std::io::stderr()` with one write of the whole line, and not with `eprintln!`, which the test runner holds back for a passing test. No other case writes a line. `<s>` is `plain`, `mode` or `name`, and `<n>` is the number of rounds:

  ```text
  platform_mode_slash: case 1, staging <s>: <n> rounds; symlink_metadata(ls/): <a> NotADirectory, <b> a socket, <c> anything else; symlink_metadata(ls/.): <a> NotADirectory, <b> a socket, <c> anything else; symlink_metadata(s/): <a> NotADirectory, <b> a socket, <c> anything else; rename(n, lf/): <a> NotADirectory, <b> the file behind the link replaced, <c> the link replaced, <d> anything else<first>
  platform_mode_slash: case 5, staging <s>: <n> rounds; call(ls/): <x> refused by the system, <y> refused by the function; call(ls/.): <x> refused by the system, <y> refused by the function; call(s/): <x> refused by the system, <y> refused by the function
  ```

  `<first>` is empty when no question counted “anything else”. Otherwise it is `; the first of anything else: <question> gave <answer>`, where `<question>` is written as in the line and `<answer>` is `the error kind <kind>`, with the kind as `Debug` writes it, or `an entry that is not a socket`, or for the rename `Ok with neither replaced`.
- **Q12.** The cases 2, 3, 4 and 6 are the rows of G11, G3, G10, N2 and N3, on entries that are made once and that nobody changes; `test-cases.md` has them.

### The amendments

- **M1.** `tasks/018-platform-mode-nofollow/spec.md` holds the pointer paragraph and the new texts of 11.1, character for character, and no other line of it differs from main 07828a7.
- **M2.** The same for `tasks/018-platform-mode-nofollow/test-cases.md` and 11.2, for `tasks/014-platform/spec.md` and 11.3, for `tasks/014-platform/test-cases.md` and 11.4, and for `tasks/135-config-secrets-open/spec.md` and 11.5.
- **M3.** The new texts hold from the merge of 037. Until then the old texts hold.

### How it is shown

- **P1.** The unit cases 7 to 12 pass on both systems. Case 8 gives `set_with` a path that asks for a folder and a question whose answer names a real socket: the situation that section 3 reads for the runner, on every machine. It gets the `Io` of G8, the question was asked once, and the socket has the mode it had. The cases 8 and 12 fail against a function without the rule on every machine, also on a system without the fault (section 12): there the system refuses with its number where case 8 expects the error that has none, and `write_atomic` answers `Rename` where case 12 expects `NoFileName`.
- **P2.** On macOS, in the worktree, the target `platform_mode_slash` passes with 6 tests, 20 times in a row; every run prints the six lines of Q11; the counts are recorded. The frozen targets `platform`, `platform_mode`, `platform_open`, `platform_open_slash` and `platform_walk` pass unchanged.
- **P3.** On Linux the targets `platform`, `platform_mode` and `platform_mode_slash` pass: in a container with the temporary folders on ext4 before the push, and in the check of the pull request.
- **P4.** A stand-in for the fault shows that the cases tell the change from its absence where the system misbehaves (case 19): in a scratch copy, a `set_socket_mode` whose question and whose system part answer a path that ends in `/` behind a link as what the link leads to. Without the rule the frozen case 15 of `platform_mode` fails with `case 15: call(t/ls/, 0o600): expected Io, got Ok(())`, and the cases 2 and 5 fail; with the code of the task both targets pass and case 5 counts `0 refused by the system, 200 refused by the function` for `call(ls/)` in every staging. The stand-in is never committed.
- **P5.** On macOS 26 the change is shown by one run of `check-macos` on the pushed branch, by section 13.
- **P6.** A failure that names an answer, in any run, is a finding and is not run again to make it pass.

### The work

- **W1.** The task changes these files and no other: `crates/pero-platform/src/mode.rs`, `crates/pero-platform/src/open.rs` and `crates/pero-platform/src/fs.rs`; the new folder `tests/acceptance/tests/platform_mode_slash/`; the five documents of section 11; this task folder; and the section `## 037-platform-mode-slash-macos-26` of `docs/open-questions.md`, which the design wrote. Every file under `tests/acceptance/` that exists on main is unchanged, `tests/acceptance/Cargo.toml` included: Cargo finds the target by its folder, and the crate has `tempfile` and `pero-platform` already. `Cargo.toml`, `Cargo.lock`, the manifests of the crates, everything under `crates/pero-platform/src/sys/`, `crates/pero-platform/src/lib.rs`, `crates/pero-platform/src/walk.rs`, `clippy.toml`, `CLAUDE.md`, `scripts/` and everything under `.github/` are unchanged.
- **W2.** `scripts/check.sh` passes, and the lint for the target of the other system passes (014, W5; case 38 of 135).

## 9. The new acceptance target

Q1 to Q12 bind it; `test-cases.md` has the cases 1 to 6 with their entries, calls and expected answers. What the cases are for:

| Case | What it shows | Where it can fail |
| --- | --- | --- |
| 1 | What the system of the machine answers for a `/` behind a link to a socket, for `/.`, for a `/` behind the socket itself, and what a rename to a `/` behind a link to a file does, under the three stagings | Nowhere by an answer of the system. It is there for its lines (section 13) |
| 2 | G11 (a): what is not a folder, asked for as a folder, is `NotADirectory`, and the socket and the file keep their modes | On a system with the fault, against a function without the change |
| 3 | G11 (b) and (c), G3: a folder asked for as a folder is `Folder`, nothing is `NotFound`, and the mode is judged before the path | Against a change that refuses too much, that names `NotADirectory` for everything, or that asks the path before the mode, on every machine |
| 4 | G10: a socket whose name has dots gets the mode | Against a rule that reads the dots too widely, on every machine |
| 5 | G4 and G8 under the three stagings, with the count of who refused, and the controls of a link and of the socket by its own path | On a system with the fault, against a function without the change; and against a function that refuses a valid path, on every machine |
| 6 | N2 and N3: `write_atomic` refuses such a path before anything is made, and writes names with dots | Against `write_atomic` without the change, **on every machine**: there the answer is `Rename`, not `NoFileName` |

On a system without the fault the cases 2 and 5 pass with and without the change of `set_socket_mode`: there the system refuses the path when the function asks it (section 16). What holds that change on such a system is the unit cases (P1) and case 19 (P4).

## 10. The frozen tests

**No frozen line changes**, so the task has no diff file for the acceptance test author to apply to an existing target.

- Case 15 of `platform_mode` (018) stays as it is. It expects `NotASocket` with `Folder` for `t/ld/`, `t/ld/.` and `t/d/`, and `Io` with the kind `NotADirectory` for `t/s/`, `t/s/.`, `t/ls/` and `t/ls/.`, with the path as it was given, and it compares nothing else of the error. Those are G6, G7 and G8, so the case passes where the system refuses and where the function does.
- The cases 16 to 21 of `platform_mode` give paths that ask for no folder, or judge the mode first; G10 and G3 keep their answers.
- The cases 22 and 25 of `platform_mode` and case 26 of `platform_open` read `src/mode.rs` and `src/open.rs` as texts; 7.3 and 7.4 keep what they hold. Case 77 of `platform` reads the sources of the crate; nothing that it forbids is added.
- Case 66 of `platform` (014) gives `write_atomic` the paths `/`, `..`, the empty path and `dir/..`, which were `NoFileName` before. No frozen case gives `write_atomic` a path that ends in `/` or in `/.` and expects `Rename` or `Create` for it.
- No frozen case of any target expects `Ok`, or a kind other than `Folder`, for a path that asks for a folder.

The design ran the five targets of P2 against the change, on macOS and, but for `platform_open`, `platform_open_slash` and `platform_walk`, on Linux (section 12).

## 11. Amendments of 018, 014 and 135

Each amendment gives the old text, which stands exactly once in its file at main 07828a7 (checked, `notes.md`), and the new text that takes its place. A new paragraph, point or row is given with the text after which it stands. Marks have the form “(Text of 037: …)” or, inside a table row, “(text of 037)”. The developer applies them.

### 11.1 `tasks/018-platform-mode-nofollow/spec.md`

**(a)** A new paragraph after the paragraph that ends:

> The Linux way is unchanged.

New paragraph:

> Task 037-platform-mode-slash-macos-26 changed statements of this specification after a runner with macOS 26 had answered a question about the path of a symbolic link to a regular file followed by `/` with that file (run 53061345296 of the workflow `check-macos`, the lines of the target `platform_open_slash`). On macOS `set_socket_mode` judged its path by that question, so by reading it would have changed the mode of a socket behind a link for such a path; nothing of that was seen for a socket, and no code of the product called the function. The function changed: a path that asks for a folder changes no mode, whatever the system answers. No type and no signature changed. Changed: the comment of the variant `Io` and of its field `source` in section 4; M5; L2 and a new point L5; E2; W5; one new point in section 6; R1 and R6; and one new point in section 14. The old and the new text of each stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

**(b)** Section 4, the comment of the variant `Io`. Old:

> `    /// The system refused the look at the entry or the change of its mode.`

New:

> `    /// The system refused the look at the entry or the change of its mode, or the path asks`
> `    /// for a folder and names something that is not one (L5). (Text of 037: the second half.)`

**(c)** Section 4, the comment of the field `source` of that variant. Old:

> `        /// The error of the call that failed.`

New:

> `        /// The error of the call that failed, or the error that the function makes for a`
> `        /// path that asks for a folder and names something that is not one. (Text of 037.)`

**(d)** M5. Old:

> on macOS one question and one change, and one more question when the change found nothing (E5, E6).

New:

> on macOS one question and one change, and one more question when the change found nothing (E5, E6); and for a path that asks for a folder (L5), on both systems, the one question about the path and nothing else. (Text of 037: the clause on a path that asks for a folder.)

**(e)** L2. Old:

> A socket, or a link to a socket, written with `/` or `/.` at its end, is `Io` with the kind `NotADirectory`.

New:

> A socket, or a link to a socket, written with `/` or `/.` at its end, is `Io` with the kind `NotADirectory`: the function holds that itself and does not leave it to the system (L5). (Text of 037: the words after the colon.)

**(f)** A new point after L4, which ends:

> with its number (40 on Linux, 62 on macOS).

New point:

> - L5. A path that asks for a folder changes no mode. A path asks for a folder when its bytes end with `/`, or when its last part, which is the bytes behind its last `/` or the whole path when it has none, is `.` or `..`; the empty path asks for none (135, O10: the same rule and the same private function). For such a path, when the mode is accepted (B1), the function asks the system one question, `std::fs::symlink_metadata` of the path as it was given, on both systems, and changes nothing: what the question names as a folder is `NotASocket` with `EntryKind::Folder`; a question that fails is `Io` with its error; and everything else that the question names, a socket and a regular file included, is `Io` with an error that the function makes itself, of the kind `NotADirectory`, without a number of the system, with the text `the path asks for a folder and the entry is not a folder`. So such a path is never `Ok`, `RegularFile`, `NoProc` or `NoVol`, and `NotASocket` only with `Folder`, whatever the system answers for it. (Text of 037: the point.)

**(g)** E2. Old:

> on macOS that of the question to the path or of the change by number.

New:

> on macOS that of the question to the path or of the change by number. For a path that asks for a folder (L5) it holds the error of the one question, or, when the question named something that is not a folder, the error that the function makes: the kind `NotADirectory`, no number of the system. (Text of 037: the last sentence.)

**(h)** W5. Old:

> and what `NoVol` means.

New:

> what `NoVol` means; and that a path that asks for a folder changes no mode, whatever the system answers for it (L5). (Text of 037: the last clause.)

**(i)** Section 6, a new point after the point that ends:

> After an `Err` nothing was changed (M4), so the caller has nothing to undo.

New point:

> - On both systems: a path that asks for a folder, which ends in `/` or whose last part is `.` or `..`, changes no mode and is never `Ok`, whatever the system answers for it (L5). So a caller may give the function the path of an operator unchanged: a `/` at its end cannot lead the change through a link. (Text of 037: the point.)

**(j)** R1. Old:

> The function checks the mode (B1), calls `crate::sys::set_socket_mode(path, mode)` and turns its failure into the error:

New:

> The function checks the mode (B1); for a path that asks for a folder it answers by itself and does not call the system part (L5), through the private functions `set_with` and `folder_answer` that section 7.3 of `tasks/037-platform-mode-slash-macos-26/spec.md` binds (text of 037: this clause); for every other path it calls `crate::sys::set_socket_mode(path, mode)` and turns its failure into the error:

**(k)** R6. Old:

> Nothing else of that file changes but the comment of section 8.

New:

> Nothing else of that file changes but the comment of section 8. From 037 on `asks_for_a_folder` and `NOT_A_FOLDER` of that file are `pub(crate)` as well, and `src/mode.rs` uses them. (Text of 037: the last sentence.)

**(l)** Section 14, a new point after the point:

> - **L-11. `Ok` is a statement about a moment** (S5).

New point:

> - **L-12. The `Io` of L5 has no number.** For a path that asks for a folder and names something that is not one, a caller that reads `raw_os_error()` to know `ENOTDIR` gets `None` where the system named the entry, and the number where the system refused. Callers compare kinds. The question of L5 is asked once and nothing is held: its answer is used to say `Folder` and for nothing else, so a system that answers it wrongly can change the name of a refusal and no mode. (Text of 037: the point.)

### 11.2 `tasks/018-platform-mode-nofollow/test-cases.md`

**(a)** A new paragraph after the paragraph that ends:

> D to section 3 and Q to section 2.

New paragraph:

> Task 037-platform-mode-slash-macos-26 changed no case of this file. Statement L2, which case 15 holds, got a second half, and the new statement L5 says that a path that asks for a folder changes no mode. Case 15 is unchanged and still passes: its seven answers are those of L5. The other cases of L5 are the cases 2 to 5 and 7 to 11 of `tasks/037-platform-mode-slash-macos-26/test-cases.md`, in the target `platform_mode_slash` and in the unit tests of `src/mode.rs`; one new row of the coverage table names them. The old and the new text stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

**(b)** The coverage table, a new row after the row:

> `| L2 | 15 |`

New row:

> `| L5 | 15; the cases 2 to 5 and 7 to 11 of 037 (text of 037) |`

### 11.3 `tasks/014-platform/spec.md`

**(a)** A new paragraph after the paragraph:

> Design pass 1, iteration 2. What changed after design review 1 is listed in `notes.md`.

New paragraph:

> Task 037-platform-mode-slash-macos-26 changed one statement of this specification, AW6, after a runner with macOS 26 had answered questions about a path that ends in `/` behind a symbolic link to a regular file as if the path named that file (run 53061345296 of the workflow `check-macos`). `write_atomic` gave such a path to the rename as it was; nothing of it was seen for the rename, and the callers of the function build their paths from names. The function changed: a path that asks for a folder is refused before anything is created. No type and no signature changed. The old and the new text stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

**(b)** AW6. Old:

> - AW6. A `path` without a file name, such as `/`, `..` or the empty path, gives `AtomicWriteError::NoFileName { path }`, and nothing is written.

New:

> - AW6. A `path` without a file name, such as `/`, `..` or the empty path, gives `AtomicWriteError::NoFileName { path }`, and nothing is written. So does a `path` that asks for a folder: one whose bytes end with `/`, or whose last part is `.` or `..`, such as `a/`, `a//` and `a/.` (135, O10: the same rule and the same private function). The system is not asked for such a path and no temporary file is created, so the rename is never given it. (Text of 037: the last two sentences.)

### 11.4 `tasks/014-platform/test-cases.md`

A new paragraph after the paragraph that ends:

> as case 84 does.

New paragraph:

> Task 037-platform-mode-slash-macos-26 changed no case of this file. AW6 got a second half, on a path that asks for a folder; case 66 is unchanged and still holds the first half, and the second is held by the cases 6 and 12 of `tasks/037-platform-mode-slash-macos-26/test-cases.md`. This file holds the new text, and it holds from the merge of 037.

### 11.5 `tasks/135-config-secrets-open/spec.md`

**(a)** A new paragraph after the paragraph that ends:

> This file holds the new text, and it holds from the merge of 035.

New paragraph:

> Task 037-platform-mode-slash-macos-26 changed one point of this specification, R6, without a change of `open_regular`, of a type or of a signature: the private function and the constant of O10 became visible inside the crate, because `set_socket_mode` and `write_atomic` judge a path by the same rule. The old and the new text stand in section 11 of `tasks/037-platform-mode-slash-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 037.

**(b)** R6. Old:

> `NOT_A_FOLDER` is the text of O10. (Text of 035: the point.)

New:

> `NOT_A_FOLDER` is the text of O10. (Text of 035: the point.) From 037 on `asks_for_a_folder` and `NOT_A_FOLDER` are `pub(crate)`: `set_socket_mode` (018, L5) and `write_atomic` (014, AW6) use them, and their text, their signature and what they answer are unchanged. (Text of 037: the last sentence.)

## 12. How it is tested

`test-cases.md` has the cases. By kind:

- **Acceptance** (kind A): the six cases of the new target. The frozen targets run with them, unchanged.
- **Unit** (kind U): five cases in `src/mode.rs` and one in `src/fs.rs`. The unit tests of 018 and of 035 are unchanged and still pass.
- **Code review** (kind R): by reading, the shape of 7.3, that the system part is not reached by a path that asks for a folder, the comments, the amended documents and the files that changed; and by a run in a scratch copy, the stand-in for the fault (case 19).
- **Commands** (kind C): the new target 20 times on macOS, the check, the lint for the other system, the frozen targets and their unchanged files, the tests of the crates that write through `write_atomic`, the documentation, and three targets on Linux on ext4.
- **Integration** (kind I): the check of the pull request on Linux and the run on the macOS runner (section 13).

**What is testable before the runner.** That no mode is changed when the question names a socket for a path that asks for a folder (unit case 8, on both systems); that the three answers are those of G6 to G8 (unit case 7); that the mode is judged first and that other paths do not get the question (unit cases 9 and 10, case 3); that `write_atomic` refuses before it makes anything (unit case 12 and case 6, which fail against main on every machine); that no answer of a system without the fault changes (the frozen targets, the cases 2 to 5); that the cases tell the change from its absence under a stand-in for the fault (case 19). **What is not:** what the system of the runner answers for a socket, and for a rename. The run of section 13 is the first test of that.

**What the design ran**, in a scratch copy of the tree at 07828a7 with the prototype of 7.3, the comments of 7.4, five prototype unit tests and a one-file prototype of the target (`notes.md` has the commands and the lines):

- *macOS 27.3.1, arm64, an ordinary user.* The unit tests of `pero-platform`: 127 passed, the five prototype tests among them, which hold every row of the unit cases 7 to 12. `cargo clippy -p pero-platform --all-targets -- -D warnings`: clean. `cargo doc -p pero-platform --no-deps` with warnings as errors: clean. `platform` 64, `platform_mode` 27 with its cases 15, 22 and 25, `platform_open` 31 with its case 26, `platform_open_slash` 6 and `platform_walk` 24: all passed. `cargo test -p pero-state -p pero-wrapper -p pero`: 151, 146 and 33 passed. The prototype of the new target passed in about one second. Every question of the premise was answered `NotADirectory` in every round of every staging, the rename included, and every refusal of the function’s calls was counted as one of the system: 0 by the function.
- *Linux, `ubuntu:26.04` on arm64 in a container, kernel 7.0.12-linuxkit, 12 processors, an ordinary user, the temporary folders on ext4, three runs.* The unit tests of `mode`, `fs` and `open`: 25 passed. `platform` 64, `platform_mode` 27 and the prototype target passed; the counts were as on the Mac. The lint of the crate was clean.
- *The rule taken out, on a system without the fault*, which is the way of main for such a path, on the Mac and on Linux. `platform_mode` passed with 27. The cases 1 to 5 of the prototype target passed with the same lines as with the rule, every refusal counted as one of the system: so no row of G11 has another answer on main than with the task, on either system. Case 6 failed with `Rename` and the number 20 for `t/f/`. Of the unit tests, on the Mac, three failed: the test of case 8 with `left: Some(20)`, `right: None`, the number of the system where the made error has none; the test of the paths of dots because the question was not asked; and the test of case 12 with `Rename`. So these cases tell the rule from its absence on every machine.
- *What a rename to such a path answers on a system without the fault*, for a temporary file and a target `X` followed by `/`, `//`, `/.`, `/./` or `/..`: on macOS 27.3.1, `ENOTDIR` for a regular file and for a link to one, `EISDIR` or `EINVAL` for a folder and for a link to one, `ENOENT` for a missing name and for a link that leads nowhere; on Linux, `ENOTDIR`, `EBUSY` or `ENOENT`. Never a success, and no entry was made or changed. That is N5.
- *The stand-in for the fault* (P4), on the Mac and on Linux. Without the rule: `platform_mode` ended with 26 passed and 1 failed, `case 15: call(t/ls/, 0o600): expected Io, got Ok(())`; the prototype target failed in case 2 with `call(t/ls/, 0o600): expected Io with the kind NotADirectory, got Ok(())`, in case 5 with `staging plain, round 1: call(ls/): the socket has the mode 0600 after Ok(())`, and in case 6 with `Rename` for `t/f/`, which is the answer of main on every system. With the rule: `platform_mode` passed with 27 and the prototype target passed, counting `0 refused by the system, 200 refused by the function` for `call(ls/)` in each staging, and 200 by the system for `call(ls/.)` and for `call(s/)`. The unit tests passed with the stand-in as well.
- *Not in the prototype:* the split of the target into modules, if the author wants one; the test names of Q6.

## 13. The run on macOS 26

The loop has no macOS 26. The first run of this change against that system is on the runner of GitHub, and the task is pushed once (`CLAUDE.md`, “Push once per task”). The model is section 13 of the specification of 035; this section repeats its rules so that it stands alone.

**What is on record** (139, section 11; design review 1 of 035, finding 3). All runs of the workflow are in one group with `cancel-in-progress`, so a new run ends one that is in progress, whichever branch either is for. The job has a limit of 30 minutes. The nightly runs were created between 10:55 and 11:18 UTC. The test step has `--no-fail-fast`, so a run goes through every target whatever fails. By that finding `gh workflow run` ran without a prompt in this loop for 034, 139 and 028; where it asks the person, the session waits for the answer and nothing else changes.

**What one run can show, and what it cannot.** The system of H1 gave the wrong answer in 200 of 200 rounds under the stagings `mode` and `name` (H2), and the rule of 035 was counted against it in the same run (H3). The new target runs the same stagings with a socket. So **one run can show this fix against the fault**: when case 1 counts a socket for `symlink_metadata(ls/)`, the system of that run names a socket behind a link for such a path, and when case 5 then counts refusals by the function, with the mode of the socket read after every call, the change held against it, in that many calls. When case 1 counts no socket in any staging, that system refuses such a path for a socket, the exposure of section 3 was never real there, and the run shows only that the change breaks nothing. **What makes the fix hold is not a count.** No change is made for a path that asks for a folder (G4), and unit case 8 gives the function the answer of a faulty system on every machine. The run is a check of that reasoning against the real system, and a source of facts about that system for the board.

What the run cannot show: how another release of macOS answers; what the system does for a socket with a listener under load, or as the user 0; and that a path that asks for no folder is never answered wrongly, which no test of this task stages.

- **V1. Before the push** everything that can be known locally is known: `scripts/check.sh` is green in the worktree on macOS 27; the integration tester has run the new target 20 times on macOS (case 20) and three targets once on Linux on ext4 in a container (case 24); the lines of Q11 of those runs are in `integration-N.md`.
- **V2. The publish session and the run.** The session does what `CLAUDE.md` gives it: it updates the branch with main, runs the check, pushes once, opens the pull request and waits for the check on Linux. For this task the main session gives it one job more, in words, when it starts it: the run of `check-macos` for the pushed branch, by the five points below. It reports the Linux check and that run together. No other role session starts a workflow run.
  1. *When a run counts.* The step that runs the check is the step `Build, formatting, linter and tests` of the job `check (macos-latest)`. A run **ran** when that step started and ended by itself: `gh run view <id> --json status,conclusion,jobs` shows it with the conclusion `success` or `failure`. A run **did not run** when that step never started: the job has no step, a step in front of it failed, or the run was cancelled before it. A run was **cut off** when the step started and did not end by itself. Where the record leaves open whether a cancelled step had started, its log decides: the script writes `==> dashboard: install` first. The conclusion of the run as a whole decides nothing.
  2. *Before a start* two things hold. The time, read with `date -u`, is not between 10:30 and 12:00 UTC. And `gh run list --workflow check-macos.yml --limit 10 --json databaseId,status,event,headBranch,createdAt` shows no run whose status is other than `completed`; when it shows one, the session waits until that run is completed and looks again. It cancels no run.
  3. *The start* is `gh workflow run check-macos.yml --ref task/037-platform-mode-slash-macos-26`. The session issues it once for a start; it does not rephrase it, wrap it or issue it again while it waits. A start that is refused is reported, and the outcome is “no run ran”.
  4. *The wait.* The session finds the run with `gh run list --workflow check-macos.yml --branch task/037-platform-mode-slash-macos-26 --event workflow_dispatch --limit 1 --json databaseId,status,createdAt` and looks at it with `gh run view` until its status is `completed`. When it is not completed 45 minutes after it was created, the session stops waiting, cancels nothing, reports the id as a run that is still waiting, and makes no further start; the outcome is “no run ran”, and the main session looks at that run later.
  5. *A second and a third start.* A run that did not run is no result. The session starts the workflow again, by the points 2 and 3, at most two times more: three starts in all, and none at or after the first 10:30 UTC that follows the push. A run that was cut off is read first: when its log shows a failure, or the `test result` lines of `platform_mode` and of `platform_mode_slash`, it is reported as a run that ran; otherwise it showed nothing and is started again within the same three starts. A run that ran is never started again, whatever it shows. The session uses neither `gh run rerun` nor `gh run cancel`.
- **V3. What is reported,** for every start: the id of the run, the commit, and which of the three kinds it was. From a run that ran:
  1. The conclusion of the step, and whether the parts of the script in front of its tests passed.
  2. The image of the runner and the release of macOS: from the set-up of the job, and the line `config_link_premise: system …` of the same log.
  3. The six lines of `platform_mode_slash`, word for word, and beside them the six lines of `platform_open_slash` of the same run.
  4. The `test result` lines of `platform_mode`, of `platform_mode_slash` and of `platform`.
  5. The list of the targets that failed, as Cargo prints it at the end of the test step, or that there is none; for every target that failed its `test result` line and every line of it that names an answer; and the name of every unit test of `pero-platform` that failed.

  The main session copies the lines of point 3 and the release to the board.
- **V4. The condition of merge.** The task is merged when the Linux check is green and one run of `check-macos` on the pushed branch ran with both targets passed: the `test result` line of `platform_mode` says `ok. 27 passed; 0 failed`, and that of `platform_mode_slash` says `ok. 6 passed; 0 failed`; and V6 is met. What other targets did in that run is no part of the condition, with the two rows of V5 that name `platform` and the unit tests. When no run showed the two targets either way, the task is merged on the Linux check alone; it then stays open on the board, and the first nightly run on main that ran decides. No run showed them when three starts did not run, a start was refused, a run is still waiting, the first 10:30 UTC after the push has come, or the run that ran failed in front of its tests.
- **V5. What follows each outcome.** A run that ran is read by what its log shows, and nothing is run again to make it pass. V6 is read before every row.

  | Outcome | It means | What follows |
  | --- | --- | --- |
  | Both targets passed, and case 5 counts refusals by the function for `call(ls/)` | The system of the run named the socket behind the link, and the function refused it, that many times, with no `Ok` and with the mode of the socket unchanged after every call | V4 is met; the task is merged. The board says that the fix was shown against the fault, with the counts and the stagings |
  | Both targets passed, case 1 counts a socket for `symlink_metadata(ls/)`, and case 5 counts 0 by the function | The system named the socket to the questions of case 1 and not in the calls of case 5 | V4 is met; the task is merged. The exposure of section 3 is confirmed for that system; the board says that the function did not meet it in that run |
  | Both targets passed, and every count of a socket and of a refusal by the function is 0 | That system refused such a path for a socket in every round, where it named a regular file in H2. The exposure was not real in that run | V4 is met; the task is merged, and the board says that the fix was not shown against the fault and holds by the unit cases. The next nightly runs are read for the counts |
  | In a run that passed, case 1 counts a socket for `symlink_metadata(s/)`, or case 5 counts a refusal by the function for `call(s/)` | The system loses the `/` also where no link is at the last part, against the reading of 035, 4.3 | V4 is met; the task is merged: the function refuses such a path by G8. It is news for the board, with the line: every place of the product that leaves a `/` behind a file to the system is then open on that system, and the search that 035 left to the person (its section 17, point 4) becomes a task |
  | In a run that passed, case 1 counts a socket, or anything else, for `symlink_metadata(ls/.)`, or case 5 counts a refusal by the function for `call(ls/.)` | A dot behind the `/` does not make that system refuse either, against H2 | V4 is met; the task is merged. It is news at once for the walks of `pero-platform` and of `pero-config`, which ask the system with `/.`: a top-priority task of its own, with the line |
  | In a run that passed, case 1 counts `the file behind the link replaced` or `the link replaced` for `rename(n, lf/)` | The rename of that system has the fault: `write_atomic` was exposed as section 4 reads, and from this task on it is not (N2) | V4 is met; the task is merged. The private writer of the wrapper still gives the rename its path as it is (section 14): a task for `pero-wrapper` at ordinary priority, with the line, unless 126 has taken the writer out by then |
  | In a run that passed, case 1 counts “anything else” for a question | No row of its own: the rows above decide by the other counts | The line, with its `<first>`, goes to the board |
  | Case 15 of `platform_mode`, or case 2 or case 5 of the new target, names an `Ok` or a changed mode of the socket | The function is not what G4 and G13 say: a path that asks for a folder reached the part that changes | No merge. A finding, P1, against G4 and G13, with the message. Development |
  | Case 15 of `platform_mode`, or case 2, 3, 4, 5 or 6 of the new target, names another answer: a kind that the case does not expect, a text, a failed control | Either the function is not as specified, or the system of the runner answers a fixed row otherwise than G11 expects | No merge. A finding, P1, against the statement that the case names, which for case 15 is G6, G7 or G8. Development says whether the function is as specified; when it is, the expectation is wrong for that system, development cannot close it, and the main session decides between the one return to design and a block. For the control `call(S, 0o640)` of case 5, which is a path that asks for no folder, G10 says that the answer is that of main: when the function is as specified, the failure is not of this task, it gets a top-priority fix task of its own, and this task waits for it |
  | Case 1 failed | Its control failed: a staging broke its own entries on that system, and the message names the staging and the round | No merge. A finding, P1, against Q7 and Q9: a wrong expectation of a new frozen test |
  | `platform_mode` failed in a case other than 15 that names an answer | For the path of such a case G10 says that the answer is that of main | No merge: V4 is not met. A finding with the message; development says whether the function is as specified for it. When it is, the failure is not of this task: a top-priority fix task of its own, and this task waits for it (`CLAUDE.md`, “Tests”) |
  | A swap case of `platform_mode` (23, 24 or 50) was ended by the watchdog and names no answer | 018, T11 | With all numbers still rising: reported, and for the merge it is “no run showed the targets”. With numbers that stand: no merge, and a finding P0 with the output |
  | The target `platform` failed in a test whose name begins with `atomic_write::` | For the path of such a case N3 says that the answer is that of main | No merge. A finding with the message; development says whether `write_atomic` is as specified for it. When it is, the failure is not of this task: a top-priority fix task of its own, and this task waits for it |
  | Both targets passed, and another target or package failed, or a unit test of `pero-platform` that V6 does not name. Unit case 86 of 028, `sys::tests::case_86_…`, is expected among them until 036 is merged | A fault of other merged code on that system | V4 is met; the task is merged. Each such target has or gets a top-priority fix task of its own; case 86 has 036. The step ends with `failure` then, and V4 is read from the lines |
  | The step failed in front of its tests | Nothing about the fix | No further start. For the merge it is “no run showed the targets” |
  | No run ran | Nothing is known of that system | V4: the merge on the Linux check, the task open on the board, and the first nightly run on main that ran decides |
  | After the merge: a nightly run on main that ran shows both targets passed | As the first three rows, by its counts | The task is closed on the board, if it was open |
  | After the merge: a nightly run on main that ran is red in one of the two targets | A red main | A new top-priority fix task with the lines that name an answer; this task is closed with a pointer to it |

- **V6. The unit cases are part of every such run.** The unit tests of `pero-platform` run in the same step. The cases 7 to 11 stand in the test module of `src/mode.rs` and case 12 in that of `src/fs.rs`, so their names begin with `mode::tests::` and `fs::tests::`. A failure on the runner of a unit test whose name begins with `mode::tests::`, `fs::tests::` or `open::tests::` is a finding against the statement that the case names, and no merge. No unit case of this task expects a number of the system for a path that asks for a folder, so none fails because the system of the runner names an entry where another refuses.
- **V7. This task and 036.** Both change `pero-platform`, neither waits for the other, and they are published one at a time (`CLAUDE.md`, “Publish one task at a time”); the runs of both share the one group, so the main session starts no `check-macos` run between the push of a task and its publish report. The branch of this task holds 036 at its publish when 036 is merged first, and otherwise not: then unit case 86 can fail in its run, by the row above.

## 14. What a caller may rely on, and notes for other tasks

**164-api-socket-mode and 300-assembly**, the first callers of `set_socket_mode`. By the board 164 makes the call in `Listener::bind`, and 300 waits for 164.

1. *What you may rely on.* A path that asks for a folder changes no mode and is never `Ok`, on Linux and on macOS, whatever the system answers for it. So the socket path of an operator may be given to the function unchanged; nothing has to be cut off or checked first. For such a path the answer is `NotASocket` with `Folder`, or `Io`. A link at the last part of a path that asks for no folder is refused as `Link` and is not followed, as before (018, L1); on the system of H1 that held in every run.
2. *What does not change.* Every statement of 018 for a path that asks for no folder, with its limits L-1 to L-11: above all that on macOS “nothing but the judged socket gets the mode” is a measurement (018, S4), and that links in the folders above the last part are followed (018, L-9). The place of the socket stays yours (018, section 6).
3. *The refusal has no number.* `Io` for such a path can carry a source without `raw_os_error()`. Match the kind, `NotADirectory`, as 135, T7 has it for the tests.
4. *The bind itself.* `Listener::bind` refuses a socket path that ends in `/` by its text before it binds (H7), so through the bind the function is not given such a path today; a path whose last part is `.` or `..` is left to the bind of the system there. Nothing has to change in `pero-api` for this task.
5. *The dependency.* The task whose code first calls `pero_platform::set_socket_mode` depends on 037. By the board that is 164; section 15 has the line for the main session.

**232-ops-install.** Nothing changes. The note of 018, section 13 and the paragraphs of its section 6 on the place of the socket stand.

**036-platform-walk-bound-macos-26.** This task changes `src/mode.rs`, two words and one comment of `src/open.rs` (lines 19 to 21 and 249 of main 07828a7), and `src/fs.rs`. It changes nothing under `src/sys/`, nothing of `src/walk.rs` and no unit test outside `mode::tests` and `fs::tests`. If 036 changes `src/open.rs`, the two changes can meet only in those lines. The walks are not exposed to the fault of this task (section 4); the row of V5 on `/.` is the one outcome of this task’s run that would be news for the walk.

**029-platform-write-atomic-new-file.** This task changes the first statement of `write_atomic`, the `let … else` that returns `NoFileName`, and the comment above the function; it leaves `File::create` and everything after it to you. Keep the check of N2 in front of everything that you add: a path that asks for a folder must not reach the new opener either. AW6 of 014 has a second half from 037 on; your rewording of AW4 and AW9 does not meet it.

**126-wrapper-platform-opener, and the private writer of the wrapper.** `write_result` in `crates/pero-wrapper/src/newfile.rs` is a copy of `write_atomic` with another opener, and it gives the rename its path as it is. Its one caller gives it the result file of an attempt, a path that the daemon builds from names, so nothing reaches it with a path that asks for a folder. When 126 takes the private writer out and the wrapper writes through `write_atomic` again, it has the rule of N2 with it. Until then the copy is not changed: it is another crate. If the run of section 13 counts a replaced file for the rename, the row of V5 makes it a task.

**Every later caller of `write_atomic`.** A path that asks for a folder is `NoFileName` from 037 on, before anything is created.

**028, 033, 138.** Nothing changes for them.

## 15. Files, the crate, dependencies, size

The task owns the crate `pero-platform`.

| Who | Changes |
| --- | --- |
| The design | `spec.md`, `test-cases.md`, `notes.md` in this folder; the section `## 037-platform-mode-slash-macos-26` of `docs/open-questions.md` |
| The acceptance test author | The new folder `tests/acceptance/tests/platform_mode_slash/`, with `main.rs` and the modules it wants; the list of the tests in `notes.md`. No existing file under `tests/acceptance/` |
| The developer | `crates/pero-platform/src/mode.rs`: the code of 7.3, the comments (1) to (4) of 7.4, the unit cases 7 to 11. `crates/pero-platform/src/open.rs`: the two words `pub(crate)` and the comment (5). `crates/pero-platform/src/fs.rs`: the check of 7.3, the comments (6), unit case 12. The five documents of section 11. `notes.md` |
| The publish session | Nothing in the tree; the run of section 13 and its report |

No new dependency. No change elsewhere is needed, so no task is listed for another crate. The task depends on no unmerged task.

**No split.** The change is about 30 lines of code in `mode.rs`, three in `fs.rs`, two words in `open.rs`, about 25 lines of comment, six unit tests, one new target of about 550 lines (the one-file prototype has 570 with a scratch probe), and the texts of five documents: one pull request that a reviewer reads in one session.

### For the board

For the design reviewer to rule on and the main session to write; the board changes on the reviewer’s word.

1. **164-api-socket-mode depends on 037**, as the row of 037 says of the first task that calls `set_socket_mode`. 300 waits for 164 already.
2. **If the reviewer rules that `write_atomic` is not part of this task** (remedy (g) of section 6): the statements N1 to N5, the cases 6 and 12, the amendments 11.3 and 11.4, the words on `write_atomic` in 11.5, the comments (6) of 7.4, the fourth question of case 1 and `src/fs.rs` in W1 are struck, the target has five tests, the ruling of section 4 becomes a limit of section 16, and this row takes their place:

   | Id suggestion | Scope | Depends on |
   | --- | --- | --- |
   | `038-platform-write-slash-macos-26` | Part “Platform” (crate `pero-platform`). `write_atomic` of 014 gives the rename its path as it is. By the reading of 037 a path that ends in `/` behind a link to a regular file can make the rename of a system with the fault of macOS 26 replace the file behind the link; not seen, and the two callers build their paths from names. The rule of 037: a path that asks for a folder is `NoFileName` before anything is created; AW6 of 014 amended in place. Together with 029 if that is designed first | 037 |

   The design recommends against the split: the part is three lines and one sentence of a specification, and a row of its own costs a design, a review and a publish for it.
3. **No row for the private writer of the wrapper** (section 14): it is reached by no path that asks for a folder, and 126 takes it out. A row only by the sixth row of V5.

## 16. Known limits

- **For a socket the fault is read and not seen** (H8). The remedy does not rest on it.
- **On a system without the fault, no test through the public function tells the change of `set_socket_mode` from its absence.** There the system refuses such a path when the function asks it, so the cases 2 and 5 pass on main as well (measured, section 12). What holds the change on every machine is unit case 8, through the private `set_with`: it fails without the rule. That `set_socket_mode` is one call of `set_with` is one line, held by the reading case 13 and by the linter, which refuses a private function that nothing calls. The stand-in of case 19 shows the cases against a system that misbehaves, and the run on the runner may or may not meet the fault (section 13). For `write_atomic` the cases 6 and 12 tell the change from its absence on every machine.
- **The question of G5 is asked once and nothing is held.** Between the question and the answer the path can come to name something else; the answer then names what the question saw. Nothing follows from it: no change is made for such a path.
- **A folder behind such a path is named by the system.** `NotASocket` with `Folder` rests on the one question. A system that named a folder where there is none would change the name of a refusal, from `Io` to `Folder`; nothing of that kind was seen or read.
- **The source of G8 has no number.** A caller that reads `raw_os_error()` to know `ENOTDIR` gets `None` for it. Callers compare kinds.
- **On Linux such a path is no longer held by a handle.** For a path that asks for a folder the function asks the path and makes no handle; it changes nothing for such a path, so the promise of 018, S2, which is about the entry that gets the mode, is not touched.
- **The tests cannot tell one release of macOS from another**, so no case expects of macOS 26 what it does not expect of macOS 27.
- **As the user 0 the staging `mode` stages nothing**, by the reading of 035: that user is not asked for a cached right. Every run of the loop and of the runner is a run of an ordinary user.
- **The private writer of the wrapper keeps the shape of `write_atomic` without the rule** (section 14). Its caller builds the path from names.
- **The limit of `LastLink::Follow`** of `open_regular` stands as 035 wrote it, and H2 shows that it is real on the system of H1.
- **Other questions of the product that end in `/`** were searched for by pattern by 035, and not again here.

## 17. Assumptions, and what is for the person

The assumptions are also in `docs/open-questions.md`, section `## 037-platform-mode-slash-macos-26`.

- **A1.** `set_socket_mode` is exposed on macOS by reading: its look can name the socket behind a link for a path that ends in `/`, and the function would then change that socket. Seen for a regular file, not for a socket (section 3).
- **A2.** The level is P1, and no caller of the product can reach it (3.3).
- **A3.** The function holds the promise itself, by the text of the path, on both systems, with the rule and the function of 035; `.` and `..` at the end count (D3, D4, D7).
- **A4.** Such a path is asked about once and the answer is trusted for a folder only (D5).
- **A5.** The refusal is an `Io` with a source of the function, of the kind `NotADirectory` and without a number; no variant is added (D6).
- **A6.** `write_atomic` has the same exposure by reading and is part of this task; such a path is `NoFileName` before anything is created (D10). The reviewer may rule it out (section 15).
- **A7.** No frozen line changes; the task adds one target, and one of its cases asks the system and judges none of its answers (D11, D12).
- **A8.** The macOS of the runner is a system that Pero supports (035, A8; 139, A1).
- **A9.** The run on the runner follows the numbers of 139: three starts, 45 minutes, no start between 10:30 and 12:00 UTC (035, A9).
- **A10.** The specifications of 018, 014 and 135 are amended in place, with marks (D15).
- **A11.** The private writer of the wrapper is left as it is (section 14).

For the person:

1. **Which releases of macOS Pero supports.** The concept names none (“Platforms”: Linux and macOS). This is the fourth task that only the runner with macOS 26 caused (139, 034, 035, 037), and the loop runs macOS 27.
2. **`write_atomic`.** From this task on it answers a path that asks for a folder with `NoFileName`, where it answered `Rename` or `Create` after it had made and removed a temporary file. No code of the product gives it such a path, no interface changes and no success is taken away from any call. Nothing is asked.

## 18. Not verified

- Nothing ran on macOS 26. What that system answers for a `/` behind a link to a socket, and for a rename, is first known from the run of section 13.
- No staging of the design made macOS 27.3.1 or Linux name an entry for such a path. So the way of `set_socket_mode` that refuses what the system named ran only in unit tests and under the stand-in.
- The stand-in is the design’s own, written from the same reading as the rule. It shows that the cases tell the change from its absence for a system that answers as section 3 reads; it cannot show that the system of the runner answers so.
- The sources of the kernel were not read again; what is said of the cause is 035, 4.2 and 4.3. For `rename` nothing was read in the sources: the ruling of section 4 is the pattern of H2 applied to that call.
- The cases of the new target ran as a one-file prototype with the six tests and one scratch probe, not as the author will write them.
- The amendments of section 11 were checked as texts: each old text stands exactly once in its file at 07828a7. They were not applied.
- The lint for the target of the other system was not run for the prototype from the Mac; the crate was linted on Linux in the container.
- Nothing ran as the user 0, on x86_64, or on a volume other than APFS and ext4.
