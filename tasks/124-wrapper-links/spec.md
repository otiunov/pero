# 124-wrapper-links: the wrapper never writes through a link in the attempt folder

Design iteration 1. Crate: `pero-wrapper`. Depends on 123-wrapper-log-cap, merged; it stands on the wrapper as main 6f11752 has it. 125-wrapper-workdir-links follows it in the crate.

**Read section 8 first if you are going to run anything of this task.** The wrapper sends signals to process groups. Section 6 of the 120 specification (X1 to X11), section 7 of the 121 specification (XL1 to XL11), section 6 of the 122 specification (XG1 to XG11) and section 8 of the 123 specification (XC1 to XC10) bind every session that designs, tests, reviews or changes the wrapper, and section 8 here adds to them. This task changes no line of the code that signals.

References in this text: “121 G1” is statement G1 of `tasks/121-wrapper-logs/spec.md`, “123 CR7” one of `tasks/123-wrapper-log-cap/spec.md`, “120 E5” one of `tasks/120-wrapper-run/spec.md`, “014 AW3” one of `tasks/014-platform/spec.md`, “113 PK5” one of `tasks/113-state-prune/spec.md`, and so on. A statement without a task number is one of this specification.

Words:

- **The attempt folder** is the folder of the log file and of the result file of one attempt. In the layout of 110 it is the step folder.
- **The temporary name** of a file at `path` is `.` + the file name of `path` + `.tmp` in the folder of `path` (121 G1, 014 AW2). The wrapper has two: the one of the log, such as `.attempt-1.log.tmp`, and the one of the result, such as `.attempt-1.result.json.tmp`.
- **Create new** is one call: `std::fs::OpenOptions` with `read(true)`, `write(true)` and `create_new(true)`, and no other option. The system creates a regular file under the name, or fails with the kind `AlreadyExists` when anything has the name. It follows no link at the name, creates nothing where a link leads, opens nothing that exists, and does not wait.
- **To remove a name** is `std::fs::remove_file`: the entry goes. What a symbolic link led to stays as it was, and a file that has other names keeps them and its bytes.
- **A look** at a name is `std::fs::symlink_metadata`, which follows no link at the name.
- **A link** is a symbolic link or a hard link. A hard link is a file that has more than one name.

## 1. Scope

The board line: “Opened by the main session on 2026-12-30 from finding F1 of 123 code review 1: the wrapper never writes through a link in the attempt folder. Today the creation of a log (121 G1, `File::create`) and the temporary name of a drop (123 CL9, CR7) follow a symbolic link and write into a hard-linked file; a dangling link creates a file where it points, which can be outside the data root. Only the daemon's user can put such a link there. Its design says how each name is opened (for example a file this call always creates itself), what a leftover temporary file of a killed wrapper then meets, and which frozen lines of 121 and 123 change (case 13 of 123 asserts the error kind for a folder at that name); such changes go through specification review. The counterpart of 116-state-links for `pero-wrapper`.”

What the wrapper writes in the attempt folder today, all of it (read in `crates/pero-wrapper/src/` at main 6f11752):

| Name | Where | How it is written today | A link at the name today |
| --- | --- | --- | --- |
| The temporary name of the log, at the creation | `logfile.rs`, `open_temporary` | Opened for reading and writing, created or emptied | Followed: the file behind a symbolic link is emptied and written, a file is created where a dangling link leads, a hard-linked file is emptied and written |
| The temporary name of the log, at every drop | The same function | The same | The same, and the link then gets the name of the log, so every later entry goes into that file too |
| The name of the log | `logfile.rs`, two calls of `std::fs::rename` | Never opened: the name is given by a rename | Replaced as an entry. What it led to is not touched |
| The log file, at every append and in the copy of a drop | `logfile.rs` | Through the handle that the creation or the drop returned | No name is used |
| The temporary name of the result | `pero_platform::write_atomic`, called in `command.rs` | `File::create`: created or emptied | Followed, as in the first row. A named pipe at the name makes the call wait for ever |
| The name of the result | The rename inside `write_atomic` | Never opened | Replaced as an entry (014 AW3) |

Nothing else: the end of the wrapper that the daemon holds (`launcher.rs`) writes no file, the command of the step gets pipes and `/dev/null`, and the working directory is only entered. So three opens are at fault, and they are one kind of open: a temporary name that is created or emptied.

In scope:

- How the wrapper opens each of its two temporary names: as a new file that the call creates itself, and never as a file that exists.
- What then meets what has the name already: a temporary file that a killed wrapper left, a symbolic link, a hard link, a named pipe, a folder.
- The step result: the wrapper writes it with a function of its own that does what `pero_platform::write_atomic` does and opens the temporary name in the new way (decision ND5).
- The statements of 120, 121 and 123 that say otherwise, reworded (section 7).
- The frozen tests: none changes (section 9.5).

Out of scope:

- **The folders above the names.** The system resolves the path of the attempt folder, and a link in the place of that folder or of a folder above it is followed (limit NM1). Who keeps links out of those places is the state store, in 116-state-links, with the link walk of 028-platform-link-walk if its design wants it.
- **Reading.** The wrapper reads no file by its name. What the daemon does when it reads a result or a log whose name somebody gave to a link is 116.
- **The working directory of a step.** That is 125-wrapper-workdir-links.
- **`pero_platform::write_atomic` itself**, and with it the state store and the stub store of the crate `pero`. This task does not change the platform crate. Section 11 proposes the platform task.
- **A second name for the wrapper's own log.** Whoever hard-links the log file of a running attempt sees the bytes under both names. The file is the wrapper's own, and nothing is written through a name (limit NM5).
- **The mode of the log handle.** Code review 2 of 123 remarked, as no finding, that the handle of a log is not opened for appending, so a file that somebody cuts short behind the back of the wrapper gets its next entry behind a hole. That is no link and no name: it stays as it is (limit NM6), and section 11 passes it on.
- **Contracts.** No contract type is used in a new way, and none is missing.

## 2. Decisions

Each decision names what it follows from. A decision that the concept does not cover is an assumption: it has a number in section 13 and an entry in `docs/open-questions.md`.

