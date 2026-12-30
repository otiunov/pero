Verdict: approved

# 124-wrapper-links: design review 1

Reviewed at `aa74d0b` (on main `6f11752`; main is `a3b1d79` now, which adds 230 in `pero-ops` and changes nothing of the wrapper, of the platform crate, of their frozen tests or of the specifications of 120 to 123): `spec.md`, `test-cases.md`, `notes.md` and the section `## 124-wrapper-links` of `docs/open-questions.md`. Read against `docs/concept.md` (“Layout on disk and configuration”, “State files”, “Process tracking”, “Logs”), `CLAUDE.md`, the specifications of 014, 020, 110, 112, 113, 120, 121, 122 and 123, the merged code under `crates/pero-wrapper/src/` and `crates/pero-platform/src/fs.rs`, and the frozen targets `wrapper_*` and `platform/atomic_write.rs`.

No finding of the levels P0, P1 or P2. Seven P3 findings for the backlog (section 2). Section 3 holds the rulings on NA2, NA4 and the proposed task 029.

The design closes finding F1 of code review 1 of 123 for every write of the wrapper, and “no frozen line changes” is now measured and not only read: the frozen targets of 120 to 123 are green against a probe of the design, on macOS and on Linux (section 4).

## 1. The eight questions

### 1.1 Is the finding closed for every write, and is the list complete?

**The list is complete.** Every file under `crates/pero-wrapper/src/` outside `tests/` was read and searched. What touches the file system: `logfile.rs` (`open_temporary`, called at lines 106 and 280; `rename` at 111 and 286; `remove_file` at 115 and 291; everything else through a handle), `command.rs` (`write_atomic` at line 260; `LogFile::create` at line 77, for a listener that cannot be installed, and `LogFile::with_cap` at line 94, which are the same creation), `shell.rs` (the working directory, pipes and `/dev/null` through `std`), `launcher.rs` (a pipe and `/dev/null`). Of `pero-platform` the wrapper calls nothing else that writes. The table of section 1 of the specification is right: three opens, all of a temporary name. The searches of case 66 give on the committed tree what the case says.

**The finding is closed.** My own prototype (`std` only, a hook between every two calls of the opener so that a swap lands at an exact moment) ran on macOS (APFS) and in a container on Linux (ext4, tmpfs, overlayfs). The four runs agree except for the one error number that the design names.

| What has the temporary name | The opener of the design |
| --- | --- |
| Nothing | A new file: regular, empty, one name, mode 0o644 under the mask 022 |
| A file; a file with the mode 0o444; a link to a file, to a folder, to nothing, to itself, to `/dev/null`; a hard link; a named pipe that nobody holds open; a socket | The name is removed and a new file is created. What a link led to keeps its bytes and gets no new file; the hard-linked file keeps its bytes and has one name again; a handle opened before on the file reads its 100 old bytes; the pipe is not waited for |
| A folder, empty or not | `IsADirectory`, made by the code; the folder and its file stay |

| The entry is swapped … | For | Result on both systems |
| --- | --- | --- |
| After the first creation failed, before the removal | A link to a file, a dangling link, a hard link, a named pipe, nothing | Removed as a name, new file created, nothing outside changed |
| The same | A folder | `IsADirectory`, the folder stays |
| After the removal, before the second creation | A file, three kinds of links, a hard link, a pipe, a socket, a folder | `AlreadyExists` (17). Nothing is opened and nothing created where a link leads. No third creation |
| After a removal that failed for a folder, before the look | A file, a link, nothing | The error of the removal: `PermissionDenied` (1) on macOS, `IsADirectory` (21) on Linux. Nothing is touched |
| After the creation, before the rename | A link, a dangling link, a hard link, a folder | The bytes go through the handle into the wrapper's own file. The rename gives the final name to what was put there: limit NM2. No byte reaches the file behind the link |
| The same, and the rename fails | A link, a hard link | The removal after the failure removes the entry that was put there, as a name |
| After the creation | The new file gets the final name too, as a second name | The rename answers `Ok` and does nothing, so the temporary name stays as a second name of the result. The next call removes it. Not in the specification; harmless |
| The attempt folder itself, before the removal | A link to another folder | Finding 1 |

So after the design no sequence that I could build makes the wrapper write into, empty or create a file that it did not create itself, inside or outside the data root, as long as the folder of the names is a folder. What is left is what the specification names: the folders above the names (NM1) and a name that is given to something else after the creation (NM2).

### 1.2 The removal

