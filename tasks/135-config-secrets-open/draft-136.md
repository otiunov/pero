# Draft for 136-config-open

**This file is a draft. It is no specification, of this task or of any other.**

- It holds what design iteration 1 of 135 wrote for the callers of `open_regular` in `pero-config`, because the open was designed against them. That text stood in `spec.md` as section 10 and in `test-cases.md` as the cases 101 to 116. Design iteration 2 moved it here, unchanged, on finding 2 of design review 1.
- Nothing in it is approved and nothing is rejected. Design review 1 of 135 read it for one question, whether the callers can be built on the interface of 135 without changing that interface later, and answered yes.
- It binds nobody. The task `136-config-open` gets a design and a design review of its own. Its designer starts from this file, may keep or drop every part of it, and writes `tasks/136-config-open/spec.md` and `test-cases.md`, which replace this file.
- No test is written from it. The acceptance test author of 135 does not read it: the cases of 135 are in `test-cases.md` and nowhere else.
- It is not kept up to date. Where it and the specification of 135 disagree, the specification of 135 is right about 135, and the design of 136 decides the rest.

## How to read the moved text

The three moved blocks are byte for byte what they were at the commit 551668c; `notes.md` (“Design 2”) names their lines. So their words are those of iteration 1:

- “Section 10” and “10.1” to “10.8” are the parts of this file under “The callers in `pero-config`”.
- “Part 1” is the task 135 and “part 2” is the task 136. “This task” in a moved block means 136 where the block speaks of the callers.
- Every other section number (“section 11”, “section 12”) and every statement with the letters D, O, K, L, V, H, N, E, W, C, T or R is of `spec.md` of 135. The cases 1 to 43 are those of `test-cases.md` of 135.
- The statements of this draft have the letters CD, CS and CW, its cases the numbers 101 to 116, and its assumptions the numbers A7 to A12, which `docs/open-questions.md` has under `## 135-config-secrets-open`, marked “(136)”.

## What design review 1 of 135 leaves for the designer of 136

These are the notes of `design-review-1.md` (“Notes for the design of 136”, its points 3 and 6, and “For the person”), as a list. None of them is worked into the moved text below.

1. **The question A1 decides whether a frozen file changes at all.** A1 is the first assumption of 135: the path is opened first, and nothing is asked about it before. If the two reads keep a look at the path in front of `open_regular`, a correct `pero-config` opens a named pipe only when it is swapped in. Then nothing of 10.6 is reworded, F2 of 132 keeps “It is not opened” for a path that nobody changes, and the first known limit of 135 (section 12 of its specification) shrinks to the swapped case. The price is one more question about the path in every read, and other words for CS4 and for case 110. The reviewer leans to the look in front and places it in the callers, so in 136. It is a question for the person (`docs/open-questions.md`); `open_regular` is the same for both answers.
2. **CD3 should carry the stronger reason for the owner check.** Without the check the mode from the handle proves little against a user who may write the folder: that user can put a file of their own at the path, open to all while the daemon opens it and `0600` when the handle is asked (H5 of 135; design review 1, finding 6 (b) and point 3). And the sentence of CD3 “striking it removes step 2 of CS1, the variant `ForeignOwner` and the cases 101, 102 and 103, and nothing else” is not so: striking it also removes the second and the third “cannot” of 10.8. The reviewer says: keep the check. It is a question for the person (A8).
3. **The first “cannot” of 10.8 says too much.** A link to a file on a volume that the user controls, or that hangs, still holds the call (N3 of 135 and its section 12).
4. **The rewording of 10.6 is not the smallest change.** With a look in front (note 1) no line changes. With A1 as designed, the six comments must change, because each would say the opposite of the new specification. The two test names need not: no assertion depends on them, they are listed in the merged notes of 132 (line 95) and of 134 (line 78), and the same words stay in two more frozen names that 136 does not touch (`config_main`, case 72; `state_logs`, case 26 (d)). So either the names stay, or the design says what becomes of the two lists in the merged notes.
5. **A change of frozen tests of two merged tasks goes through the review of 136.** That review writes a `test-change-N.md` for it, and the acceptance test author matches the lines by their text and not by their number.
6. **Case 108 freezes the manifest of `pero-config` in a case of kind A.** 132, 133 and 134 held it by commands; after 108 every later dependency of the crate is a change of a frozen test, as case 76 of 014 is for the platform crate. The design says whether that is meant.
7. **CD6 changes an answer of a merged statement** (the mode `0o044` was `OpenToOthers`). No frozen case has such a mode, as 10.5 says; look whether a unit test of `secrets.rs` has one before case 109 promises unchanged values.
8. **The swap cases 105 to 107 inherit finding 4 of design review 1.** The convention “The swap” of 135 was changed for it in iteration 2: a floor of moves, a reader that must have seen both entries, a round that ends at the first answer that is not allowed. The design of 136 takes that convention over or writes its own.
9. **`ForeignOwner` is a new variant of a public enum of a merged crate.** The review of 136 confirms that nothing matches `SecretsError` exhaustively.
10. **The cases 101, 102 and 104 depend on who runs them,** and at 551668c the head of `test-cases.md` said so. As the user id 0 the cases 101 and 102 cannot tell the owner check from the mode check. The form that design review 1 asks of 135 for such a case (finding 5) is a line written directly to `std::io::stderr()` that names what was not checked, and then the check that the row names for that user.
11. **The draft reaches main only with the pull request of 135.** The designer of 136 starts from a main that holds it, or gets it handed over.

