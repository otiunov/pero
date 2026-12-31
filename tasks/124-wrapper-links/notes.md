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

## Acceptance tests

Written by the acceptance test author on 2026-12-30, step 2a, from `spec.md` and `test-cases.md` as design review 1 approved them, without reading the code of `pero-wrapper`. The branch was first updated with main `a3b1d79` (the merge of 230; no conflict).

### Files

All new. No file under `tests/acceptance/` that exists on main is changed: no frozen test, no line of the harness, and not `tests/acceptance/Cargo.toml` (Cargo finds both targets by their `main.rs`).

- `tests/acceptance/tests/wrapper_links_pure/main.rs`
- `tests/acceptance/tests/wrapper_links_pure/support.rs`
- `tests/acceptance/tests/wrapper_links_pure/creation.rs`
- `tests/acceptance/tests/wrapper_links_pure/drop.rs`
- `tests/acceptance/tests/wrapper_links/main.rs`
- `tests/acceptance/tests/wrapper_links/support.rs`
- `tests/acceptance/tests/wrapper_links/staged.rs`
- `tests/acceptance/tests/wrapper_links/planted.rs`
- `tests/acceptance/tests/wrapper_links/failures.rs`

### The tests, by case

All 26 cases of kind A are covered. A case with parts has one test for each part, so that a run names the part that fails: 38 tests, 22 without a `pero` process and 16 with a real wrapper. “Main” is the product code of main `a3b1d79`, which this branch holds unchanged.

Target `wrapper_links_pure`, cases 1 to 17:

| Case | Test | On main |
| --- | --- | --- |
| 1 (a) | `creation::case_01a_a_leftover_at_the_temporary_name_is_removed_and_never_opened` | fails |
| 1 (b) | `creation::case_01b_a_leftover_that_may_not_be_written_is_removed_and_never_opened` | fails |
| 2 | `creation::case_02_a_symbolic_link_to_a_file_at_the_temporary_name_is_removed` | fails |
| 3 | `creation::case_03_a_dangling_symbolic_link_at_the_temporary_name_creates_nothing_where_it_leads` | fails |
| 4 | `creation::case_04_a_symbolic_link_to_a_folder_at_the_temporary_name_is_removed` | fails |
| 5 | `creation::case_05_a_hard_link_at_the_temporary_name_is_removed_and_the_file_keeps_its_bytes` | fails |
| 6 | `creation::case_06_a_named_pipe_at_the_temporary_name_is_removed_without_an_open` | fails |
| 7 (a) | `creation::case_07a_a_folder_at_the_temporary_name_fails_create_and_stays` | passes |
| 7 (b) | `creation::case_07b_a_folder_at_the_temporary_name_fails_with_cap_and_stays` | passes |
| 8, S | `creation::case_08_s_a_symbolic_link_to_a_file_at_the_name_of_the_log_is_replaced` | passes |
| 8, D | `creation::case_08_d_a_dangling_symbolic_link_at_the_name_of_the_log_is_replaced` | passes |
| 8, F | `creation::case_08_f_a_symbolic_link_to_a_folder_at_the_name_of_the_log_is_replaced` | passes |
| 8, H | `creation::case_08_h_a_hard_link_at_the_name_of_the_log_is_replaced` | passes |
| 9 | `drop::case_09_a_leftover_at_the_temporary_name_is_removed_by_a_drop_and_never_opened` | fails |
| 10 | `drop::case_10_a_symbolic_link_to_a_file_at_the_temporary_name_is_removed_by_a_drop` | fails |
| 11 | `drop::case_11_a_dangling_symbolic_link_at_the_temporary_name_is_removed_by_a_drop` | fails |
| 12 | `drop::case_12_a_symbolic_link_to_a_folder_at_the_temporary_name_is_removed_by_a_drop` | fails |
| 13 | `drop::case_13_a_hard_link_at_the_temporary_name_is_removed_by_a_drop` | fails |
| 14 | `drop::case_14_a_folder_with_a_file_at_the_temporary_name_fails_the_drop_and_stays` | passes |
| 15 | `drop::case_15_a_drop_whose_rename_fails_removes_its_file_and_has_written_through_no_link` | fails |
| 16 | `drop::case_16_entries_go_through_the_handle_and_a_drop_replaces_a_link_at_the_name_of_the_log` | passes |
| 17 | `drop::case_17_every_drop_removes_what_has_the_temporary_name` | fails |