No finding reaches P0. What the removal can take away that is not a leftover of the wrapper, and why none of it is new harm:

- **Through a link in the place of the attempt folder** (limit NM1) the name removed is still exactly `.` + file name + `.tmp`, but in the folder that the link leads to. Staged: the opener removed `elsewhere/.attempt-1.log.tmp` and created an empty file there. Main empties that same file and then gives it the name of the log there, so nothing is lost that main keeps. The specification does not say it: finding 1.
- **A name built from input.** No. The name is built from the path that the daemon gives (`AttemptFiles` of 110, P3: the step folder and `attempt-<n>.log` or `attempt-<n>.result.json`). No text of a workflow reaches the file name. A path that ends in `..` has no file name and is refused before the opener; a `..` inside the path is resolved by the system and lands in the folder of the log itself.
- **A hard link to a file elsewhere.** Only the name goes: the other name had 2 names and 100 bytes before and 1 name and the same 100 bytes after, on all four file systems. With the temporary name as a second name of the log itself, the log kept its file number and its bytes.
- **A pipe, a socket or a device at the name** is removed, where main moves the pipe to the name of the log and fails on the socket. Nobody's entry belongs at these two names: 110 gives a step the folder `output`, 112 never reads the name (FI3).
- **A regular file with one name that is no leftover** loses its bytes. Main empties it.
- **The live temporary file of another wrapper of the same attempt.** Yes, if two existed: finding 2. Nothing in 120 or 122 starts a second one and nothing forbids one; one writer per file is the design rule, and on main two wrappers already write into one file.

**One retry, no loop**: it cannot spin, the opener makes at most three calls and one look. It is enough: the second creation fails only when another process takes the name in between, and then failing is right.

**Remove or refuse** is ruled in section 3.

### 1.3 NA4

Ruled in section 3. The private writer keeps what `write_atomic` promises.

### 1.4 No frozen line changes

Confirmed by running, section 4. Section 9.5 of the specification was checked line by line: every file, line number and assertion it names is as it says. It leaves out one assertion that touches a temporary name, case 036 (`wrapper_logs_pure/file.rs`, line 66), which holds.

### 1.5 The ten amendments

A script of my own (`target/dr1-124/edit/check.py`) found each of the seven old texts exactly once, as a whole line, at the line that the specification names (121: 333; 123: 250, 259, 267, 314, 584; 120: 270), and each of the three anchors once (121 line 5, 123 line 5, 120 line 3) with an empty line on both sides. No new text is there yet. The counts of case 67 are right: 1, 5 and 1. No other statement of 120 to 123 speaks of emptying or following. The new texts say what the design does; two of them word the order loosely (finding 4).

### 1.6 The test cases

- **Cases 1 to 17 can be written as they stand and expect the right bytes.** I wrote all of them from `test-cases.md` alone as a scratch program over `LogFile` (22 parts). Against the probe: 22 of 22 pass, on macOS and on ext4, tmpfs and overlayfs. Against the committed code, on macOS: 1 to 6, 9 to 13, 15 and 17 fail, and 7, 8, 14 and 16 pass. That is exactly what the file says under its two tables.
- **A build that still opens a link is caught.** Main is such a build, and it fails as above. Read against other faults: a build that takes a regular leftover over fails cases 1, 9 and 20 through the held handle; one that refuses fails 1 to 6 and the frozen cases 040 and 12; one that removes a folder fails 7 and the frozen cases 13 and 31.
- **Two faults are held by fewer cases than the rest, and that is acceptable.** A build that removes first and then opens with “create or empty” passes every case of kinds A and U: no test without a second process can see the window. Command case 66 (a) and (b) and review case 50 hold it. And a build that leaves out the look of NF4, so that a folder gives the error of the system, passes everything on Linux, where the removal already answers `IsADirectory`. On macOS it fails cases 7, 14 and 42 and the frozen case 13, and every local run of the check is a macOS run.
- **`PLANT_LOG` is right.** Built as the conventions say it has 45 273 bytes, and `LogFile` gives the same bytes for the 2 000 lines with S, D or H at the temporary name from the first line on; the one drop comes with the line 1 680. The three commands PLANT, taken from the file, ran without a wrapper under `/bin/sh` and `/bin/dash` of macOS and of Ubuntu 26.04 (whose `ln` is uutils 0.10.0): code 0, 20 000 bytes, nothing on standard error, and code 7 in a second run.
- Every link of a case leads into the temporary folder or the sandbox of the test, and the picture of `outside` shows that nothing there changed. No case needs root, a second user or a folder with a changed mode; none sets a timeout or waits on the clock; a case that cannot stage its entry fails. Case 6 cannot wait, also on main: the log is opened for reading and writing, and the test holds the pipe.

