Verdict: approved

# Code review 1 of 124-wrapper-links

Reviewed at `8903155`, as the local diff `main...HEAD` (main is `a3b1d79`): the product code in `crates/pero-wrapper/src/` (`newfile.rs`, `logfile.rs`, `command.rs`, `lib.rs`), the unit tests, the two frozen acceptance targets, the amendments of 120, 121 and 123, and the section `## 124-wrapper-links` of `docs/open-questions.md`. Read against `spec.md`, `test-cases.md`, `design-review-1.md`, `notes.md`, `docs/concept.md` (“State files”), `CLAUDE.md`, the specification of 014 (AW1 to AW11) and `crates/pero-platform/src/fs.rs`.

No finding of the levels P0, P1 or P2. Four P3 findings for the backlog.

`scripts/check.sh` is green on macOS, twice: 3 374 tests passed, none failed. On Linux, in a container, the unit tests, the two new targets and the four frozen targets with a real wrapper are green on ext4 and on tmpfs. 21 faults were seeded, one at a time; section “Seeded faults” has the table.

## Findings

### F1. P3: no test holds the rule of NY1, and “remove first, then create or empty” passes every test

`crates/pero-wrapper/src/newfile.rs:30` to `60`, and no test in `crates/pero-wrapper/src/tests/`. Specification NY1, NF1, NF7, ND3 and the rejected ideas “Remove first, then create” and “Keep `write_atomic` and remove the temporary name in front of it … less safe than ND1”; test cases 53 and 66; design review 1, section 1.6.

The seeded fault S6b, an opener that removes the name first and then opens it with “create or empty”, passes all 133 unit tests outside `real::` and the three pure targets. By reading it also passes `real::` and the target `wrapper_links`, because no test has a second process, so the whole check stays green on an opener that follows a link put there between the removal and the open. Only the hand-run searches of command case 66 see it; on that tree (a) finds no line of code and (b) prints two. The design review knew the gap and accepted it; it is recorded here because a seeded fault confirms it for the unit tests too. To resolve: a test that reads the sources of the crate outside `src/tests/` and asserts the texts of case 66 (a) to (d), as `tests/acceptance/tests/platform/workspace.rs` does for 014 L6 and `tests/acceptance/tests/platform_open/source.rs` for 028; as a unit test of the crate, or as an acceptance case through specification review. A good moment is the task that follows 029.

### F2. P3: the tests of the mode cannot tell a fixed 0o644 from the mode of a new file, and one assertion cannot fail

`crates/pero-wrapper/src/tests/newfile.rs:257`, `354` and `367` to `387`. Specification NF2, NS4; 014 AW5; design review 1, finding 3.

The comparison with a file that the test creates itself can fail: an opener with `.mode(0o600)` fails three tests (S9a). An opener with `.mode(0o644)` passes everything under the mask 022 (S9b), though it is wrong under every other mask. And lines 376 to 378, `if expected == 0o644 { assert_eq!(mode(&result), 0o644) }`, cannot fail once line 373 has passed, so they add nothing. A test inside the process cannot change the mask without `unsafe`; the source test of F1, with `.mode(` and `set_permissions` among its texts, would close the rest.

### F3. P3: four amended texts word the order loosely, and two texts stay as they were (design review 1, finding 4)

`tasks/121-wrapper-logs/spec.md:7` and `335`, `tasks/123-wrapper-log-cap/spec.md:7` and `252` (“is removed first”, “after it has removed what had that name”); `tasks/121-wrapper-logs/spec.md:337` (G3, “the error of the system”) and `tasks/120-wrapper-run/spec.md:204` (section 4.7, “written with `pero_platform::write_atomic`”). Specification 7.1 (a) to (d), 7.2, ND3.

The ten amendments are in the files word for word as the approved specification gives them, and the developer was right to change nothing in them. The four texts read as “remove, then create”, while the code creates first and removes only when the name is taken; the two others hold only through the table of 7.2. No fault follows from the wording: a reader who builds “remove first, then create as a new file” gets the same behaviour (S6a). What should be done: nothing in this task and nothing by the developer. It is a change of specifications, for the designer through specification review: word the four without an order, and amend 121 G3 and section 4.7 of 120 or name them in the pointer paragraphs. The task that follows 029 must reword 120 E5 and NY1 again; that is the place.