- **ND1. A temporary file is always a file that the call creates itself.** The wrapper opens a temporary name with *create new* and in no other way. The system then guarantees what no look can: the file did not exist before the call, has one name, and is a regular file. A symbolic link at the name is not followed, a dangling one creates nothing where it leads, a hard-linked file is not opened, and a named pipe is not waited for. This is the example that the board line gives, and it needs nothing beyond `std`, on Linux and on macOS (section 9.4 has the measurement). It follows from the design rules “The daemon writes only into the data root” and “Every state file has exactly one writer … Writes go through a temporary file and a rename”: a write that goes where a link leads is a write that the rule does not cover. Assumption NA1.
- **ND2. What has the temporary name and is no folder is removed, as a name, and never looked at.** A temporary file of a wrapper that was killed must not stand in the way of a rerun or of the next drop (121 G9, 123 CV6, 014 AW4), so something that has the name cannot simply fail the call. And the wrapper does not try to tell a leftover from an entry that somebody planted: that would be a look followed by an act, which is the very pattern that a swapped entry defeats (113 PK5), and nothing would rest on the answer. Removing a name in the attempt folder touches nothing outside it: a link is removed and not what it leads to, and a file with other names keeps its bytes under them. The temporary names are the wrapper's own: 110 lists no name that starts with a dot, 112 never reads one (112 FI3), and the cleanup removes them (113 PL3). Assumption NA2.
- **ND3. The order is: create, and only when something has the name, remove it and create once more.** In the usual case, where nothing has the name, the wrapper makes one call and removes nothing. When the second creation fails too, the call fails: there is no loop, so a process that puts an entry back as fast as the wrapper removes it cannot hold the wrapper.
- **ND4. A folder at a temporary name fails the call, with the kind `IsADirectory` on both systems, and stays.** A folder is never a leftover of the wrapper, `remove_file` does not remove one, and the wrapper removes no folder anywhere. The system reports this differently: for the removal of a folder Linux answers “is a directory” and macOS “operation not permitted”. So after a removal that failed the code looks at the name once, and when the look shows a folder it makes an error of the kind `std::io::ErrorKind::IsADirectory`. The look decides nothing but the error. 123 does the same for a read that comes short (123 CR2: “an error of the kind `UnexpectedEof`, which the code makes because the system reports none for it”). The kind is the one that the merged code reports for this case, because there the system refuses to open a folder for writing. So the frozen case 13 of 123, which asserts it, stands as it is (ND8). Assumption NA3.
- **ND5. The wrapper writes the step result with a function of its own.** `pero_platform::write_atomic` opens its temporary name with `File::create`, which follows a link and waits for ever on a named pipe (measured, section 9.4). The platform crate is not this task's to change, one platform task runs at a time and two are waiting, and `std` is enough. So the wrapper gets one private function that does what `write_atomic` does, step for step and with the same errors, and opens the temporary name by ND1 to ND4. The type of the error stays: `WrapperError::Write` keeps its source `pero_platform::AtomicWriteError`, whose variants the wrapper builds itself, as the state store already does for a failure that its tests inject (`crates/pero-state/src/file/io.rs`). No public item changes. Section 11 proposes the platform task that gives `write_atomic` the same rule; when it is merged, the wrapper may go back to it without a change of behaviour. Assumption NA4.
- **ND6. One function opens, for all three places.** The creation of a log, a drop and the result share one private function. The crate then has exactly one place that opens a file for writing, which a reviewer reads once and a command can check (NY1).
- **ND7. The names of the log and of the result are given by a rename, as before.** A rename replaces the entry at the new name itself: a symbolic link there is replaced and what it led to is not touched, and a hard-linked file keeps its bytes under its other names (014 AW3, 121 G2; measured again on both systems). Nothing changes here.
- **ND8. No frozen test line changes.** A design that reports the error of the system as it comes would change one frozen line: with *create new* a folder at the temporary name gives `AlreadyExists`, and line 61 of `tests/acceptance/tests/wrapper_log_cap_pure/failures.rs` asserts `IsADirectory`. ND4 is as safe, because the safety is in *create new* and the kind only says what is wrong, and it says it better: “a folder has the temporary name” against “file exists”. So the design keeps the kind, and no frozen line of 120, 121, 122 or 123 changes (section 9.5). `CLAUDE.md`, “Tests”: frozen tests change only through specification review; the main session asked for a design that changes none where one exists that is as safe.
- **ND9. No log line for an entry that was removed.** The wrapper says nothing when it removes what had a temporary name. It would need a look to tell a leftover, which is ordinary after a kill, from a link, and it logs failures only (123 CD17). Assumption NA5.
- **ND10. One pull request, no change outside the crate, no new dependency, no contracts task.** Section 10 has the files and the size.

Rejected:

| Idea | Why not |
| --- | --- |
| Open the temporary name with a flag that refuses a symbolic link (`O_NOFOLLOW`) and keep “create or empty” | The value of the flag differs between Linux and macOS and between processor families, so it needs the platform crate; and it does not stop a hard link or a named pipe. *Create new* stops all three and is `std` |
| Look at the name first and open it only when it is a regular file with one name | A look and an open are two steps; the entry can be swapped in between (113 PK5) |
| Open what has the name, then ask the handle what it is | The file is emptied by the open, or must be emptied after it; a named pipe is waited for; a device does what its driver does. The wrapper would touch what is not its own before it knows |
| A new temporary name for every call, with a random part | A killed wrapper would leave a file that nothing ever reuses; 110, 112 and 113 know the fixed name; and with *create new* a fixed name is as safe |
| Fail when anything has the temporary name | A leftover of a killed wrapper would block every rerun of the attempt and every later drop (ND2) |
| Remove first, then create | The same result, with a removal that fails in every ordinary call (ND3) |
| Repeat the removal and the creation until it works | A process that races the wrapper would hold it for ever (ND3) |
| Report `AlreadyExists` for a folder at the temporary name and change the frozen line | ND8 |
| Remove an empty folder at the temporary name | The wrapper removes no folder; a folder there is nobody's leftover, and the frozen cases 13 and 31 of 123 assert that it stays |
| Change `pero_platform::write_atomic` in this task | Another crate with its own task queue (ND5); proposed in section 11 |
| Keep `write_atomic` and remove the temporary name in front of it | A link that is put there between the removal and the open is followed: less safe than ND1 |
| Change the source of `WrapperError::Write` to `std::io::Error` | A change of the public interface of 120 for nothing |
| Open the log handle for appending | Not a matter of links (section 1, out of scope) |
| Refuse to start when the attempt folder is reached through a link | That is the folder above the name: 116 and 028 (limit NM1) |

## 3. The names at a glance

After this task, for each name that the wrapper touches in the attempt folder:

| Name | Opened for writing | Given its name by | Removed by the wrapper |
| --- | --- | --- | --- |
| The temporary name of the log | *Create new*, at the creation and at every drop (NF1) | The creation itself | When something that is no folder has it in front of a creation (NF3), and after a failure of the call that created it (NF6) |
| The name of the log | Never | `std::fs::rename` from the temporary name (NG3) | Never |
| The temporary name of the result | *Create new* (NS1) | The creation itself | As the temporary name of the log |
| The name of the result | Never | `std::fs::rename` from the temporary name (NS3) | Never |

```
The temporary name holds:      nothing        a file, a link, a pipe      a folder
                                  │                     │                     │
create new ───────────────────▶  Ok            AlreadyExists           AlreadyExists
                                  │                     │                     │
remove the name                   │                    Ok              fails; a look shows the folder
                                  │                     │                     │
create new, once more             │                    Ok              ── the call fails: IsADirectory,
                                  ▼                     ▼                  the folder stays
                      a new file of this call: regular, empty, one name
```

## 4. Interface

**Nothing public changes.** Every public item of the crate keeps its name, its signature, its traits, its fields and its messages, as 120, 121, 122 and 123 left them. The acceptance tests of this task use these, unchanged:

```rust
impl LogFile {
    pub fn create(path: &std::path::Path) -> Result<LogFile, LogFileError>;
    pub fn with_cap(path: &std::path::Path, cap: u64) -> Result<LogFile, LogFileError>;
    pub fn append(&mut self, entries: &[u8]) -> Result<(), LogFileError>;
}

#[derive(Debug, thiserror::Error)]
pub enum LogFileError {
    #[error("cannot create the log file {}", path.display())]
    Create { path: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("cannot write to the log file {}", path.display())]
    Append { path: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("cannot drop the middle of the log file {}", path.display())]
    Replace { path: std::path::PathBuf, #[source] source: std::io::Error },
}

#[derive(Debug, thiserror::Error)]
pub enum WrapperError {
    // … `Read`, `Input`, `Wait` and `Encode` as in 120 …
    #[error("cannot write the step result file {path}")]
    Write { path: String, #[source] source: pero_platform::AtomicWriteError },
}
```

and `StepStart::new`, `env`, `log_file` and `log_cap`, `Launcher::start`, `StartedStep`, and of the harness `pero_acceptance::launcher`, `wait_wrapper`, `wait_for`, `Sandbox`, `t0` and `STEP_PATH`.

The source of an error can now be one that the code makes (NF4): its kind is part of the interface, its text is not. The text names the temporary path, starts in lower case, has no full stop at its end, and holds no byte of the output of a command.

`run_wrapper` keeps its signature and its exits (120, section 4.5): code 0 when the result file is written, code 1 for a `WrapperError`, signal 15 for a stop request that came before the wrapper could listen. The document between the two ends gains no member. The result file is a `StepResult` as before.

**Private parts.** The one function that opens (ND6) and the function that writes the result (ND5) are private to the crate. The developer chooses their names and their module; NY1 to NY5 fix what they do. This text calls them “the opener” and “the result writer”.

## 5. Behaviour

The letters of the statements: NF a new file at a temporary name; NG the log; NS the step result; NK what an entry at a name meets, which follows from the others and is what the tests look at; NY the discipline of the code.

### 5.1 A new file at a temporary name

These hold for both temporary names and for every caller of the opener.