Target `wrapper_links`, cases 20 to 28:

| Case | Test | On main |
| --- | --- | --- |
| 20, S | `staged::case_20_s_symbolic_links_to_files_at_both_temporary_names_are_removed` | fails |
| 20, D | `staged::case_20_d_dangling_symbolic_links_at_both_temporary_names_create_nothing` | fails |
| 20, F | `staged::case_20_f_symbolic_links_to_a_folder_at_both_temporary_names_are_removed` | fails |
| 20, H | `staged::case_20_h_hard_links_at_both_temporary_names_are_removed` | fails |
| 20, Z | `staged::case_20_z_leftovers_of_a_killed_wrapper_are_removed_and_never_opened` | fails |
| 21, S | `staged::case_21_s_symbolic_links_to_files_at_both_final_names_are_replaced` | passes |
| 21, D | `staged::case_21_d_dangling_symbolic_links_at_both_final_names_are_replaced` | passes |
| 21, F | `staged::case_21_f_symbolic_links_to_a_folder_at_both_final_names_are_replaced` | passes |
| 21, H | `staged::case_21_h_hard_links_at_both_final_names_are_replaced` | passes |
| 22 | `planted::case_22_a_step_that_plants_symbolic_links_to_files_writes_through_none` | fails |
| 23 | `planted::case_23_a_step_that_plants_dangling_symbolic_links_creates_nothing_where_they_lead` | fails |
| 24 | `planted::case_24_a_step_that_plants_hard_links_writes_into_no_file_with_another_name` | fails |
| 25 | `failures::case_25_a_folder_at_the_temporary_name_of_the_result_fails_the_result_and_stays` | passes |
| 26 | `failures::case_26_a_result_whose_rename_fails_removes_its_file_and_has_written_through_no_link` | fails |
| 27 | `failures::case_27_a_result_in_a_folder_that_does_not_exist_is_not_written_and_creates_no_folder` | passes |
| 28 | `failures::case_28_a_folder_at_the_temporary_name_of_the_log_stops_the_step_before_it_starts` | passes |

**Exactly the cases that `test-cases.md` marks fail on main, and no other**: 1 to 6, 9 to 13, 15 and 17; 20, 22, 23, 24 and 26. The guards pass: 7, 8, 14, 16; 21, 25, 27, 28. That is 23 failing tests and 15 passing ones, the same on macOS and on Linux. Each failing test fails for the reason that `test-cases.md` gives: the name of the log or of the result is a link, a second name or the pipe; the leftover was emptied and written (the held handle reads the header, the new version, the log of `hello`); the creation or the drop fails for a link to a folder, and in case 1 (b) for the leftover that may not be written; in cases 15 and 26 the file behind the link holds the new version or the result. In cases 22 to 24 the command itself ended with 0, so its links were made and the one for the result was still there at its end.

So until the development is done, `cargo test --workspace` and `scripts/check.sh` are red on this branch at these 23 tests, and only there.

### Names that the developer must provide

None. The tests use only what main already has: `LogFile::create`, `LogFile::with_cap`, `LogFile::append`, the three variants of `LogFileError` with their fields `path` and `source`, `StepStart::new`, `env`, `log_file` and `log_cap`, `Launcher::start`, `StartedStep`, and of the harness `launcher`, `wait_wrapper`, `Sandbox`, `t0` and `STEP_PATH`. Both targets compile on main.

### How the tests keep the rules

- Every folder, file, link and pipe of a test is inside its own temporary folder or its own sandbox, and every link, also a dangling one and also those that the commands PLANT make, leads into the folder `outside` of that test. A helper refuses to stage at a name that is not in the attempt folder of its case. The picture of `outside` (every entry, its kind, its bytes, its number of names, the text of a link) is taken before anything is staged and compared at the end.
- One named pipe, in case 6, made with `mkfifo` and held open by the test for reading and writing from before `LogFile::create` until the end of the test (XN7). Nothing of case 6 can wait: on main, where the pipe is opened by the product, the test ended at once with “is a named pipe”. No pipe with a real wrapper, none in front of a drop.
- A look with `symlink_metadata` before every read (XN8): `is_plain_file_with` and `read_plain_file` in the two `support.rs`.
- No case can end as passed without having run, so no test writes `did not run`: an entry that cannot be staged is a panic that says so.
- No sleep, no clock, no timeout, no stop request, no signal, no network; a real wrapper only through `pero_acceptance::launcher` and `wait_wrapper`; the test waits for the end of the wrapper before it looks at any name and never waits for the result file by its name. The pure target names nothing of the harness.