### F4. P3: the new paragraph of the crate documentation takes the paragraph on signals under its heading

`crates/pero-wrapper/src/lib.rs:57` to `69`. Specification NY9.

The heading `# What the wrapper writes` and its paragraph stand in front of the paragraph “Every signal of this crate goes through one sender …”, which now reads as a part of that section. The words that NY9 asks for are all there.

## The eight points

### 1. The removal

No finding. The crate removes at four places, each with `std::fs::remove_file`: `newfile.rs:42` (the opener), `newfile.rs:111` (after a failed write or rename of the result), `logfile.rs:122` (after a failed write of the header or a failed rename at the creation) and `logfile.rs:298` (after a failed drop).

- **The name.** Each gets the temporary path that the same call built: `logfile.rs:106` to `109` (kept in the value for every drop) and `newfile.rs:73` to `82`. A pure program (`target/cr1-124/proto/names.rs`) ran both builders over 18 paths: they give the same path every time, and it is always one name in the folder of the path, `.` + the file name + `.tmp`, never the final name itself, never `.` or `..`. A file name with a line feed, with spaces, with leading dots or with a dash is taken as it is. `..`, `/`, `.` and the empty path have no file name and are refused before the opener. A name of more than 250 bytes fails the first creation with the error of the system, which is not `AlreadyExists`, so nothing is removed. No text of a workflow reaches the file name: the daemon gives `attempt-<n>.log` and `attempt-<n>.result.json` (110).
- **No loop.** `open_new` makes at most two creations, one removal and one look (`newfile.rs:38` to `59`). It is called once at a creation, once in a drop and once for the result; `write` in `command.rs` runs once on every path of `run_with` (lines 80, 110, 125 and 164).
- **No final name** is ever given to `remove_file`.
- **After a failure.** A failed opener returns before any removal (`newfile.rs:85` to `88`, `logfile.rs:113`, `logfile.rs:287`). After a failed write, copy or rename the call removes the entry at its temporary name. If another process has given that name to something else since the creation, that entry goes, as a name; this is limit NM2, and what a link led to stays.
- **Not a finding, for the record.** A path that ends in `/` or in `/.` names the entry in front of it, so `/data/a/.` gives the temporary name `/data/.a.tmp`. `write_atomic` of 014 does the same, main emptied that name, and the daemon builds no such path.

### 2. Never through a link

No finding. Every write of the wrapper in the attempt folder goes through a handle that `open_new` returned. The searches of command case 66 give what the case says, and a wider search of the crate outside `tests/` for every open, rename, removal, truncation, mode and link shows nothing else: `shell.rs` and `launcher.rs` use pipes, `/dev/null` and the working directory only.

| What has the name | What the code does | Held by |
| --- | --- | --- |
| A symbolic link to a file, to a folder or to nothing, a hard link, a leftover, a leftover that may not be written, at a temporary name | The creation answers `AlreadyExists` and opens nothing; the name is removed; a new file is created. What a link led to is as it was | Cases 1 to 5, 9 to 13, 17, 20, 22 to 24; unit 40, 43, 45, 46; green on APFS, ext4 and tmpfs |
| A named pipe at a temporary name | Removed without an open | Case 6, unit 41 |
| A folder at a temporary name | `IsADirectory`, made by the code; the folder stays | Cases 7, 14, 25, 28; unit 42, 44, 47; the frozen case 13 of 123 |
| A link of any kind at a final name | `rename` replaces the entry and does not follow it, on both systems | Cases 8 (S, D, F, H), 16, 21 (S, D, F, H); unit 43; green on APFS, ext4 and tmpfs |
| A folder at a final name | The rename fails, and the file of the call is removed | Cases 15, 26; unit 44 (d); the frozen cases 043 of 121 and 14 of 123 |
| An entry put at the temporary name between the removal and the second creation | The second creation answers `AlreadyExists` and the call fails; nothing is opened, nothing more is removed, no third creation | Reading (case 50), and the measurement of design review 1, section 1.1. No test can stage it |
| An entry swapped after the creation | The bytes go through the handle into the wrapper's own file; the rename moves what was put there: limit NM2 | Reading; case 16 for the handle |