- NF1. **The one way to open.** Outside its tests, the code of the crate opens a file for writing in one way only: *create new* at a temporary name. So no name is opened for writing when something has it; the name of the log and the name of the result are never opened for writing at all; no file is truncated; and every byte that the wrapper process writes into a file goes through a handle that a *create new* of this process returned, into a file that did not exist before that call.
- NF2. **Nothing has the name.** The file is created. It is a regular file, empty, with one name, and with the permissions of a newly created file (0o666 without the bits of the mode mask), as before.
- NF3. **Something that is no folder has the name.** The first creation fails with the kind `AlreadyExists`. The code then removes the name and creates again, once. This holds whatever has the name: a regular file, such as the temporary file of a wrapper that was killed, also one that may not be written; a symbolic link, whether it leads to a file, to a folder or nowhere; a file that has other names; a named pipe; a socket; a device. What had the name is not opened, not read, not emptied and not written, and nothing is asked about it. After the removal a symbolic link is gone, what it led to is as it was, and nothing was created where it led; a file with other names has one name less and all its bytes; and a handle that somebody opened earlier on a file that was removed still reads the bytes that the file had. A named pipe is removed without being opened, so the call does not wait for another process. The new file is as NF2 says.
- NF4. **A folder has the name.** The first creation fails with `AlreadyExists`, and the removal of the name fails, because a folder is not removed. The code then looks at the name once. When the look shows a folder, the call fails with an error of the kind `std::io::ErrorKind::IsADirectory` that the code makes, on Linux and on macOS alike. The folder stays as it was, with everything in it: the wrapper does not enter it and removes nothing in it. The look only chooses the error.
- NF5. **Every other failure.**
  - The first creation fails with another kind than `AlreadyExists`, for example because the folder does not exist (`NotFound`), because a file stands in the place of the folder (`NotADirectory`), or because the folder may not be written (`PermissionDenied`): the call fails with that error of the system. Nothing was removed.
  - The removal finds nothing at the name, because the entry went away in between: the code goes on to the second creation as after a removal.
  - The removal fails and the look shows no folder, or the look itself fails: the call fails with the error of the removal as the system gave it.
  - The second creation fails: the call fails with its error, whatever the kind, `AlreadyExists` included. There is no third creation and no second removal. This can only happen when another process gives the name to something between the removal and the second creation.
- NF6. **What is removed after a failure.** A caller whose later step fails, which is a write, the copy of a drop or the rename, removes the file that its call created, by its temporary name, as before (121 G3, 123 CE5, 014 AW9); if that removal fails too, the file stays behind and the error is still the first one. What NF3 removed stays removed. A call whose creation failed removes nothing more: no file of this call has the temporary name then.
- NF7. The opener asks the system to write nothing out, reads no clock, starts no thread and no task, uses nothing of Tokio and nothing of the platform crate, and makes at most these calls: one creation; or a creation, a removal and a creation; or a creation, a removal and a look.

### 5.2 The log

- NG1. **The creation.** `LogFile::with_cap(path, cap)`, and with it `LogFile::create(path)`, does what 121 G1 says, with the temporary file created by NF1 to NF5: a path without a file name is refused first, as before (121 G3); then the temporary file is created; the header is written to it; one rename gives it the name `path`. A failure of the opener gives `LogFileError::Create { path, source }` with the path that was given and the error of NF4 or NF5 as its source. Whatever had the name `path` is then untouched, and no file of this call has the temporary name.
- NG2. **A drop.** Step 2 of 123 CR1 creates its file by NF1 to NF5. A failure of the opener gives `LogFileError::Replace { path, source }` with the path that the file was created with and the error of NF4 or NF5 as its source. The file that has the name of the log is then untouched (123 CE5), and the value writes nothing more (123 CE6).
- NG3. **The name of the log** is given by `std::fs::rename` from the temporary name and by nothing else, at the creation and at every drop. The rename replaces the entry at that name itself. A symbolic link there is replaced by the new file, and what it led to is not touched; a file with other names is replaced, and keeps its bytes under its other names; a folder there refuses the rename with the error of the system, as before (case 043 of 121, case 14 of 123).
- NG4. **Appends and the copy of a drop go through the handle** (121 G4, 123 CR2): into the file that this value created, and out of it, whatever has the name of the log at that moment. When somebody has given the name of the log to a link, the entries still go into the wrapper's own file, and the next drop replaces the link by NG3.
- NG5. **In the wrapper.** A log that cannot be created stops the step before it starts, by 121 J1, with the text `cannot create the log file `, the path, `: ` and the `Display` text of the source. A drop that fails gives the log up, by 123 CW2. Both are as before; only the source for a folder at the temporary name is now the error of NF4.

### 5.3 The step result

- NS1. **The result writer.** The wrapper writes the bytes of the step result to the result path of the document with a function of its own, and no longer with `pero_platform::write_atomic`. It does, in this order:
  1. A path without a file name, such as `/` or the empty path, gives `AtomicWriteError::NoFileName { path }`. Nothing is written.
  2. The temporary file is created at the temporary name of the result path by NF1 to NF5. A failure gives `AtomicWriteError::Create { temp, source }` with `temp` the temporary path and `source` the error of NF4 or NF5.
  3. All bytes are written to it. A failure gives `AtomicWriteError::Write { temp, source }`, and the file that this call created is removed (NF6).
  4. The file is closed, and one rename gives it the name of the result. A failure gives `AtomicWriteError::Rename { temp, path, source }`, and the file that this call created is removed (NF6).

  Nothing is flushed to disk, and no folder is created (014 AW2, AW10).
- NS2. Every failure of NS1 is `WrapperError::Write { path, source }` with `path` the result path as the document has it. `run_wrapper` returns it, and the process ends with the code 1 and without a result file (120, section 4.5), as before. The log of the attempt, when it has one, is complete and closed by then (121 H5).
- NS3. **The name of the result** is given by that one rename and by nothing else. It replaces the entry at the name itself, as NG3 says for the log (014 AW3).
- NS4. On success the result file is a regular file with one name that holds exactly the bytes of the step result, with the permissions of a newly created file, and nothing has the temporary name. `run_wrapper` returns `Ok(())` exactly then (020 W6, 120 E5).
- NS5. Everything else about the result is as before: what it holds (120 E1 to E4; 019; 123 CS1 to CS5), that it is written once, and when: after the capture has ended and the log file is closed (121 H5).

### 5.4 What an entry at a name meets

This table follows from NF, NG and NS. It is what the test cases stage and look at. “A temporary name” is the one of the log, at the creation and at a drop, or the one of the result. “A final name” is the name of the log or of the result.

| # | What has the name | At a temporary name | At a final name |
| --- | --- | --- | --- |
| NK1 | Nothing | The new file is created (NF2) | The rename gives the name |
| NK2 | A regular file: a leftover of a killed wrapper, an old log, an old result | The name is removed, and a new file is created. The old file is never opened: a handle that was opened on it before still reads its old bytes, also when the file could not be written (NF3) | Replaced by the rename. A handle that was opened on it before still reads its old bytes (121 G2) |
| NK3 | A symbolic link to a file | The link is removed. The file is as it was (NF3) | The link is replaced by the new file. The file is as it was (NG3, NS3) |
| NK4 | A symbolic link that leads nowhere | The link is removed. Nothing is created where it led (NF3) | The link is replaced. Nothing is created where it led |
| NK5 | A symbolic link to a folder | The link is removed. The folder is as it was (NF3) | The link is replaced. The folder is as it was |
| NK6 | A file that has another name (a hard link) | This name is removed. The file keeps its bytes and its other name (NF3) | This name is replaced. The file keeps its bytes and its other name |
| NK7 | A named pipe, a socket, a device | The name is removed without an open, and the call does not wait (NF3) | Replaced by the rename |
| NK8 | A folder | The call fails with a source of the kind `IsADirectory`: `LogFileError::Create`, `LogFileError::Replace`, or `WrapperError::Write` over `AtomicWriteError::Create`. The folder stays, with what is in it (NF4) | The rename fails with the error of the system, which is of the kind `IsADirectory` on both systems: `LogFileError::Create`, `LogFileError::Replace`, or `WrapperError::Write` over `AtomicWriteError::Rename`. The folder stays, and the temporary file of the call is removed (NF6) |

