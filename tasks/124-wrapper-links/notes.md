# 124-wrapper-links: notes

## Design 1

Written by the designer on 2026-12-30, on the branch `task/124-wrapper-links` at main 6f11752. The design is `spec.md` and `test-cases.md`; the assumptions are in `docs/open-questions.md` under `## 124-wrapper-links`. No product code and no test was written.

### The decisions in short

1. **One way to open.** Every file that the wrapper writes is a file that the call creates itself, at a temporary name, with `OpenOptions` `read`, `write` and `create_new` (ND1, NF1). Three places use it: the creation of a log, a drop, the step result.
2. **What has the temporary name and is no folder is removed, as a name, and never opened** (ND2, NF3): a leftover of a killed wrapper, a symbolic link of any kind, a hard link, a named pipe. Then the file is created once more; a second failure is returned, with no loop (ND3, NF5).
3. **A folder at a temporary name fails the call and stays**, with an error of the kind `IsADirectory` that the code makes after one look, because Linux and macOS report the refused removal differently (ND4, NF4).
4. **The step result is written by a private function of the wrapper**, with the steps and the errors of `pero_platform::write_atomic`, which the wrapper no longer calls (ND5, NS1). The type of `WrapperError::Write` is unchanged.
5. **The final names are given by a rename only**, as before (ND7).
6. **No frozen test line changes** (ND8, section 9.5 of the specification). Nothing public changes, no dependency is added, no contract is touched.

### Frozen tests

None changes. The one line at risk was line 61 of `tests/acceptance/tests/wrapper_log_cap_pure/failures.rs` (case 13 of 123: `source.kind() == IsADirectory` for a folder at the temporary name). A design that reports the error of the system as it comes would give `AlreadyExists` there. Decision 3 keeps the kind and is as safe, so it was chosen. Section 9.5 of the specification lists every frozen assertion that touches a temporary name, with its file and lines, and why it holds.

Three frozen texts describe the old way in words and assert nothing by them: the test names `case_040_…_is_taken_over` (`wrapper_logs_pure/file.rs`, line 122) and `case_12_…_is_used_and_gone` (`wrapper_log_cap_pure/replacement.rs`, line 182), and the comment at lines 4 to 7 of `wrapper_log_cap_pure/failures.rs`. They stay; no change is asked.

### Proposed tasks

- **Platform, proposed, not needed by this task: `029-platform-write-atomic-new-file`.** `pero_platform::write_atomic` opens its temporary name with `File::create`: it follows a symbolic link there, writes into a hard-linked file, creates a file where a dangling link leads, and **waits for ever when a named pipe has that name** (measured on both systems, below). Its callers are the state store, the stub store of the crate `pero` and the test clock of the harness. The proposal is the rule of this task (NF1 to NF5) for `write_atomic`; it needs no `unsafe` and no `cfg(target_os)`. It rewords 014 AW4 and AW9. By reading, it changes no frozen line of `tests/acceptance/tests/platform/atomic_write.rs`: cases 67 to 71 match on the variant and assert no kind. The id is a suggestion; 027 and 029 looked free on the board. **124 can be built without it and does not wait for it.**
- **Contracts: none.**
- **Possible, only if the person wants it:** the handle of a log opened for appending (remark of code review 2 of 123; specification, limit NM6).
- **Still open from 123, P3, not taken:** F6 of code review 1 (`"log_cap": null`), N1 and N2 of code review 2.

### What was measured, and how

A throwaway program, `target/design1-124/proto.rs` (Rust, `std` only, no `pero` code), stages each kind of entry at a name and calls `create_new`, `remove_file`, `rename`, the two merged opens and the opener of this design. It starts no `pero` process and sends no signal; the one process it starts is `mkfifo`.

Where it ran:

| Run | System | File system | User | Output |
| --- | --- | --- | --- | --- |
| mac | Darwin 27.3.0, arm64 | APFS, below the worktree | uid 502 | `target/design1-124/mac/run1.out`, `run2.out` |
| linux, linux2 | `ubuntu:26.04` in Docker, Linux 7.0.12-linuxkit, aarch64, rustc 1.101.0 | ext4 (`/e/design1-124`), tmpfs (`/t`), overlayfs (`/tmp`) | An ordinary user, uid 1001 | `target/design1-124/linux/*.out`, `linux2/*.out` |

The containers were named `pero-linux-124-proto1`, `pero-linux-124-proto2` and `pero-linux-124-shell1`, each started with `docker run --rm` and a time limit inside; none is left.

What it showed. “Each kind” is: a regular file, a symbolic link to a file, a dangling symbolic link, a symbolic link to a folder, a hard link, a folder, a named pipe, a socket.