### 3. Seeded faults

The table is below. One finding from them, F1; F2 comes from the two faults of the mode.

### 4. Runs

All green; the numbers are under “What I ran”.

### 5. `write_result` against `write_atomic`

No finding. `diff` of `crates/pero-platform/src/fs.rs:23` to `67` and `newfile.rs:67` to `112` shows three differences: the name and the visibility of the function, `open_new(&temp)` in the place of `File::create(&temp)` with the comment above it, and the comment of `remove_temporary`. So AW1 to AW3 and AW5 to AW10 hold as in 014: the same temporary name, the same order, the handle closed before the one rename, the same four variants with the same paths, the removal after a failed write or rename, nothing flushed, no folder created. In the place of AW4 a leftover is removed and not overwritten (NF3), which AW11 needs. The mode is that of a new file, 0o644 under the mask 022 on both systems; F2 says how far the tests hold it.

### 6. A leftover of a killed wrapper

No finding. A rerun of the same attempt and the next drop work, and a handle held on the leftover reads its old bytes: cases 1 (a), 1 (b), 9 and 20 (Z), unit cases 40, 43 and 45, and the frozen cases 040 of 121 and 12 of 123. The fault “no removal” (S3) fails 29 tests.

### 7. The amendments

No finding beyond F3. A script (`target/cr1-124/scripts/amend_check.py`) took the code blocks of section 7.1: each of the seven old lines stood once on main and is gone, each of the ten new texts stands once as a whole line, the three pointer paragraphs have an empty line on both sides under the right paragraph, and the three files differ from main in nothing else. Commit `0c47a99` touches the three `spec.md` files and no other file. Command case 67 gives 1, 5 and 1.

### 8. Code rules

No finding. In the code that the task adds or changes there is no `unwrap`, `expect` or `panic`, no `unsafe`, no `cfg`, no printing, no `log::` line, no clock, no thread, no task and no flush. The made error is `a folder has the temporary name ` + the temporary path: lower case, no full stop, a path and nothing else. No public item changed, `open_new` and `write_result` are `pub(crate)`, no manifest and no `Cargo.lock` changed, and command case 65 shows no difference in the files of NY6. `git diff --exit-code 0fd8ece HEAD -- tests/acceptance` is empty, and the branch changes nothing else under `tests/acceptance/`. The unit tests of 120 to 123 are unchanged; the diff of `tests/logfile.rs` and `tests/real.rs` only adds.

The new tests keep section 8 of the specification: no signal, no timeout, no stop request, the commands `echo out`, HELLO, RAN and the three PLANT only, one named pipe in each of case 6 and unit case 41, held open by its test, never with a real wrapper; a look before every read; every link into the folder `outside` of its test.

## Seeded faults

Each fault was seeded alone, into the committed tree, and removed with `git checkout -- <file>`; `git status --porcelain` was empty before the next. On a seeded tree only the four commands of XN3 ran. “Unit” is `cargo test -p pero-wrapper --lib -- --skip real::`; a number is a case of `test-cases.md`, “123/13” the frozen case 13 of 123.