- NK9. **Nothing outside.** In every row, no file outside the attempt folder is created, changed, emptied or removed, and no file inside it but the wrapper's own: the file at the temporary name that the call created, and the entries at the two final names. The one thing that the wrapper removes besides its own files is the entry at a temporary name (NF3).

### 5.5 The discipline of the code

Checked by review (test cases of kind R) and by commands (kind C).

- NY1. Outside `src/tests/`, the crate has exactly one place that opens a file for writing: the opener, one private function, built on `OpenOptions` with `read(true)`, `write(true)` and `create_new(true)`. The creation of a log, a drop and the result writer call it. The crate holds no `File::create`, no `.create(true)`, no `.truncate(…)`, no `.append(…)`, no `std::fs::write`, no `std::fs::copy` and no call of `pero_platform::write_atomic`.
- NY2. The crate gives a file a name only with `std::fs::rename`, from a temporary name that the same call created through the opener, at three places: the creation of a log, a drop, the result writer. It makes no link of either kind.
- NY3. The crate removes only with `std::fs::remove_file`, and only a temporary name: in the opener (NF3), and after a failure of the call that created the file (NF6). It never removes a final name, and never a folder: no `remove_dir`, no `remove_dir_all`.
- NY4. The crate looks at a name at one place only, in the opener after a removal that failed (NF4), and the answer chooses an error and nothing else. No write, no creation and no removal rests on something that was asked about a name before: there is no “look, then open”.
- NY5. The crate resolves no path itself: no `canonicalize`, no `read_link`.
- NY6. This task changes no line of `sequence.rs`, `shell.rs`, `signals.rs`, `adopted.rs`, `launcher.rs`, `mask.rs`, `encoder.rs`, `capture.rs` and `document.rs`. The code it adds names no `pero_platform::send_signal`, no `SignalTarget` and no `Signal`, builds no process id and receives no sender (121 Y3; 120 K1 to K7).
- NY7. Outside its tests the crate still starts no thread and no task (121 Y1), holds no `unsafe`, no `cfg(target_os)` and neither of the texts `unsafe_code` and `target_os` under `src`, calls no `sync_all`, `sync_data` and no flush to disk, adds no dependency and turns on no feature; `Cargo.lock` and every manifest are unchanged. `LogFile` uses what 123 CY2 lists, and the opener uses `std::fs` and `std::io` alone.
- NY8. No log line and no error of the code that this task adds holds a byte of the output of a command or a value (121 I4). The error of NF4 names the temporary path. The wrapper logs nothing when it removes what had a temporary name (ND9).
- NY9. The documentation at the head of the crate (`lib.rs`) gains a paragraph that says, in these words or in others: the wrapper writes only into files that it created itself, under a temporary name, and gives them their names by a rename; what has a temporary name and is no folder is removed and never opened; so the wrapper writes nothing through a symbolic link or into a file with another name in the attempt folder. The documentation of `LogFile::create` no longer says that a temporary file is emptied.

## 6. Examples

The attempt folder is `/data/a`, and `/other` is a folder outside the data root.

**A link at the temporary name of a log.** Before the wrapper starts, somebody ran `ln -s /other/victim.txt /data/a/.attempt-1.log.tmp`.

| | Before | After the creation of the log |
| --- | --- | --- |
| `/data/a/.attempt-1.log.tmp` | A symbolic link to `/other/victim.txt` | Nothing |
| `/data/a/attempt-1.log` | Nothing | A regular file, the header, 11 bytes |
| `/other/victim.txt` | 100 bytes | The same 100 bytes |

On main the third row reads “the header, 11 bytes”, and the second “a symbolic link to `/other/victim.txt`”.

**A step that plants a link for its own log.** The command of a step with the cap 65 536 is `ln -s /other/absent.txt /data/a/.attempt-1.log.tmp` followed by 2 000 lines of output. The log is created before the command starts, so the link stays until the first drop, which comes with the line 1 680. The drop removes the link, creates its new file, and the log goes on in it. `/other/absent.txt` never exists. On main the drop creates `/other/absent.txt` with 32 793 bytes of log, gives the link the name of the log, and writes every later line into that file.

**A folder at the temporary name when a drop is due.** The wrapper writes one line to the log of the daemon, of this kind, and gives the log up (123 X4):

```text
cannot drop the middle of the log file /data/a/attempt-1.log: a folder has the temporary name /data/a/.attempt-1.log.tmp; the log of the step s is given up, and its command goes on
```

The words between the first colon and the semicolon are the text of the made error, which is not part of the interface.

**A link at the temporary name of the result.** `ln /other/victim.txt /data/a/.attempt-1.result.json.tmp` gives a file of another folder a second name there. The wrapper removes that name, writes the result into a new file, and renames it. `/other/victim.txt` keeps its bytes and has one name again.

**A folder at the temporary name of the result.** The command of the step runs to its end, the log is complete, the wrapper writes no result and ends with the code 1 after the line

```text
pero: cannot write the step result file /data/a/attempt-1.result.json: cannot create the temporary file /data/a/.attempt-1.result.json.tmp: a folder has the temporary name /data/a/.attempt-1.result.json.tmp
```

on its standard error. How the binary joins the texts of an error and its sources is its own matter (020 M5); the three texts are those of `WrapperError::Write`, of `AtomicWriteError::Create` and of the made error.

## 7. What changes in 120, 121 and 123

### 7.1 Amendments of the three specifications

The developer makes these changes and no other in `tasks/120-wrapper-run/spec.md`, `tasks/121-wrapper-logs/spec.md` and `tasks/123-wrapper-log-cap/spec.md`. A code block holds exact text: a whole line of the file. “Old” is the text at main 6f11752, and every old line stands exactly once in its file (checked by a script of this design, `notes.md`). The new texts hold from the merge of 124.

Why these ten: three paragraphs that point a reader of the old specifications here, and the seven statements that say that a temporary file is emptied, that a link at its name is followed, or that the result is written with `write_atomic`. A reader of one of those alone would build the fault again.

**(a) 121, the pointer paragraph.** A new paragraph directly under the paragraph that begins `Task 123-wrapper-log-cap changed statements` (line 5), with an empty line before and after it:

```text
Task 124-wrapper-links changed how the temporary file of a log is opened: it is always a file that the call creates itself, and what has the temporary name and is no folder is removed first and is never opened, emptied or written. Changed: the first step of G1. The old and the new text stand in section 7.1 of `tasks/124-wrapper-links/spec.md`, and section 7.2 of that specification lists what else of this file the change touches. This file holds the new text, and it holds from the merge of 124.
```

**(b) 121 G1** (line 333). Old:

```text
- G1. `LogFile::create(path)` does, in this order: it creates the file `.` + the file name of `path` + `.tmp` in the folder of `path`, or empties it when it exists; it writes the header to it; it gives that file the name `path` by one rename. The value it returns appends to that very file. No folder is created.
```

New:

```text
- G1. `LogFile::create(path)` does, in this order: it creates the file `.` + the file name of `path` + `.tmp` in the folder of `path` as a new file, after it has removed what had that name and was no folder (124, NF1 to NF5); it writes the header to it; it gives that file the name `path` by one rename. The value it returns appends to that very file. No folder is created. (Text of 124: the first step, which no longer empties a file that exists.)
```

**(c) 123, the pointer paragraph.** A new paragraph directly under the paragraph that begins `Iteration 2 changed no decision` (line 5), with an empty line before and after it:

```text
Task 124-wrapper-links changed how the temporary file of a drop is opened: it is always a file that the drop creates itself, and what has the temporary name and is no folder is removed first and is never opened, emptied or written. Changed: step 2 of CR1; CR7; CE5; CL9; the second sentence of CY3. The old and the new text of each stand in section 7.1 of `tasks/124-wrapper-links/spec.md`, and section 7.2 of that specification lists what else of this file the change touches. This file holds the new text, and it holds from the merge of 124.
```

**(d) 123 CR1, step 2** (line 250). Old, with its two spaces in front:

```text
  2. The file with the temporary name is created, or emptied when it exists.
```

New:

```text
  2. The file with the temporary name is created as a new file. What had that name and was no folder is removed first and is never opened, emptied or written (124, NF1 to NF5). (Text of 124: the whole step.)
```

**(e) 123 CR7** (line 259). Old:

```text
- CR7. A file that already has the temporary name, left by a wrapper that was killed or by anything else, is emptied and used (121 G1).
```

New:

```text
- CR7. A file that already has the temporary name, left by a wrapper that was killed or by anything else, is removed, and the new file is created in its place: the old one is never opened, emptied, written or used. A symbolic link, a file with another name and a named pipe at that name meet the same (124, NF3). (Text of 124: everything behind “by anything else”.)
```

**(f) 123 CE5** (line 267). Old:

```text
- CE5. A failure of step 2, 3 or 4 of CR1 gives `LogFileError::Replace { path, source }` with the first error: the error of the system, or the error of CR2 for a read that gave too few bytes. The file that has the name of the log is then `F(k − 1)`, untouched. The file with the temporary name is removed when this call created or emptied it; if that removal fails too, it stays behind, and the error is still the first one. Whatever else had the temporary name, such as a folder, is left as it was.
```

New:

```text
- CE5. A failure of step 2, 3 or 4 of CR1 gives `LogFileError::Replace { path, source }` with the first error: the error of the system, the error of CR2 for a read that gave too few bytes, or the error of 124 NF4 for a folder at the temporary name. The file that has the name of the log is then `F(k − 1)`, untouched. The file with the temporary name is removed when this call created it; if that removal fails too, it stays behind, and the error is still the first one. A folder that had the temporary name is left as it was, with what is in it; anything else that had the name was removed in step 2 and stays removed (124, NF3, NF6). (Text of 124: the third source of the first sentence, and the last two sentences.)
```

**(g) 123 CL9** (line 584). Old:

```text
- CL9. The temporary name is opened as 121 G1 opens it: a symbolic link that somebody put at that name in the attempt folder is followed. That folder is in the data root and belongs to the user of the daemon, and a step that runs as that user can write there without the wrapper.
```

New:

```text
- CL9. Ended by 124-wrapper-links. The temporary name is never opened when something has it: a symbolic link, a file with another name or a named pipe that somebody put at that name in the attempt folder is removed as a name, and the new file is one that the call creates itself (124, NF1 to NF5). What stays a limit is in section 12 of that specification: the folders above the name, and a process that gives a name to something else after the wrapper has created its file. (Text of 124: the whole item.)
```

**(h) 123 CY3** (line 314). Old:

```text
- CY3. `LogFile` never truncates a file that has the name of a log, never writes into one anywhere but at its end, and never moves the place of writing of a handle. The one truncation is the file with the temporary name (CR1, step 2). It calls no `sync_all`, `sync_data` and no flush to disk.
```

New:

```text
- CY3. `LogFile` never truncates a file that has the name of a log, never writes into one anywhere but at its end, and never moves the place of writing of a handle. It truncates no file at all: the file with the temporary name is always a new one (124, NF1). It calls no `sync_all`, `sync_data` and no flush to disk. (Text of 124: the second sentence.)
```

**(i) 120, the pointer paragraph.** A new paragraph directly under the paragraph that begins `Design iteration 2.` (line 3), with an empty line before and after it:

```text
Task 124-wrapper-links changed how the step result is written: by a function of the wrapper itself, which does what `pero_platform::write_atomic` does and opens its temporary file as a new file, so that nothing is written through a link in the attempt folder. Changed: the first sentence of E5. The old and the new text stand in section 7.1 of `tasks/124-wrapper-links/spec.md`, and section 7.2 of that specification lists what else of this file the change touches. This file holds the new text, and it holds from the merge of 124.
```

**(j) 120 E5** (line 270). Old:

```text
- E5. The result is written once, with `pero_platform::write_atomic`, after the shell is collected. `run_wrapper` returns `Ok(())` exactly when it is written (020 W6).
```

New:

```text
- E5. The result is written once, through a temporary file and a rename, after the shell is collected: by a function of the wrapper itself, which does what `pero_platform::write_atomic` does and opens the temporary file as 124 NF1 to NF5 say (124, NS1 to NS5). `run_wrapper` returns `Ok(())` exactly when it is written (020 W6). (Text of 124: the first sentence, which named the function of the platform crate.)
```

The files `test-cases.md` of 120, 121 and 123 are not edited.

### 7.2 Other texts that this task touches

These are not edited. The table says for each what holds now.

| Text | With this task |
| --- | --- |
| 121 D7 and A6: “created through a temporary name and one rename … a file that already has that name is replaced and never cut short” | Hold. The temporary file is now always a new one (NF1) |
| 121 G2 | Holds (NG3, NK2) |
| 121 G3: “the error of the system” | Holds, with one addition: for a folder at the temporary name the source is the error of NF4, which the code makes. “The temporary file is removed when it had been created” holds (NF6) |
| 121 G9, and the note of its section 10 for 230: a wrapper that died leaves the temporary file behind | Hold. The next call for the same name removes it and creates its own (NF3) |
| 121 J1 | Holds (NG5). The text behind the path is the `Display` text of the source, which for a folder at the temporary name is the text of NF4 |
| 121 Y5, 123 CY2 | Hold: `LogFile` uses what they list, and the opener uses `std::fs` and `std::io` |
| 121 Y7 | Holds: files are still opened through `std`, which opens them so that a started program does not inherit them |
| 123 CD8: “the name that 121 G1 already uses” | Holds: the name is the same, and it is opened by NF1 |
| 123 CE6, CE7, CS1, CS2, CS6, CW2 | Hold (NG2, NG5) |
| 123 CV6 and CL4: a wrapper that is killed during a drop leaves the temporary file | Hold (NF3 for the next call) |
| 123, section 9.2: “the system refuses to open a folder for writing, on both systems with the kind `IsADirectory`” | The kind is the same and is now made by the code (NF4): the system is no longer asked to open the folder. The folder stays as before |
| 123 X4, the line of the daemon's log: “Is a directory (os error 21)” | The words between the path and the semicolon are now the text of NF4 (section 6). The rest of the example holds |
| 123 CU1 | The two provoked failures still give `IsADirectory` on both systems: the one at the temporary name by NF4, the one at the name of the log from the system (section 9.4) |
| 123 test cases, checks 51 and 52: “the temporary file is created or emptied”, “removed when this call created or emptied it” | They were checks of the code of 123. The review cases of this task check the file as it is now |
| 123 code review 1, F1 | Closed by this task. Its F5, that the frozen case 12 cannot tell an emptied temporary file from one that was written over, is met in substance by cases 1, 9 and 20 here: a handle that was opened on the leftover reads its old bytes, so the leftover was neither emptied nor written |
| 120, section 4.7, and 020 W5 and R3: “written with `pero_platform::write_atomic`” | Replaced in their letter by NS1: the wrapper's own function, with the steps, the temporary name and the errors of `write_atomic`. 020 R3 holds for the files that the daemon writes |
| 120, section 4.5, the table of exits | Unchanged (NS2) |
| 014 AW1 to AW11 | Unchanged: `write_atomic` is not touched, and the wrapper no longer calls it. NS1 keeps AW1, AW2, AW3, AW5 to AW10 for the result; in the place of AW4 (“a temporary file … left by an earlier, interrupted write is overwritten”) stands NF3: it is removed |
| 113 PK5: “The daemon and the wrapper replace files by a rename and create and remove what 110 and 121 say” | Holds. The wrapper also removes what has one of its temporary names (NF3), which 113 PL3 and PW4 treat as the wrapper's own |
| 112 FI3 | Holds: the temporary name is never a log |

### 7.3 Code

- A private function, the opener (NF1 to NF5, NF7), in `logfile.rs` or in a module of its own.
- `crates/pero-wrapper/src/logfile.rs`: the two calls of `open_temporary` become calls of the opener; `open_temporary` goes; the documentation comments that speak of emptying are reworded.
- `crates/pero-wrapper/src/command.rs`: the function `write` calls the result writer in the place of `write_atomic`; the result writer (NS1) stands there or next to the opener.
- `crates/pero-wrapper/src/lib.rs`: the `mod` line of a new module, if there is one, and the paragraph of NY9.
- Not changed: the files of NY6.