### What was verified, and how

Every run wrote to a file under `target/acc-124/out/` or `target/acc-124/linux-out/`. macOS is Darwin 27.3.0, arm64, APFS. Linux is `ubuntu:26.04` in Docker (Linux 7.0.12-linuxkit, aarch64, rustc 1.101.0), as the ordinary user `pero` (uid 1001), with the temporary folders of the tests on ext4 and, in a second run of each, on tmpfs.

| What | macOS | Linux |
| --- | --- | --- |
| `wrapper_links_pure` on main | 8 passed, 14 failed: exactly the marked ones | The same, on ext4 and on tmpfs |
| `wrapper_links` on main | 7 passed, 9 failed: exactly the marked ones | The same, on ext4 and on tmpfs |
| `wrapper_links_pure` against a model of `LogFile` | 22 passed | 22 passed, on ext4 and on tmpfs |
| Seven scratch variants of the cases 20 to 28 on main | 7 passed | 7 passed (ext4) |
| `cargo fmt --all -- --check`; `cargo clippy -p pero-acceptance --all-targets --locked -- -D warnings` | clean | not run |

**The model** (`target/acc-124/model/`, never committed) is a `LogFile` of my own, written from the specifications of 121, 123 and 124 alone: the opener of NF1 to NF5 and the drop of 123 CF2 to CF4, kept as a list in memory. The 22 tests are compiled against it unchanged, through a scratch crate whose test target is the committed `main.rs`. It is pure (XN12). Faults seeded into it, and the tests that catch them:

| Fault in the model | Caught by |
| --- | --- |
| The merged open: create or empty | 1 to 6, 9 to 13, 15, 17: the same 14 as main |
| Fail when anything has the temporary name | 1 to 7, 9 to 15, 17 |
| A regular leftover is opened and emptied, everything else removed | 1, 5, 9, 13, 17 |
| A folder at the temporary name is removed | 7, 14 |
| A folder gives `AlreadyExists` | 7, 14 |
| No look after the removal that failed: the error of the system | 7, 14 on macOS; **none on Linux**, where the system already answers `IsADirectory` |
| The name of the log is opened and not given by a rename | 1 to 8 |
| Entries are appended by the name of the log, not through the handle | 16 |
| The file of a drop whose rename failed is left | 15 |
| Remove first, then create or empty | **none** |

The last row and the Linux half of the sixth are the two gaps that design review 1 names in its section 1.6. They are confirmed here by running. They stay with command case 66, review case 50 and the macOS run of the check. They are no flaw of the tests: no test without a second process can see either.

**The scratch variants** (`target/acc-124/real/`, never committed) are a test target of their own that includes the committed `wrapper_links/support.rs` and starts the merged wrapper through the harness, with nothing at a temporary name of the wrapper. They show what the failing cases cannot show on main:

- `PLANT_LOG` is right with a real capture. The loop of the commands PLANT alone, under the cap 65 536, gives a log that is `PLANT_LOG` byte for byte, 45 273 bytes, on both systems. That closes NU2 of the specification for the bytes of the log.
- The three commands PLANT run in the environment of a step (`PATH` of `STEP_PATH`, `A`, `O`). With their two links moved to two other names of the attempt folder each ends with 0 and its log is `PLANT_LOG`. With a name taken the command leaves with 7.
- The whole check of case 20 passes when nothing is staged, and the whole check of case 26 passes without its link.