| Call | macOS | Linux, the three file systems alike |
| --- | --- | --- |
| `create_new` at a free name | A new file | The same |
| `create_new` at a name that holds each kind | `AlreadyExists` (17) for all, at once, also for the pipe; nothing changed, nothing created where the dangling link leads | The same |
| `remove_file` on each kind but the folder | The name is gone; the victim and its other name are untouched | The same |
| `remove_file` on a folder | `PermissionDenied` (1) | `IsADirectory` (21) |
| `rename(new file, name)` over each kind but the folder | The name is the new file; the victim is untouched | The same |
| `rename` onto a folder | `IsADirectory` (21) | The same |
| The merged open of the log (read, write, create, truncate) and 11 bytes | Link to a file: the victim is changed. Dangling link: a file is created at its target. Hard link: the victim is changed. Pipe: opened without waiting, the name stays a pipe. Folder and link to a folder: `IsADirectory`. Socket: error 102 | The same, and error 6 for the socket |
| `File::create`, the open of `write_atomic` | The same three faults, and a **named pipe waits** (no answer in 2 s) | The same |
| `File::create` on a pipe that the caller holds open for reading and writing | Returns at once | The same |
| The opener of the design, then a write and a rename | A new regular file with one name for every kind but the folder; the victim is untouched and has one name; a handle opened before on a leftover still reads its 100 bytes. Folder: `IsADirectory`, made by the code, and the folder keeps its file | The same |
| A missing folder; a file in the place of the folder | `NotFound`; `NotADirectory` | The same |
| A leftover in a folder with the mode 0o555 | `PermissionDenied` (13) from the removal; the leftover stays | The same |
| The temporary name swapped for a link after the creation | The rename moves the link; the writes of the handle do not go through it | The same |
| The attempt folder reached through a link | Followed (limit NM1) | The same |

The numbers of the test cases come from a model of the sizes, `target/design1-124/model/numbers.py`. It reproduces the example X1 of 123 (first drop at the entry 65, 32 071 bytes; second at the entry 99). For 2 000 lines of 39 bytes under the cap 65 536 it gives: the lines 0 to 1 679 fit (65 531 bytes), the line 1 680 causes the one drop, the head is the lines 0 to 419 (16 380 bytes), the note counts 32 799 bytes and 841 lines, the tail begins at the line 1 261, and the final log has 45 273 bytes. That is `PLANT_LOG` of the test cases.

The three commands PLANT of the test cases were run without a wrapper, with `env -i` and `PATH=/usr/bin:/bin`, under `/bin/sh` and `/bin/dash` of macOS and under `/bin/sh` of Ubuntu (which is `dash`): code 0, 20 000 bytes on standard output, nothing on standard error, the links as expected; a second run in the same folders ends with the code 7 and writes nothing. `ln` is `/bin/ln` on macOS and `/usr/bin/ln` on Ubuntu; `printf` and `[` are parts of the shell.

The amendments of section 7.1 were checked by a script (`target/design1-124/edit/check_amend.py`): every old text stands exactly once, as a whole line, in its file at 6f11752, no new text is there yet, and each of the three anchors of the pointer paragraphs is found once.

The source checks of case 66 were run on the tree at 6f11752; what they print there is in the case.

### What was not run

- No `cargo` command of the workspace, no `pero` process, no wrapper, no test target. The design wrote no product code, so no frozen target was run against it (specification, NU1, NU2).
- The paths of NF5 that no test stages: a second creation that fails, and a removal that fails for another reason than a folder (NU3).

### For the acceptance test author

- Two new targets, new files only: `tests/acceptance/tests/wrapper_links_pure/` (cases 1 to 17) and `tests/acceptance/tests/wrapper_links/` (cases 20 to 28), each with its own `main.rs` and `support.rs`. `tests/acceptance/Cargo.toml` and the harness need no change.
- Read section 8 of the specification first. The pure target may be run on unfinished code; the other may not.
- Look before you read (XN8): where a case expects a plain file, ask `symlink_metadata` first. On main several names are links or a pipe after the action, and a read would go through them.
- In cases 20 to 28 wait for the end of the wrapper before any look, and never wait for the result file by its name.
- Case 6 is the one case with a named pipe: `mkfifo`, then open it yourself for reading and writing and keep the handle to the end of the test; never read from it.
- The reference of 123 is not needed: the expected bytes are fixed (`BEFORE`, `AFTER`, the file of case 7 of 123, `HELLO_LOG`, `PLANT_LOG`). A test may still build them with `encode_line` and the encoders of the contracts, as the conventions say.
- On main most cases fail, and that is their purpose; `test-cases.md` says under each table which fail there and which are guards. The pure target can be run on main to see it. The target with a real wrapper must not be run before the developer's pure commands are green (XN3).

### For the developer

- The order of XN3 holds for the whole of the development: the four pure commands first.
- `open_temporary` in `logfile.rs` goes; the opener takes its place at the two calls. The result writer replaces the one call of `write_atomic` in `command.rs`; `AtomicWriteError` stays imported for the type.
- The unit tests of 121 and 123 that stage a leftover or a folder at the temporary name keep their expectations.
- The ten amendments of section 7.1 are part of the pull request; `target/design1-124/edit/check_amend.py` shows how the old texts were found.

### Leftovers

Nothing in the source tree. These cannot be removed without `rm`, which no session runs:

- `target/design1-124/` in this worktree: the prototype, its binary and build log, its outputs, the model, the scripts, a copy of the board line. Among them are the work folders `target/design1-124/mac/work-32732/` and `target/design1-124/mac/work-36502/`, which hold staged entries of every kind, **named pipes and sockets included**, and `target/design1-124/shell/run-*`, which hold symbolic and hard links into their own folders. `target/` is ignored by git.
- Docker: the build volume `pero-linux-target-124`, which the runs created, and the empty folder `/e/design1-124` on the volume `pero-linux-ext4` (the prototype removed its own work folder there). No container and no image was left or changed.

No process of this session is left: `pgrep -fl design1-124` and `docker ps` showed nothing at the end.