## 8. Process safety

Section 6 of the 120 specification (X1 to X11), section 7 of the 121 specification (XL1 to XL11), section 6 of the 122 specification (XG1 to XG11) and section 8 of the 123 specification (XC1 to XC10) bind every session of this task as they stand: the acceptance test author, the developer, the code reviewer, the integration tester, and anyone who experiments with the code. A breach is a P0 finding. What this task adds or restates:

- XN1. **This task signals nothing and touches nothing that signals** (NY6). No test of this task sends a signal, calls `pero_platform::send_signal`, or runs `kill`, `pkill` or `killall`, and no command of a test step contains them. No test of this task sets a timeout, makes a stop request or calls `Stopper::request_stop` or `request_stop`.
- XN2. **Tests without a `pero` process.** The tests of `LogFile` over links start no `pero` process and hold no sender. As acceptance tests they are a target of their own, `wrapper_links_pure`, which never names `Launcher`, `launcher`, `Sandbox::start_daemon` or `pero_exe`. The one process that this target starts is the command `mkfifo` of case 6, which ends at once (XN7).
- XN3. **Unfinished code** (120 X7 with the widenings of 121 XL2, 122 XG6 and 123 XC3). On a tree with a mutant, a changed condition or code that its developer has not finished, exactly these four commands may be run:

  ```
  cargo test -p pero-wrapper --lib -- --skip real::
  cargo test -p pero-acceptance --test wrapper_logs_pure
  cargo test -p pero-acceptance --test wrapper_log_cap_pure
  cargo test -p pero-acceptance --test wrapper_links_pure
  ```

  The fourth is the widening of this task, for the reason of 121 XL2: the target starts nothing of the tree and builds no `pero` binary, so nothing of the tree runs in it but `LogFile`. Everything else waits until the four are green: `real::`, the target `wrapper_links`, every other acceptance target, `cargo test --workspace` and `scripts/check.sh`. The developer of this task changes `command.rs`, which stands next to the stop sequence, so this order holds for the whole of the development.
- XN4. **Everything a test starts ends by itself, at once** (120 X5). The five commands of this task have no `sleep`, no gate and no wait: two of them are one or two calls of `echo`, and three make two links and then run a loop of 2 000 rounds that only prints. None leaves a process behind.
- XN5. **No write into a pipe that nobody reads can block** (121 XL3). The most that a command of this task writes to one stream is 20 000 bytes, to standard output; an empty pipe takes 65 536.
- XN6. **No wrapper of this task waits on the clock** (123 XC6): no case sets a timeout or stops a step, and no command leaves a process on a pipe. So every wrapper ends when its command has ended, also on a clock that stands and when its test has failed.
- XN7. **A named pipe only where nothing can wait.** No test puts a named pipe, a socket or a device into the attempt folder of a real wrapper. A wrapper whose code opens a named pipe by mistake would wait in that open for ever, and nothing ends a wrapper that hangs (120 K-L13). Two tests use a named pipe, and both run the code inside the test process: case 6, `LogFile::create` in the target `wrapper_links_pure`, and case 41, the unit test of the opener and of the result writer. Each makes the pipe with the command `mkfifo`, the way of the target `platform_open`; the command ends at once and is the one process that these tests start. Each holds the pipe open itself, for reading and writing, from before the code runs until the test ends: an open of a named pipe that has a reader and a writer returns at once (measured on both systems, section 9.4), so no fault of the code can wait in an open. In each the code under test is given at most 100 bytes to write, which an empty pipe takes without a reader, and the test never reads from the pipe. No test puts a named pipe at the temporary name in front of a drop: a faulty drop would write a whole version of the log into it. A session that seeds a fault into the opener keeps to XN3.
- XN8. **A test looks before it reads.** Where a case expects a regular file at a name, the test first asks `std::fs::symlink_metadata` and fails when the name holds anything else, and only then reads. So a product that left a link, a pipe or a folder at a name fails the case and is not read through.
- XN9. **Every link of a test leads into a folder of the test.** A link that a test or a test command makes leads to a path inside the temporary folder or the sandbox of that test, never to a real path, and the target of a dangling link is a name in such a folder. The test takes a picture of that folder at its start and compares it at its end (`test-cases.md`). No test needs root or a second user, and none changes the mode of a folder.
- XN10. **Leftovers** (120 X9, 123 XC7). After the tests the session looks with `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-`, `pgrep -fl wrapper_links` and, for every other wrapper target it ran, the looks of 123 XC7; and for every wrapper that the first look finds with `pgrep -P <id of that wrapper>`. A process that is left is a finding: its id and its command line are written to `notes.md` or to the integration report, it is not signalled, and no run is repeated before the cause is found.
- XN11. **A session never interrupts a running test binary** of a wrapper target (122 XG7), and **output of test runs goes to files** (121 XL8).
- XN12. **Prototypes are pure** (121 XL10): a prototype of the opener is a function over files under `target/`; it starts no `pero wrapper` and sends no signal.
- XN13. **Files of a test.** Every case keeps less than 1 MiB in its folder at any moment.

## 9. How it is tested

### 9.1 Without a process

Most statements are about `LogFile` and are tested without a process, in a temporary folder: the target `tests/acceptance/tests/wrapper_links_pure/`. A test makes two folders in its temporary folder, `attempt` and `outside`. It puts into `outside` what a link is to lead to, stages an entry at a name in `attempt`, lets `LogFile` work, and then compares `outside` with the picture that it took at its start: every name, its kind, the bytes of every file and its number of names. So each case shows that nothing outside the attempt folder was written, and what a dangling link leads to is a name in `outside` that must still be free. One case, with a named pipe at the temporary name, runs the command `mkfifo` (XN7); nothing else is started.

The entries of a log and the numbers of a drop are those of the example X1 of 123, which its frozen cases 6 and 13 already use: 65 entries of 1 000 bytes, and a 66th that causes the first drop.

### 9.2 With a real wrapper

The result writer is private and has no public door but the wrapper process, so the result is tested with a real wrapper: the target `tests/acceptance/tests/wrapper_links/`. It starts the wrapper only through `pero_acceptance::launcher` and waits only with `pero_acceptance::wait_wrapper` (120 X10).

Two kinds of cases. In the first the test stages entries in the attempt folder before it starts the step: links that lie still. In the second the command of the step makes the links itself, with `ln`, while it runs: this is the case that finding F1 names, a step that prepares a name for its own log and its own result. The log is created before the command starts (121 G6), so a link that the command puts at the temporary name of the log is met by the first drop; the command then writes 2 000 lines, 20 000 bytes, which at the smallest cap cause exactly one drop. The link at the temporary name of the result is met when the result is written, after the command has ended. The command checks itself that its links could be made and that the one for the result is still there when it ends, and leaves with a code of its own if not.

In these cases the test waits for the end of the wrapper process first and looks at the files afterwards. It does not wait for the result file by its name: in some cases the test itself has put a link at that name.

### 9.3 What no test stages

- **The second creation that fails, and a removal that fails for another reason than a folder** (NF5). The first needs a second process that wins a race; the second needs a folder that may not be written, which root ignores, or a flag that only one system has. Both are read (case 50).
- **A write to the temporary file that fails** (NS1, step 3), as in 121 and 123: read (case 52).
- **A named pipe with a real wrapper, and a named pipe at the temporary name in front of a drop** (XN7). A named pipe at a temporary name is staged where nothing can wait: at the creation of a log (case 6) and for the opener and the result writer (case 41).
- **A socket or a device at a temporary name, and a named pipe, a socket or a device at a final name.** The opener asks nothing about what has the name (NY4), so it cannot treat them otherwise than the kinds that are staged, and a rename does not open what it replaces; the measurement of 9.4 covers the pipe and the socket at both names. Read (cases 50 and 53).

### 9.4 Both systems, and what was measured

`scripts/check.sh` runs on macOS locally and on Linux in the pull request check. No case can run on one system only, and no case expects different things of the two.