## What 135 gives the callers

Sections 4 to 6 of the specification of 135, and its section 10, which says what was checked so that 136 needs no change of that interface: every frozen answer of 132 and 134 that depends on what the open does has a row in K1 and a case of 135; a look in front of the call or none; an owner check or none.

## The callers in `pero-config`

The text of section 10 of `spec.md` at 551668c, from its first sub-heading to its end. Its first two lines, the heading “10. Part 2: the callers in `pero-config` (proposed task 136-config-open)” and the sentence that called the section the specification of part 2, are not moved: the section is no specification.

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

## The assumptions of the draft

The lines A7 to A12 of section 13 of `spec.md` at 551668c. Each is also in `docs/open-questions.md`, under `## 135-config-secrets-open`, marked “(136)”; the design of 136 takes them into a section of its own there.

- A7. `pero-config` depends on `pero-platform` (CD1).
- A8. The owner of a secrets file must be the user of the daemon (CD3).
- A9. A secrets file that its owner may not read is `Read`, not `OpenToOthers` (CD6).
- A10. Frozen tests of 132 and 134 are reworded, and new cases get a new target (CD7).
- A11. The reads of the main file and of the space files stay as they are (CD8).
- A12. The holes of the frozen lists of 132 and the minor findings of 133 and 134 stay in the backlog (CD9).

## The cases of the draft

The conventions and the table of the part “Part 2: the cases of 136-config-open” of `test-cases.md` at 551668c. The kinds A, U, R and C are those of `test-cases.md` of 135; the cases of kind A were meant for a new target `tests/acceptance/tests/config_open/`.