### 1.7 A leftover of a killed wrapper

A rerun of the same attempt and the next drop work: cases 1, 9 and 20 (Z), which also show through a held handle that the leftover was neither emptied nor written, and the frozen cases 040 of 121 and 12 of 123, which are green against the probe.

### 1.8 Scope and size

One crate, no new dependency, nothing public changes, no contract. The probe that made every frozen target green is 74 added and 10 removed lines in `logfile.rs` and `command.rs`, without the documentation. Nothing of 125 (`shell.rs`, `document.rs` untouched) and nothing of 116. One pull request. Nothing of the second or third wave is built.

The assumptions NA1 to NA8 stand in `docs/open-questions.md` under `## 124-wrapper-links`, with the two questions for the person (NA2, NA4), and none contradicts the concept.

## 2. Findings

All P3. None blocks.

1. **P3. Limit NM1 does not say what is removed and replaced through a linked folder.** Specification NM1, NK9 and ND2 (“Removing a name in the attempt folder touches nothing outside it”); `CLAUDE.md`, “The daemon writes only into the data root”. NM1 says only that the wrapper “creates its files where the link leads”. With a link in the place of the attempt folder the wrapper also removes the entry that has a temporary name there and replaces the entries that have the two final names there (shown for the removal, section 1.2). To resolve: NM1 names all three, bounded as 113 PK5 bounds the cleanup: four names at most, and nothing that the one who made the link could not remove itself. The person should read this with NA2.
2. **P3. Two wrappers of one attempt are not mentioned.** Specification NM2 and NS1; `CLAUDE.md`, “Every state file has exactly one writer”; 014 AW10. The opener of a second wrapper removes the temporary file that the first is writing; the rename of the first then fails or gives the unfinished file of the second the final name. To resolve: one line in section 12, and a note in section 11 for 200 to 203 and 212: never start a wrapper for an attempt whose wrapper may still live.
3. **P3. No test holds the permissions of the result file.** Specification NF2 and NS4; 014 AW5. While the wrapper called `write_atomic`, the frozen case 65 of 014 held them. Now only review case 50 does (“and nothing else”): an opener with a mode of 0o600 passes every case and every search of case 66. To resolve: unit cases 40 and 43 compare the permission bits with those of a file that the test creates itself in the same folder, which needs no look at the mode mask.
4. **P3. Amendments: a loose order in four new texts, and two old texts that keep saying otherwise.** Specification 7.1 (a) to (d), 7.2. (a), (c) and (d) say “is removed first” and (b) “after it has removed what had that name”: that reads as the order “remove, then create”, which section 2 rejects; the design creates first and removes only when the name is taken. And 121 G3 (“the error of the system”) and 120, section 4.7 (line 202, “written with `pero_platform::write_atomic`”) stay as they are, with only the table of 7.2 to say that they no longer hold by their letter, while 123 CE5 gets its third source. To resolve: word the four without an order (“what had that name and was no folder is removed and never opened”), and amend the two texts or name them in the pointer paragraphs.
5. **P3. Six small statements say more than holds, or less than a reader needs.** (a) ND2: “the cleanup removes them (113 PL3)”. PL3 removes a regular file with a temporary log name; the temporary name of a result goes only with its run folder. (b) NF1: “every byte that the wrapper process writes into a file goes through a handle that a create new of this process returned”. The wrapper also writes its log lines to standard error, which is a file under launchd (concept, “Daemon supervision”); say “a file of the attempt folder”. (c) NY1: “no `.append(…)`” reads as if a call of `LogFile::append` were forbidden; case 53 has it right (“on `OpenOptions`”). (d) Section 1: “The wrapper reads no file by its name”; with the test clock it reads that file. (e) Section 9.5 leaves out case 036. (f) Section 6, the second example: “2 000 lines of output” and “the line 1 680” fit only the lines of the commands PLANT of `test-cases.md`; the example does not say how long a line is.
6. **P3. Section 11 leaves the way back to `write_atomic` open (“a small follow-up, or nothing”).** `CLAUDE.md`, “Linux and macOS only. Keep platform differences in one small module”. Two implementations of one write should not stay. To resolve: the ruling on 029 in section 3.
7. **P3. Nothing tells an operator that an entry was removed** (ND9, NA5, NM3). For the person, with NA2: one `warn` line when what was removed was no regular file would need a look in front of the removal that chooses the line and nothing else, as the look of NF4 chooses the error. The design is right without it.