A throwaway program, `target/design1-124/proto.rs`, asked both systems what the calls of this design do. It ran on macOS (Darwin 27.3.0, arm64, APFS) and, as an ordinary user in a container of `ubuntu:26.04` on Linux 7.0.12 (aarch64), on ext4, on tmpfs and on overlayfs. The four runs agree in everything but the two points marked. `notes.md` has the tables.

| Call | What has the name | Answer on both systems |
| --- | --- | --- |
| *Create new* | Nothing | A new regular file, empty, one name |
| *Create new* | A regular file; a symbolic link to a file, to a folder, to nothing; a file with another name; a folder; a named pipe; a socket | `AlreadyExists` at once, also for the named pipe. Nothing is opened, changed or created |
| `remove_file` | Each of those but the folder | The name is gone. What a link led to, and the other name of a file, are as they were |
| `remove_file` | A folder | Refused. **Linux:** `IsADirectory` (error 21). **macOS:** `PermissionDenied` (error 1). The folder stays |
| `rename` of a new file onto the name | Each of those but the folder | The name is the new file. What a link led to, and the other name of a file, are as they were |
| `rename` onto the name | A folder | `IsADirectory` (error 21) on both. The folder stays |
| The merged open of the log, read and write with “create or empty” | A symbolic link to a file; a dangling one; a file with another name | The file behind the link is emptied and written; a file is created where the dangling link leads; the file with another name is emptied and written |
| `File::create`, the open of `write_atomic` | The same three | The same |
| `File::create` | A named pipe | **Waits**, with no answer in two seconds, on both |
| `File::create` | A named pipe that the caller holds open for reading and writing | Returns at once (XN7) |
| The opener of this design | Each of the nine | As section 3 says: a new file for all but the folder; for the folder `IsADirectory`, and the folder keeps its file |

The second point that differs is in a path that this design does not take: opening a socket for writing gives error 6 on Linux and error 102 on macOS.

The commands of the test steps use `echo`, `printf` with `%04d`, `ln`, `ln -s`, `[ -L … ]`, `[ -f … ]`, `while`, `$(( ))` and `exit`, from `/usr/bin:/bin`. The three commands PLANT were run without a wrapper under `/bin/sh` and `/bin/dash` of macOS and under `/bin/sh` of Ubuntu, which is `dash`: 20 000 bytes on standard output, none on standard error, code 0, and code 7 when the names were taken.

### 9.5 The frozen tests: no line changes

**This task changes no line of a frozen test and no line of the harness.** No frozen file is named here as one that must change. What follows is every frozen assertion that touches a temporary name or the kind of an error for one, read at main 6f11752, with the reason why it holds as it stands. The decision for this is ND8.

| File under `tests/acceptance/tests/` | Lines | What it asserts | Why it holds |
| --- | --- | --- | --- |
| `wrapper_logs_pure/file.rs`, case 040 | 122 to 131 | A file of 100 bytes at the temporary name; `create` is `Ok`; the log is the header; nothing has the temporary name | NF3: the file is removed and a new one created |
| The same, case 041, and `wrapper_log_cap_pure/creation.rs`, case 4 | 134 to 155; 75 to 97 | A folder that does not exist: `Create` with the kind `NotFound`; nothing is created | NF5, first point: the first creation gives `NotFound` |
| `wrapper_logs_pure/file.rs`, case 042 | 158 to 171 | A path without a file name: `InvalidInput` | Refused in front of the opener (NG1) |
| The same, cases 039 and 043 | 108 to 119; 174 to 190 | A file at the name of the log is replaced and a handle on it reads its old bytes; a folder there gives `Create`, stays, and nothing has the temporary name | NG3, NF6: the rename and the removal are as before |
| `wrapper_log_cap_pure/replacement.rs`, case 12 | 182 to 202 | A file of 100 bytes at the temporary name in front of a drop; all `Ok`; the file is the 32 071 bytes of case 6; the folder holds only the log | NF3 |
| `wrapper_log_cap_pure/failures.rs`, case 13 | 40 to 99 | A folder at the temporary name: `Replace` with the path and, **line 61, a source of the kind `IsADirectory`**; the message; the log untouched; the folder still there and empty (lines 71, 72, 80 to 82, 97, 98); `Append` for later calls | NF4 gives that kind on both systems and leaves the folder; NG2; 123 CE6 |
| The same, case 14 | 102 to 133 | A folder at the name of the log: `Replace` with the kind `IsADirectory` (line 117), which is the error of the rename; nothing has the temporary name; the moved file is untouched | NG3, NF6: unchanged code path, and the kind is the system's on both (9.4) |
| `wrapper_log_cap/given_up.rs`, case 31 | 58, 102 to 111 | A folder that the test makes at the temporary name during the run: the drop fails, the result says `write_failed`, the folder is still there and empty, the attempt folder holds three names | NF4, NG2, NG5. The case asserts no kind |
| `wrapper_logs/stop.rs`, case 066 | 107, 124 | A wrapper that was ended before it could listen created no log and no temporary file | The order of 121 G6 is unchanged |
| `wrapper_logs/failures.rs`, case 071, and `wrapper_log_cap/uncapped.rs`, case 35 | 43 to 70; 69 to 94 | A log in a folder that does not exist: `not_started` with a text that begins `cannot create the log file ` + the path + `: ` and goes on | NG5, NF5: the source is the error of the system, `NotFound` |
| `wrapper_logs/failures.rs`, case 072 | 73 to 95 | A file at the name of the log is replaced; a handle on it reads its old bytes | NG3 |
| Every case of `wrapper_run`, `wrapper_logs`, `wrapper_grace_group` and `wrapper_log_cap` that reads a result or lists the attempt folder | — | The result file exists, parses, and the folder holds the log and the result and nothing else | NS4: the same file under the same name, and no temporary name is left |
| `platform/atomic_write.rs`, cases 61 to 72 and 84 of 014 | — | `write_atomic` | Not touched: the function is unchanged |

Three frozen texts describe the old way in words and assert nothing by them: the name of the test of case 040 (`…_is_taken_over`, `file.rs` line 122), the name of the test of case 12 (`…_is_used_and_gone`, `replacement.rs` line 182), and the comment at the head of `wrapper_log_cap_pure/failures.rs` (lines 4 to 7: “which the system refuses to open for writing”). A name and a comment are no assertion, and a frozen file is not opened for one. They stay. If the acceptance test author opens these files for another reason, the three can be reworded then.

Not run: the frozen targets against a build of this design, because the design writes no product code. The table rests on reading every assertion named and on the measurement of 9.4 (unverified NU1).

The new tests are new files only: the two targets `tests/acceptance/tests/wrapper_links_pure/**` and `tests/acceptance/tests/wrapper_links/**`, each with its own `main.rs` and its own `support.rs`; they include nothing of another target. `tests/acceptance/Cargo.toml` needs no change: `pero-wrapper`, `pero-contracts`, `pero-platform`, `tempfile` and Tokio are there.

## 10. Files, dependencies and size

The task owns the crate `pero-wrapper` and may touch:

- `crates/pero-wrapper/src/logfile.rs`, `command.rs` and `lib.rs`, within section 7.3; one new private module under `crates/pero-wrapper/src/` for the opener, if the developer wants one; and `crates/pero-wrapper/src/tests/**`. The unit tests of 120 to 123 stay, as they are or adapted to a private function that changed; none is removed.
- `tasks/120-wrapper-run/spec.md`, `tasks/121-wrapper-logs/spec.md` and `tasks/123-wrapper-log-cap/spec.md`, for the amendments of section 7.1 and nothing else.
- `tasks/124-wrapper-links/**`, and the section `## 124-wrapper-links` of `docs/open-questions.md`.
- The acceptance test author only: the two new folders of 9.5.

It does not touch the files of NY6, `crates/pero-wrapper/Cargo.toml`, any other crate, the contracts, the platform crate, the harness under `tests/acceptance/src/`, any existing test target, any manifest or `Cargo.lock`. The engine stub in `crates/pero/src/engine.rs` needs no change.

Dependencies: none is added and no feature is turned on. The crate keeps `pero-platform`, of which the result writer uses the error type `AtomicWriteError` alone.