| # | Fault | Result | Caught by |
| --- | --- | --- | --- |
| S1 | `create(true)` in the place of `create_new(true)` | Caught | Unit 40, 41, 42, 43, 45 and the test of the mode; 121/040; cases 1 to 6, 9 to 13, 15, 17 |
| S2 | `create(true).truncate(true)`: the open of main | Caught | The same unit tests; cases 1 to 6, 9 to 13, 15, 17 |
| S3 | No removal: `AlreadyExists` fails the call | Caught | 9 unit tests; 121/040; 123/12, 123/13; cases 1 to 7, 9 to 15, 17 |
| S4 | The retry as a loop | Survived | Needs a second process (specification 9.3). Read: the committed code has no loop |
| S5 | An empty folder at the name is removed with `remove_dir` | Caught | The unit test of 123 for a failed drop, and 123/13. No test of 124: its cases stage a folder with a file in it, and the opener is shared |
| S6a | The removal in front of the first creation, then `create_new` | Survived | The same behaviour in every test; only the count of calls of NF7 differs. Read |
| S6b | The removal in front of the first creation, then “create or empty” | **Survived** | Only the searches of case 66 (a) and (b). Finding F1 |
| S7 | No look: a folder gives the error of the removal | Caught | macOS: unit 42, 44 and the unit test of 123; 123/13; cases 7 (a), 7 (b), 14. Linux (run in a container): unit 42 alone, by the text of the made error; every acceptance case passes there |
| S8 | `write_atomic` back in `command.rs` | Survived the four commands | Not run further. By reading: `real::` case 46 fails at `plain_file(&result)`, and cases 20 (all five), 22, 23, 24 and 26 fail as they do on main, at the look at the result or at the picture. Command case 66 (b) prints the line |
| S9a | The opener with `.mode(0o600)` | Caught | Unit 40, 43 and the test of the mode |
| S9b | The opener with `.mode(0o644)` | **Survived** | Nothing under the mask 022. Finding F2 |
| S10 | The result renamed to a wrong name | Caught | Unit 41, 43, 44, the test of the mode, and three tests of 120 and 121 that read a result |
| S11a | The temporary file left after a failed rename of the result | Caught | Unit 44 (d). With a real wrapper: case 26 |
| S11b | The temporary file left after a failed write of the result | Survived | No test makes a write fail (specification 9.3). Read: `newfile.rs:89` to `93` removes it |
| S12 | The handle of the opener for writing only | Caught | Unit 40, 45 and six unit tests of 123; 13 frozen cases of 123; cases 9 to 13 and 15 to 17 |
| S13 | A folder gives `AlreadyExists` | Caught | As S7 on macOS |
| S14a | The creation of a log opens as on main | Caught | Unit 45; cases 1 to 6 |
| S14b | A drop opens as on main | Caught | Unit 45; cases 9 to 13, 15, 17 |
| S16 | The result writer removes the temporary name after a failed opener | Survived | Needs a second process. Read: `newfile.rs:85` to `88` returns at once |
| S17 | An entry that went away in front of the removal fails the call | Survived | Needs a second process. Read: `newfile.rs:45` goes on to the second creation |
| S18 | The temporary file left after a failed drop | Caught | Two unit tests of 123; 123/14; case 15 |

13 caught, 8 survived the four commands. Of the eight, S8 is caught by tests that may not run on a seeded tree; S4, S11b, S16 and S17 are the paths that the specification says no test stages, and the committed code is right in each by reading; S6a changes no behaviour; S6b and S9b are F1 and F2. No seeded run wrote, emptied or removed anything outside the temporary folder of its test, and none waited.

## The seven P3 findings of design review 1

| # | Finding | After the code and the tests |
| --- | --- | --- |
| 1 | NM1 does not say what is removed and replaced through a linked folder | Open. A text of the specification, for the person with NA2; the code builds nothing for it, as the limit says |
| 2 | Two wrappers of one attempt | Open. A line for section 12 and a note for 200 to 203 and 212 |
| 3 | No test holds the permissions of the result file | Settled as far as a test inside the process can: S9a is caught. What is left is F2 |
| 4 | The wording of the amendments | Open, as F3: a change of specifications, not of code |
| 5 | Six small statements of the specification | Open. Texts of the specification; the code agrees with what holds |
| 6 | The way back to `write_atomic` | Open, as a task: 029 and its follow-up in `pero-wrapper`. `write_result` differs from `write_atomic` in one call (point 5), so the way back changes no behaviour |
| 7 | Nothing tells an operator that an entry was removed | Open, for the person with NA2. The code logs nothing, as ND9 says |

## What I ran