## 3. Rulings

### NA2: remove or refuse

**I would choose to remove, as designed.** The person decides; the design may go on with the assumption.

- A leftover that does not stand in the way is merged and frozen behaviour: 014 AW4, 121 G1 and G9, 123 CR7 and CV6, the frozen cases 040 of 121 and 12 of 123. Refusing changes two frozen cases and turns a kill inside a write into a cleanup by hand before the attempt can run again.
- The removal is one call on one name. It takes away less than main, which empties what has the name and writes through it.
- Refusing protects nothing. Whoever can put an entry there has the rights of the daemon's user, can remove the same things directly, and can already stop the wrapper with a folder at the name.
- A middle way is as safe: remove a regular file, refuse everything else as a folder is refused. Its safety would not rest on the look, because whatever is swapped in, the removal still takes one name and opens nothing; and a planted link would show as a failed step. I do not choose it: it gives a process that can already do more one more way to fail a step, and the rule gets longer for no protection.
- Whatever the answer, it should be one answer for three places that write temporary names into the same step folder: the wrapper (this task), `write_atomic` (029) and the state store (116).
- What the person should know before answering: findings 1, 2 and 7.

### NA4: the wrapper's own result writer

**Acceptable for this task.**

- `CLAUDE.md`, “Roles and the loop”: “Work inside the crate your task owns. If you need a change elsewhere, record it as a task.” The design does both. No technical decision of `CLAUDE.md` names `write_atomic`; the design rule asks for a temporary file and a rename, and NS1 keeps both.
- NS1 keeps of 014: AW1, AW2 (the name, the same folder, nothing flushed: decision D12), AW3 (the rename replaces the entry, so a reader sees the old file or the new one), AW5 (the mode of a new file; 0o644 under the mask 022 in the prototype on both systems), AW6 to AW8 (the same variants with the same paths), AW9 to AW11. In the place of AW4 a leftover is removed and not overwritten. The frozen targets of 120 to 123, which read results in every case, are green against a probe that writes the result this way.
- 120 E5 allows it once amendment (j) is in. 020 W5 was restated by 120 (its line 208), and 020 R3 is about the files of the daemon, so 020 needs no edit.
- Waiting for a platform task would hold 124 behind 018 and 028 for a finding that is P3 by the levels of `CLAUDE.md`, or close the log names and leave the result name open. Neither is better than some 40 private lines with unit cases 43 and 44, if the way back is a task (below).

### 029-platform-write-atomic-new-file

**It should exist.**

- Measured again here, on both systems: `File::create`, the open of `write_atomic`, gets no answer on a named pipe that nobody holds open (3 seconds, then released by a reader of the prototype), and follows a link. The daemon has one thread and writes every state file through this function, also `state.json` in a step folder, where a step can write. This is hardening, as 124 is: a process with the rights of the daemon's user can stop the daemon without it.
- What it must do: (1) `write_atomic` opens its temporary name only as a new file, and neither waits nor follows. (2) What has the name meets the answer of the person to NA2, the same as in the wrapper: NF3 to NF5 unless the person says otherwise; a folder fails with `Create` and stays, as the frozen case 68 of 014 asks. (3) It also gives the opener as a public function of `pero-platform`. The opener holds the one difference between the two systems in this matter, the answer to removing a folder, and with it the wrapper's log and `write_atomic` share one implementation. (4) It rewords 014 AW4 and AW9 and 110 K4. By my reading too it changes no frozen line: cases 61 to 72 and 84 of `platform/atomic_write.rs` match on the variant and the path. (5) A case with a pipe that the test holds open, as XN7 here.
- Who waits: 124 does not. 116 does, or its design leaves the temporary names to 029 in words: the store has no other way to write, and a third private opener must not appear in `pero-state`. 300 need not wait, as it does not wait for 116; the person may rank it otherwise.
- The way back: yes, as a task and not “or nothing”. After 029 a small task of `pero-wrapper` makes `LogFile` call the platform opener and the result go through `write_atomic` again, with NY1 and 120 E5 reworded once more. P3; 300 does not wait for it.

## 4. What was run