The conventions are those of the frozen targets `config_secrets` and `config_sources`, whose helpers the new target `config_open` writes again for itself: `keyed(x, more)`, `EF(x)`, `secrets(x, bytes)`, `mode(x, m)`, `names(x)`, `fetch(x, [..])`, `Read(x, kind)`, `NotAFile(x)`, `OpenToOthers(x, m)` as in the test cases of 132, and `scan`, `file_at` and `read` as in those of 134. `me`, `threaded` and the swap are as in part 1; in a swap of part 2 the name that moves is the link that the case names, and the reader makes the call that the case names.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 101 | The space file of `prod` has `secrets_file = "/bin/sh"`. The test asks `std::fs::metadata("/bin/sh")` and fails unless it names a regular file whose `uid()` is 0 and whose mode `m` (`& 0o7777`) has a bit of `0o077` | `names(prod)`; `fetch(prod, [A])`; `fetch(prod, [])` | An ordinary user: the first two are `SecretsError::ForeignOwner` with the space `prod`, the file `/bin/sh`, `owner` 0 and `daemon` `me`. The user 0: the first two are `OpenToOthers(prod, m)`. For both: the third is an empty map, because nothing is read for no names (132 P4, step 1) | CS1, CD3, CD4 | A |
| 102 | `keyed(prod, "")`; `EF(prod)` is a symbolic link to `/bin/sh`, checked as in 101 | `names(prod)` | As the first answer of 101, with the file `EF(prod)` | CS1, CS2 | A |
| 103 | The value `SecretsError::ForeignOwner` with the space `prod`, the file `/etc/pero/secrets/prod.env`, `owner` 0 and `daemon` 501, built by the test; and the same with a file text that holds a line feed | `to_string()`; `source()` | `the secrets file /etc/pero/secrets/prod.env of the space prod belongs to the user with the id 0, not to the user with the id 501 that the daemon runs as`, and no source. In the second the line feed is written as U+FFFD, as in every message of `SecretsError` | CS7 | A |
| 104 | `keyed(prod, "")`; `secrets(prod, "A=made-up-1<LF>")`; `mode(prod, 0o044)`, with the guard | `names(prod)`; `fetch(prod, [A])` | An ordinary user: both `Read(prod, PermissionDenied)`. The user 0: both `OpenToOthers(prod, 0o044)` | CS1, CD6 | A |
| 105 | `keyed(prod, "")`; the files `t/good.env` (`A=made-up-good<LF>`, mode `0o600`) and `t/wide.env` (`A=made-up-wide<LF>`, mode `0o644`); the swap of the link `EF(prod)` between `one` = `t/wide.env` and `other` = `t/good.env`; one provider for the whole case | The reader calls `fetch(prod, [A])` | Every answer is one of two: `A` = `made-up-good`, or `OpenToOthers(prod, 0o644)`. The value `made-up-wide` is never given, and there is no other error. This is the second probe of 132, code review 1, finding 3 | CS1, CS2, CS4 | A |
| 106 | The same `t/good.env`; `pipe(t/q)`; the swap of the link `EF(prod)` between `one` = `t/q` and `other` = `t/good.env` | The reader calls `names(prod)` | Every answer is one of two: the name `A`, or `NotAFile(prod)`. The reader ends. This is the first probe of the same finding | CS1, CS5 | A |
| 107 | A space with `pero/a.yaml`, which is a symbolic link to `t/small` (the bytes `small`); `scan`; the `WorkflowFile` of `a.yaml` is kept; `pipe(t/q)`; then the swap of the link `pero/a.yaml` between `one` = `t/q` and `other` = `t/small` | The reader calls `read(100)` of the kept value | Every answer is one of two: the bytes `small`, or `WorkflowFileError::NotAFile` with the path of `a.yaml`. The reader ends | CW1, CW3 | A |
| 108 | `crates/pero-config/Cargo.toml`, read with `toml` | Look at the tables | The keys of `dependencies` are exactly `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror` and `toml`, each with `workspace = true` and nothing else. The keys of `dev-dependencies` are exactly `tempfile` | CD1 | A |
| 109 | In `src/secrets.rs` and `src/sources.rs` | The unit tests of the two files that stage a kind, a mode or a size | They pass with their expected values unchanged | CS1, CW1 | U |
| 110 | The diff | Read how a secrets file is read | One call of `pero_platform::open_regular` with `LastLink::Follow`; then the owner and the mode, both from the `OpenedFile`; then one read of at most `MAX_FILE_BYTES + 1` bytes from its file. The path is given to nothing else: no `std::fs::metadata`, no `File::open`. Nothing is written, created, removed or locked. Nothing reads the environment, the current directory or the time; the effective user id is read once in a read of a file. This row replaces case 72 of 132 | CS1, CS4, CS6 | R |
| 111 | The diff | Read `WorkflowFile::read` | The three steps of CW1 in their order: the call of `open_regular` with `LastLink::Follow`, the size from the `OpenedFile`, and a read through a bound of `max_bytes + 1` bytes that cannot overflow for `usize::MAX`. The path is given to nothing else. Nothing is allocated from the size that the file claims without the bound. This row replaces case 69 of 134 | CW1, CW2 | R |
| 112 | The diff | Read the documentation comments that CS8 and CW3 name | They say what the specification says now: “no byte of it was read” in the place of “not opened”; one case of a wait without an end for `WorkflowFile::read`; the sentence about who may write the folder of a secrets file is still there | CS8, CW3 | R |
| 113 | The diff | `git diff main...HEAD -- tests/acceptance/tests/config_secrets tests/acceptance/tests/config_sources` | Only the lines of the table of section 10.6, with the words given there, and the lines next to them that the new words moved. No assertion, no expected value and no helper changed | CD7 | R |
| 114 | The task worktree, built | `cargo tree -p pero-config -e normal --depth 1`; `git diff main -- Cargo.lock` | Six lines below the crate: `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror`, `toml`. The lock file gained the one line `"pero-platform",` in the list of the package `pero-config` and no `[[package]]` entry. This row replaces case 69 of 132, case 50 of 133 and case 65 of 134 | CD1 | C |
| 115 | The same | `scripts/check.sh`; then `cargo test -p pero-acceptance --test config_open`, 20 times in a row; then `cargo test -p pero-acceptance --test config_secrets --test config_sources` | All exit with 0 | CD7 | C |
| 116 | The same | A search of every file below `crates/pero-config/src` for `unsafe_code`, `target_os` and `libc` | No hit: the crate still names no system and no number of one (132 W5) | CD1 | C |

### Coverage of the draft

The rows of the coverage table of `test-cases.md` at 551668c that are about the statements of the draft.

| Statement | Cases |
| --- | --- |
| CS1 | 101, 102, 104, 105, 106, 109, 110 |
| CS2 | 102, 105; the frozen case 25 of 132 for the mode of what a link leads to |
| CS3 | 101 |
| CS4, CS6 | 110 |
| CS5 | 106 |
| CS7 | 103 |
| CS8, CW3 | 112 |
| CW1, CW2 | 107, 109, 111 |
| CD1 | 108, 114, 116 |
| CD3 | 101, 102 |
| CD4 | 101 for the owner before the mode; the frozen cases 23 (a) and 30 of 132 for the kind before the owner and before the mode |
| CD5 | 111 |
| CD6 | 104 |
| CD7 | 113, 115 |
| CD8, CD9 | Nothing is built; no case |

### Count of the draft

Part 2, the proposed task 136: 16 cases: 8 of kind A (101 to 108), 1 of kind U (109), 4 of kind R (110 to 113), 3 of kind C (114 to 116).