macOS (Darwin 27.3.0, arm64, APFS, mask 022), on the committed tree; every output is in `target/cr1-124/out/`:

| Command | Result |
| --- | --- |
| `scripts/check.sh`, before the seeded faults and again after them | Green both times: 3 374 passed, none failed |
| `cargo test -p pero-wrapper --lib -- --skip real::` | 133 passed |
| `--test wrapper_logs_pure`, `wrapper_log_cap_pure`, `wrapper_links_pure`, 4 runs each | 49, 22 and 22 passed, every run |
| `cargo test -p pero-wrapper --lib` | 146 passed |
| `--test wrapper_links`, 4 runs | 16 passed, every run |
| `--test wrapper_run`, `wrapper_logs`, `wrapper_grace_group`, `wrapper_log_cap`, 3 runs each | 22, 25, 5 and 7 passed, every run |
| Command cases 65, 66 and 67 | 65: no difference. 66 (a): one line, `newfile.rs:35`; (b): nothing; (c): one line, `newfile.rs:48`; (d): nothing. 67: 1, 5, 1 |

`state_logs`, `platform` and `skeleton` ran inside the two runs of the check.

Linux (`ubuntu:26.04`, Linux 7.0.12, aarch64, rustc 1.101.0, the user `pero` with the mask 022, the worktree mounted read-only), container `pero-linux-124c-tests1`, once with the temporary folders on ext4 and once on tmpfs; the outputs are in `target/cr1-124/linux/`:

| Command | ext4 | tmpfs |
| --- | --- | --- |
| The unit tests without `real::` | 133 passed | 133 passed |
| `wrapper_logs_pure`, `wrapper_log_cap_pure`, `wrapper_links_pure` | 49, 22, 22 passed | 49, 22, 22 passed |
| `cargo test -p pero-wrapper --lib` | 146 passed | 146 passed |
| `wrapper_links`, twice | 16 passed, twice | 16 passed, twice |
| `wrapper_run`, `wrapper_logs`, `wrapper_grace_group`, `wrapper_log_cap` | 22, 25, 5, 7 passed | 22, 25, 5, 7 passed |

A second container, `pero-linux-124c-seed1`, ran the four commands of XN3 and nothing else on the tree with S7.

After every run with a real wrapper the looks of XN10 found no wrapper and no daemon, on the Mac and in the container. Five looks on the Mac printed a `rustc` process, because the long command line of a compiler holds the text `pero_wrapper-`: two of the worktree `136-config-open`, and three that compiled `api_stub_log` and `pero_acceptance` at moments when no build of mine ran. They are compilers of other sessions and no wrapper. No signal was sent, and no test binary was interrupted.

## What I did not run

- `real::` and the target `wrapper_links` on any seeded tree (XN3). S8 is reasoned.
- Anything as root (NU5), Linux on x86-64 (the check of the pull request runs there first), a network file system (NM8).
- The paths that no test stages: the second creation that fails, a removal that fails for another reason than a folder, a write to the temporary file that fails. They were read (S4, S11b, S16, S17).
- `scripts/check.sh` and the linter on Linux.

## The tree, processes and what is left

The worktree is at `8903155` with this file and a section of `notes.md` added; every source file is as committed, and the second green run of the check came after the last fault was removed. No process and no container of this session is left.

What cannot be removed without `rm`:

- `target/cr1-124/` in this worktree, 3 MiB, ignored by git: the outputs of the runs (`out/`, `linux/`), the scripts (`scripts/`), the differences and outputs of the seeded faults (`seeds/`), and the pure program with its binary (`proto/`). No link, pipe or socket is in it.
- `target/debug/` in this worktree: ordinary build output, built last from the committed tree.
- Docker, volume `pero-linux-target-124`: the folder `/cr1`, a build of the committed code, and the folder `/cr1-seed`, which holds a build **of the seeded fault S7**: the unit tests of `pero-wrapper` and the three pure targets, and no `pero` binary. Nobody should run what is in `/cr1-seed`.
- Docker, volume `pero-linux-ext4`: the empty folder `/cr1-124`.