**Process safety.** Sections 6 of 120, 7 of 121, 6 of 122, 8 of 123 and 8 of this specification were read first and kept. On the tree with the probe the commands of XN3 ran first, the three of its four whose target exists (`wrapper_links_pure` does not yet), and were green before anything else ran. No signal was sent, no test binary was interrupted, every run wrote to a file, and after the runs `pgrep` found no wrapper, no daemon and no test binary, on the Mac and in the container.

**The prototype of the calls** (`target/dr1-124/proto/proto.rs`, `std` only): macOS, Darwin 27.3.0, arm64, APFS; Linux 7.0.12 (aarch64) in `ubuntu:26.04` as the user `pero` (uid 1001), on ext4, tmpfs and overlayfs. Results in section 1.

**The probe.** The opener (NF1 to NF5) and the result writer (NS1), written into `logfile.rs` and `command.rs` of the worktree, never committed. Both files are back at their committed state (`git status` is empty), and what was built from the probe was removed with `cargo clean -p pero -p pero-wrapper -p pero-acceptance`.

| Command, against the probe | macOS | Linux |
| --- | --- | --- |
| `cargo test -p pero-wrapper --lib -- --skip real::` | 126 passed | 126 passed |
| `cargo test -p pero-acceptance --test wrapper_logs_pure` | 49 passed | 49 passed on each of overlayfs, ext4, tmpfs |
| `cargo test -p pero-acceptance --test wrapper_log_cap_pure` | 22 passed | 22 passed on each of the three |
| `cargo test -p pero-wrapper` | 137 passed | 137 passed |
| `--test wrapper_log_cap` | 7 passed | 7 passed (ext4) |
| `--test wrapper_logs` | 25 passed | 25 passed (ext4) |
| `--test wrapper_run` | 22 passed | 22 passed (overlayfs) |
| `--test wrapper_grace_group` | 5 passed | 5 passed (overlayfs) |

Among them the frozen cases that section 9.5 names: 040, 041, 043 of 121; 4, 12, 13 (line 61), 14 of 123; 31, 35 of 123; 066, 071, 072 of 121.

**Cases 1 to 17 as a scratch program** (`target/dr1-124/cases/`): against the probe on macOS and on the three Linux file systems, and against the committed code on macOS. Results in section 1.6.

**The commands PLANT without a wrapper**, the searches of case 66 on the committed tree, and the script for the amendments.

## 5. What was not run

- **Cases 20 to 28.** A real wrapper may be started only through the harness, from a test target, and that is a new file in the source tree that I could not remove again. They were read. Their expected bytes are checked as far as `LogFile` gives them (`PLANT_LOG`); that the capture hands the lines of a command to `LogFile` is held by the frozen cases of 121 and 123.
- **The unit cases 40 to 47**, which are the developer's.
- **`skeleton`, `state_logs`, `platform`, `cargo test --workspace` and `scripts/check.sh` against the probe.** None of them asserts anything about a temporary name; `skeleton` reads results that the new writer would write, as `wrapper_run` does.
- **Anything as root.** NU5 stays unverified: what a wrapper that runs as root gets on macOS when it removes a folder.
- **The failures that no test stages** (NF5, NU3) through code of the product. A second creation that fails, a folder swapped in front of the look and a removal that is refused (a leftover in a folder with the mode 0o555: `PermissionDenied`, and the leftover stays) were staged in the prototype only.
- **Linux on x86-64, and a network file system** (NU4, NM8).

## 6. Leftovers

Nothing in the source tree; the worktree is clean but for this file. No process and no container of this session is left. These cannot be removed without `rm`, which no session runs:

- `target/dr1-124/` in this worktree, 313 MiB, ignored by git: the prototype and its binary, the scratch program of the cases with its build folder `cases-target` (312 MiB), the outputs of every run (`runs/`, `linux/`, `mac/`), the scripts, a copy of the board, and `probe.diff`, the probe as a difference. No named pipe, socket or link is in it: every program removed its own work folders. `cargo clean` would remove it, and with it `target/design1-124/`, which I was told not to touch, so I did not run it.
- `target/debug/` in this worktree, 1.3 GiB: the ordinary build output of the test runs, without the three crates named above.
- Docker: on the volume `pero-linux-target-124` the folders `/dr1` and `/dr1-cases`, which hold a build **of the probe**; nobody should run the `pero` binary there. On the volume `pero-linux-ext4` the empty folder `/dr1-124`. The four containers (`pero-linux-124r-look1`, `-proto1`, `-frozen1`, `-shell1`) ran with `--rm` and a time limit and are gone.