Size: about 90 changed lines of product code (the opener about 35, the result writer about 35, the two calls in `logfile.rs` and the documentation); about 300 lines of unit tests; about 1 000 lines of acceptance tests in the two targets, of which about 400 are the two `support.rs`. One pull request that a reviewer reads in one session.

**Split: none.**

## 11. Notes for other tasks

The main session passes these on. This task waits for none of them.

- **A proposed platform task: `029-platform-write-atomic-new-file`** (crate `pero-platform`; depends on 014; runs after 018 and 028, or before them if the main session ranks it so; 116 may want it). `write_atomic` opens its temporary name with `File::create`. Measured on both systems (9.4): a symbolic link at that name is followed, so the file behind it is emptied and written; a dangling one creates a file where it leads; a file with another name is emptied and written; and **a named pipe at that name makes the call wait for ever**. The callers are the state store (every state file of the daemon, on the daemon's one thread), the stub store of the crate `pero`, and the test clock of the harness. The proposal is the rule of this task, NF1 to NF5: *create new*; what has the name and is no folder is removed and never opened; a folder fails the call. It needs no `unsafe` and no `cfg(target_os)`. It changes the letter of 014 AW4 and AW9 (“overwritten”), and by reading it changes no frozen line of `platform/atomic_write.rs`: cases 67 to 71 match on the variant and assert no kind. **This task can be built without it and does not wait for it.** When it is merged, the result writer of the wrapper can become a call of `write_atomic` again, with no change of behaviour: a small follow-up, or nothing.
- **116-state-links.** The wrapper's side of the rule is this task: of the names in a step folder, the wrapper never writes through the two temporary names and the two final names of an attempt. Three things are left for 116. First, the daemon's own writes into the step folder (`state.json` and its temporary name) go through `write_atomic` and have the faults of the note above; a step can plant an entry there as easily as at the names of the wrapper. Second, reading: a process that can write into the step folder can give the name of the result or of the log to a link after the wrapper has written (limit NM2), and what the daemon reads then is 116's rule. Third, the folders above the names (limit NM1).
- **125-wrapper-workdir-links.** Nothing of this task is in its way. It changes `shell.rs` or `document.rs`, which this task does not touch.
- **200 to 203, run engine.** No call changes. A result that cannot be written is, as before, a wrapper that ends with the code 1 and leaves no result file; a folder at the temporary name of the result still leads there. A symbolic link to a folder at that name no longer does, and a named pipe there no longer makes the wrapper wait for ever. `Exit::NotStarted` with a text that begins `cannot create the log file` can now end with “a folder has the temporary name …”.
- **212, recovery; 113 and 230, cleanup.** Unchanged: a killed wrapper leaves at most its temporary files, under the same two names as before, and the next wrapper for the same attempt removes them.
- **232 and 302, what the operator reads.** The attempt folder belongs to the daemon and the wrapper. An entry that anybody puts at `.attempt-<n>.log.tmp` or `.attempt-<n>.result.json.tmp` is removed without a word (limit NM3).
- **A possible task, only if the person wants it:** the handle of a log opened for appending, so that a log which somebody cut short gets its next entry at its end and not behind a hole (123 code review 2, a remark and no finding; limit NM6). One word in the opener for the log, one statement and one test. It is not needed for the first version.
- **Still open from 123, P3, not taken here because they are not about links:** F6 of code review 1 (`"log_cap": null` reads as an absent cap; a word in 123 CK5), and N1 and N2 of code review 2 (two unit tests of the copy of a drop).

## 12. Known limits

- NM1. **The folders above the names.** The system resolves the path of the attempt folder. When that folder, or a folder above it, is a symbolic link, the wrapper creates its files where the link leads. The daemon names the two paths; keeping links out of those places is 116, and the walk is 028.
- NM2. **A process that can write into the attempt folder can give a name to something else after the wrapper has created its file.** That is the step itself, which runs as the user of the daemon. Between the creation of a temporary file and its rename it can put a link at the temporary name; the rename then moves the link, and the final name is a link that the process chose. And at any later moment it can replace the log or the result. In both cases the wrapper has written no byte through a link: it writes through its handle, into its own file (NG4), and a later drop replaces a link at the name of the log (NG3). But whoever reads the name is led elsewhere, which is a matter of the reader (116). Such a process can also make a creation fail, by a folder at the name or by winning the race of NF5; the step then does not start, its log is given up, or its result is not written. It could do each of these before this task (case 31 of 123).
- NM3. **What had a temporary name is removed without a trace**: no log line, and no look at what it was (ND9).
- NM4. **A leftover stays until the next call for the same name or the cleanup**, as before (123 CV6, CL4).
- NM5. **A second name for the wrapper's own file.** Whoever hard-links the log of a running attempt sees every entry under both names, and after a drop the second name keeps the replaced file. Nothing is written through a name here.
- NM6. **The log handle is not opened for appending** (section 1, out of scope).
- NM7. **`pero_platform::write_atomic` is unchanged**, so every other writer of the workspace still follows a link at its temporary name and waits on a named pipe there (section 11).
- NM8. **File systems.** The measurement covers APFS, ext4, tmpfs and overlayfs. The data root is on a file system on which a creation that must be new is refused when the name is taken, and a rename replaces an entry in one step (123 CL11).
- NM9. The limits of 120 to 123 hold as they are.

## 13. Assumptions

Recorded in `docs/open-questions.md` under `## 124-wrapper-links`. None of them has to be answered before development. Two carry a question for the person: NA2 and NA4.

- NA1. The concept says that the daemon writes only into the data root and that writes go through a temporary file and a rename; it does not say what the wrapper owes against a link that its own user puts into the data root. Assumed: the wrapper writes only into files that it created itself in the same call, and never through a name that something else has (ND1).
- NA2. **For the person.** What has a temporary name and is no folder is removed, as a name, and never looked at; the wrapper does not fail because of it (ND2).
- NA3. A folder at a temporary name fails the call and stays, with a source of the kind `IsADirectory` that the code makes, so that both systems answer alike and no frozen line changes (ND4, ND8).
- NA4. **For the person, and for the main session.** The wrapper writes the step result with a function of its own and no longer with `pero_platform::write_atomic` (ND5). The platform task of section 11 would give `write_atomic` the same rule for every caller.
- NA5. The wrapper logs nothing when it removes what had a temporary name (ND9).
- NA6. The folders above the names are not this task's (limit NM1), and neither is what a reader does with a name that was given to a link (limit NM2).
- NA7. The remark of code review 2 of 123 on the mode of the log handle is not taken (limit NM6).
- NA8. Three statements of 123, one of 121 and one of 120 are reworded in place, and three pointer paragraphs are added (section 7.1); the specification of 020 is not edited, because 120 restated its statements on the result.

## 14. Unverified

- NU1. **No code of the product was written or run**, and no frozen target was run against the design. That no frozen line changes (9.5) rests on reading each assertion and on the measurement of 9.4. The developer's first run of `wrapper_logs_pure` and `wrapper_log_cap_pure` settles it: both are among the four commands of XN3.
- NU2. **No wrapper was started.** The cases of the target `wrapper_links` were not run. Their numbers, the 45 273 bytes of the log of the commands PLANT and the place of its one drop, come from a model of sizes that reproduces the example X1 of 123 (`notes.md`).
- NU3. **The paths of NF5 that no test stages** (9.3): read from `open(2)`, `unlink(2)` and the measurement, not provoked.
- NU4. **Linux on other processors and other file systems.** The container ran on aarch64; the runner of the pull request check is another machine. The calls are `std` and the same there. No network file system was tried (limit NM8).
- NU5. **A wrapper as root.** Everything was measured as an ordinary user, and nothing may be run as root on the machine of the loop. Two differences are known from reading. A folder that may not be written does not stop a creation by root; nothing of this design rests on that. And the manual of `unlink` on macOS refuses the removal of a folder to every user but the super-user, without saying what the super-user gets: on a file system that allowed it, a wrapper that runs as root could remove an empty folder that has one of its temporary names, where NF4 says that the folder stays. On Linux `unlink` removes no folder for any user. The frozen cases and the cases of this task run as an ordinary user.