**On running a real wrapper before the development.** The note “For the acceptance test author” above says that the target with a real wrapper must not be run before the developer's pure commands are green, and names XN3. The main session asked for a run of the tests against the code as it is. XN3 speaks of “a tree with a mutant, a changed condition or code that its developer has not finished”. The tree of these runs held none of them: its product code is main `a3b1d79` byte for byte (`git status` showed only the two new test folders), which is the code that every run of the check already starts. So I ran the target, after the pure target had shown exactly the marked failures. No case sets a timeout or asks for a stop, so no wrapper had a reason to signal; no pipe was in an attempt folder; every wrapper ended with its command. After every run `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl wrapper_links` and `pgrep -fl "scratch-"` found nothing, on the Mac and in the container. No test binary was interrupted; each run that started a wrapper had a time limit of fifteen minutes or more around it and ended by itself within seconds. The developer keeps XN3 as it stands: once `logfile.rs` or `command.rs` is changed, `wrapper_links` waits for the four pure commands.

### What was not verified

- **That the cases 20, 22, 23, 24 and 26 pass against a product that is right.** They need the opener inside a real wrapper, which is the developer's code; I do not read or change `pero-wrapper`. What is shown instead: their helpers and their expected bytes pass on main as soon as nothing has a temporary name (the scratch variants), the same staging passes at the final names (case 21), and the same kinds of entries pass against the model at the temporary name of the log (cases 1 to 5 and 9 to 13). The first green run of `wrapper_links` is the developer's, after the four pure commands.
- **The model is mine and not the product.** A fault that the model and the tests share would not show. The numbers do not rest on it: `BEFORE`, `AFTER` and the file of case 7 of 123 are fixed by `test-cases.md` and by the frozen cases of 123, and the guards 14 and 16 compare the first two with the merged `LogFile`.
- `scripts/check.sh` as a whole: it is red on this branch by design, at the 23 tests above. Formatting and the linter were run for the acceptance crate with all its targets.
- Linux on x86-64, which is the runner of the pull request check, and a run as root.

### For the designer

No flaw was found that stops a test: every case of kind A could be written as it stands, and every number of `test-cases.md` that a test uses was met by a run. Three remarks, none of which asks for a change of a test:

1. **`notes.md`, “For the acceptance test author”, last point, against XN3.** The note forbids a run of `wrapper_links` before the development; XN3 by its letter forbids it only on a tree with unfinished code. See “On running a real wrapper before the development” above. If the stricter reading is meant, XN3 should say it.
2. **Section 9.5 of the specification, last paragraph but one:** “Three frozen texts describe the old way in words … If the acceptance test author opens these files for another reason, the three can be reworded then.” I opened none of them for writing; the three texts stay as they are.
3. **`test-cases.md` counts cases, the targets count parts.** The cases 1, 7, 8, 20 and 21 have parts “in folders of its own”. I made one test for each part (22 and 16 tests) and kept the case number first in every name, so command case 71 can still name a flaky case by its number.

### Leftovers

Nothing in the source tree but the nine new files. No process and no container of this session is left. These cannot be removed without `rm`, which no session runs:

- `target/acc-124/` in this worktree, about 0.5 MiB, ignored by git: the model (`model/`), the scratch variants (`real/`), the script of the container run (`linux/run.sh`) and the outputs of every run (`out/`, `linux-out/`). The build output of the two scratch crates was removed with `cargo clean`. No named pipe, socket or link is in it: every test removed its own temporary folder.
- `target/debug/` in this worktree: the ordinary build output of the test runs, of main's product code.
- Docker: on the volume `pero-linux-target-124` the folder `/acc-124` (builds of main's product code and of the model, no probe); on the volume `pero-linux-ext4` the folder `/acc-124/run-1798668943` with four empty folders, which the tests left empty themselves. The containers `pero-linux-124a-1`, `-2`, `-look1` and `-look2` ran with `--rm` and are gone.

**One mistake of mine, without an effect.** The first two containers, `pero-linux-124a-1` and `pero-linux-124a-look1`, were started with the mount written as `-v $W:$W:ro` in zsh, which reads `:r` behind a variable as a modifier. So the worktree was mounted without `ro`, at a path that ends in `linkso`. Neither container wrote anything: the first ran only `bash` on a script path that did not exist there and ended with 127, the second ran `ls`. `git status` was unchanged afterwards and no folder of that name exists on the Mac. Every later container had the mount as `"${W}:${W}:ro"`, and `touch` inside was refused.

## Development 1

Development, iteration 1. Commits on `task/124-wrapper-links`, local only: `ef5767c` (the product code), `b33b1e5` (the unit tests), `0c47a99` (the amendments), and the commit of these notes.

### What was built, and where

- **`crates/pero-wrapper/src/newfile.rs`, new, private.** `open_new(temporary)` is the opener (NF1 to NF5, NF7): one closure with `OpenOptions` `read(true)`, `write(true)`, `create_new(true)` and nothing else; only `AlreadyExists` leads on; one `remove_file`, where `Ok` and `NotFound` both lead to the second creation, whose result is returned whatever it is; after a removal that failed otherwise one `symlink_metadata`, and a folder gives the made error of the kind `IsADirectory` with the text `a folder has the temporary name <path>`, anything else (a failed look included) the error of the removal. No loop, no third creation, no second removal, nothing asked before the first creation. `write_result(path, bytes)` is the result writer (NS1): the file name first (`NoFileName`), the opener (`Create`), `write_all` (`Write`, then the file of the call is removed), the handle closed, one rename (`Rename`, then the file of the call is removed). The temporary path is built as `write_atomic` builds it. Nothing is flushed and no folder is created.
- **`logfile.rs`.** `open_temporary` is gone; the creation and the drop call `open_new`. The comments and the documentation of `LogFile::create` no longer speak of emptying. Nothing else of the file changed: the two renames, the two removals after a failure, the copy.
- **`command.rs`.** `write` calls `write_result` in the place of `write_atomic`; `AtomicWriteError` stays imported for the type of `WrapperError::Write`. No other line changed.
- **`lib.rs`.** `mod newfile;` and the paragraph of NY9, under the heading “What the wrapper writes”.
- Nothing public changed, no dependency, no manifest, `Cargo.lock` as it was. The files of NY6 are untouched (command case 65: no difference).

Product code: 33 lines added and 23 removed in the three files, and the new module of 112 lines with its comments.

### Departures from the specification

None in behaviour. Two choices that the specification leaves open are recorded in `docs/open-questions.md` under `## 124-wrapper-links` (the module and the names; how the mode is asserted).

### The unit tests (kind U)

- `src/tests/newfile.rs`, new: cases 40, 41, 42, 43 and 44, and one more test for finding 3 of design review 1 (below). It holds the helpers that the other two modules use: `Place` (the folders `attempt` and `outside`, the picture of `outside` taken at its making and compared by `assert_outside_unchanged`), `stage`, `plain_file` (the look first, then the read), `assert_nothing`, `assert_staged_folder`, `read_through`.
- `src/tests/logfile.rs`: case 45, a leftover with a held handle at the creation and in front of a drop. The unit tests of 121 and 123 are unchanged and pass.
- `src/tests/real.rs`: cases 46 and 47, with the command `echo out`.
- The named pipe of case 41 is made with `mkfifo` and held open by the test for reading and writing from before the code runs to the end of the test; the code writes 0 and 100 bytes; no pipe is staged for a real wrapper or in front of a drop (XN7). Every link leads into the temporary folder of its test (XN9), and `stage` refuses a name that is not in `attempt`.

The unit tests of the crate: 137 before, 146 now (9 new tests; 133 without `real::`).

### Design review 1, the P3 findings

- **Finding 3, taken.** Cases 40 and 43 compare the permission bits of the opener's file and of the result file with those of a file that the test creates itself in the same folder. The test `the_result_file_has_the_mode_of_a_newly_created_file` adds: no bit beyond 0o666; the number 0o644 when the comparison file has it (the mask 022; it had it in every run here, on macOS and on Linux); and a leftover with the mode 0o600 does not give its mode to the new file. An opener with the mode 0o600 fails these.
- **Finding 4, for the code reviewer.** The ten amendments of section 7.1 are applied word for word, by a script that takes the old and the new texts from the code blocks of `spec.md` itself (`target/dev1-124/amend.py`): each old line stood exactly once, each anchor once. Command case 67 gives 1, 5 and 1. As the finding says, and unchanged because the approved specification gives these words: (a), (c) and (d) say “is removed first” and (b) “after it has removed what had that name”, which reads as the order “remove, then create” that section 2 rejects, while the code creates first and removes only when the name is taken (ND3); and 121 G3 (“the error of the system”) and section 4.7 of 120 (“written with `pero_platform::write_atomic`”) are not amended and hold only as the table of 7.2 says. Nothing beyond the ten was changed in the three files, and their `test-cases.md` are untouched.
- **Findings 1, 2 and 7:** limits and a question for the person. Nothing was built for them.
- **Findings 5 and 6:** texts of the specification and the ruling on 029; not the developer's.

### What ran

Order of XN3: until the four commands were green nothing else was run. All output is under `target/dev1-124/`. Counts are the sums of the lines `test result: ok. N passed`.

macOS (Darwin 27.3.0, arm64, APFS):

| Command | Result |
| --- | --- |
| `cargo test -p pero-wrapper --lib -- --skip real::` | 133 passed |
| `--test wrapper_logs_pure` | 49 passed, 4 runs |
| `--test wrapper_log_cap_pure` | 22 passed, 4 runs |
| `--test wrapper_links_pure` | 22 passed, 4 runs |
| `cargo test -p pero-wrapper` | 146 passed |
| `--test wrapper_links` | 16 passed, 4 runs, the first alone and under a time limit |
| `--test wrapper_run` | 22 passed, 3 runs |
| `--test wrapper_logs` | 25 passed, 3 runs |
| `--test wrapper_grace_group` | 5 passed, 3 runs |
| `--test wrapper_log_cap` | 7 passed, 3 runs |
| `--test state_logs`, `platform`, `skeleton` | 67, 64 and 43 passed, 3 runs each |
| `scripts/check.sh` | green: 3 374 tests passed in 69 result lines, none failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | clean |
| Command cases 65, 66 and 67 | 65: no difference. 66 (a): the one line `.create_new(true)` in `newfile.rs`; (b): nothing; (c): the one line with `symlink_metadata` and its `.is_dir()`; (d): nothing. 67: 1, 5, 1 |

All 38 tests of the two new targets pass, and no frozen file was touched: `git diff --name-only main...HEAD -- tests/acceptance` prints only the nine files of the acceptance test author.

Linux (7.0.12, aarch64, `ubuntu:26.04`, one container `pero-linux-124d-tests1` with `--rm` and a time limit, the worktree mounted read-only, the tests as the user `pero`, the build in `/dev1` of the volume `pero-linux-target-124`):

| Command | `TMPDIR` on ext4 | `TMPDIR` on tmpfs |
| --- | --- | --- |
| `cargo test -p pero-wrapper --lib -- --skip real::` | 133 passed | — |
| `--test wrapper_logs_pure`, `wrapper_log_cap_pure` | 49 and 22 passed | — |
| `--test wrapper_links_pure` | 22 passed | 22 passed |
| `cargo test -p pero-wrapper` | 146 passed | 146 passed |
| `--test wrapper_links` | 16 passed, twice | 16 passed |

### What did not run

- On Linux: the frozen targets with a real wrapper (`wrapper_run`, `wrapper_logs`, `wrapper_grace_group`, `wrapper_log_cap`), `scripts/check.sh` and the linter natively. The linter ran from the Mac for the target `x86_64-unknown-linux-gnu`. Linux on x86-64 runs first in the pull request check.
- Nothing as root (NU5), no network file system (NM8).
- The paths that no test stages (specification 9.3): the second creation that fails, a removal that fails for another reason than a folder, a failed write to the temporary file. They are for review cases 50 and 52.
- No fault was seeded into the code, so no test was shown to fail against a faulty opener by this session; the acceptance tests failed on main's code as the acceptance test author recorded.

### Processes and leftovers

After every run with a real wrapper, `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-` and `pgrep -fl wrapper_links` found nothing, on the Mac and in the container. No signal was sent and no test binary was interrupted. No run wrote, emptied or removed anything outside a temporary folder of a test: every picture of `outside` was unchanged.

Nothing is left in the source tree. These cannot be removed without `rm`:

- `target/dev1-124/` in this worktree, under 1 MiB, ignored by git: the outputs of the runs, `amend.py`, and `linux/` with the script and the outputs of the container. No link, pipe or socket is in it.
- `target/debug/` (4.6 GiB) and `target/x86_64-unknown-linux-gnu/` (364 MiB): ordinary build output.
- Docker: the folder `/dev1` on the volume `pero-linux-target-124` (a build of the committed code of this branch at `0c47a99`) and the empty folder `/dev1-124` on the volume `pero-linux-ext4`. The container is gone.


## Code review 1

Written by the code reviewer on 2026-12-31. The result is `code-review-1.md`: approved, no finding of the levels P0, P1 or P2, four P3 findings. Nothing was fixed and no source file was changed: 21 faults were seeded one at a time, each removed with `git checkout`, and `scripts/check.sh` was green before the first and after the last.

### Leftovers

Nothing in the source tree. No process and no container of this session is left. These cannot be removed without `rm`, which no session runs:

- `target/cr1-124/` in this worktree, 3 MiB, ignored by git: the outputs of the runs (`out/`, `linux/`), the scripts (`scripts/`), the differences and the outputs of the seeded faults (`seeds/`), and a pure program with its binary (`proto/`). No link, pipe or socket is in it.
- `target/debug/` in this worktree: ordinary build output, built last from the committed tree.
- Docker, volume `pero-linux-target-124`: the folder `/cr1`, a build of the committed code, and the folder `/cr1-seed`, which holds a build **of a seeded fault** (the opener without its look for a folder): the unit tests of `pero-wrapper` and the three pure targets, and no `pero` binary. Nobody should run what is in `/cr1-seed`.
- Docker, volume `pero-linux-ext4`: the empty folder `/cr1-124`. The containers `pero-linux-124c-look1`, `-tests1` and `-seed1` ran with `--rm` and are gone.

## Integration 1

Written by the integration tester on 2026-12-31. The result is `integration-1.md`, which is approved. One case was flaky under load on macOS: case 26, whose wrapper was killed at start by Gatekeeper. It is recorded there with the system log. No process and no container of this session is left.

### Leftovers

Nothing is in the source tree. These cannot be removed without `rm`, which no session runs:

- `target/it1-124/` in this worktree, about 2 MiB, ignored by git: the outputs of every run (`out/`, `linux/`), the scripts (`looks.sh`, `load.sh`, `load2.sh`, `linux/root.sh`, `linux/tests.sh`) and two extracts of the macOS system log. It holds no link, pipe or socket.
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` in this worktree: ordinary build output.
- Docker, volume `pero-linux-target-124`: the folder `/it1`, a build of the committed tree at `ea9c176`. Volume `pero-linux-ext4`: the empty folder `/it1-124`. The containers `pero-linux-124i-targets` and `pero-linux-124i-workspace` ran with `--rm` and are gone.

## Publish

Done by a developer session on 2026-12-31, with the one job to publish. No code and no test was changed.

- **The merge.** `git fetch origin`, then `git merge origin/main` at main `74631c2` (136-config-open, #45) into the branch at `1385e34`: clean, no conflict, the merge commit is `f46cc16`.
- **`scripts/check.sh`** on macOS (Darwin 27.3.0, arm64), on the merged tree: exit 0, `==> all checks passed`. 3 425 tests passed in 70 lines `test result: ok`, and no line with `FAILED`. Nothing was rerun.
- **`cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`**: exit 0, clean.
- **`cargo build --workspace --locked`**: exit 0.
- **Freeze.** `git diff --exit-code 0fd8ece HEAD -- tests/acceptance/tests/wrapper_links_pure/ tests/acceptance/tests/wrapper_links/`: exit 0, prints nothing. `git diff --name-status origin/main...HEAD -- tests/acceptance/`: only the nine files of those two folders, all `A`.
- **Processes.** After the check, `pgrep -fl "pero wrapper|pero daemon|pero_wrapper-|wrapper_links"` found nothing. No wrapper was started by hand, and no signal was sent.

The push, the pull request and the result of the check on GitHub are not in this file, because no commit is made after the push: they are in the report to the main session.

### Leftovers

Nothing is in the source tree. These cannot be removed without `rm`, which no session runs:

- `target/publish-124/` in this worktree, under 1 MiB, ignored by git: the outputs of the three commands (`check.txt`, `check.exit`, `clippy-linux.txt`, `build.txt`), and after the push the text of the pull request (`pr-body.txt`) and the log of the Linux run (`ci-log.txt`).
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` in this worktree: ordinary build output.
