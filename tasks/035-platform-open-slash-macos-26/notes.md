# 035-platform-open-slash-macos-26: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 035-platform-open-slash-macos-26` of `docs/open-questions.md`. No frozen line changes, so the task has no diff file. Nothing was written outside the task folder, `docs/open-questions.md` and the scratch folder `target/design1-035/`, which git ignores.

### What was read

- The three logs of the workflow `check-macos` that the main session put under `target/design1-035/logs/`: run 53032967790 (the branch of 028, the failing one), run 53028432763 (the branch of 139) and run 53008539593 (the branch of 034). All three name the image `macos-26-arm64`, version 20261215.0569.1.
- From the failing log: `config_link_premise: system macos, version 26.7.3, build 25G342, 3 processors`. The test program of `platform_open` started at 20:29:57.687 UTC; `links::case_15_a_link_to_a_regular_file_is_followed_or_refused` was reported failed at 20:29:57.720; the target ended with `test result: FAILED. 30 passed; 1 failed`. Case 16 and case 21 of the target passed. Case 43 wrote `183532 calls returned`, with 7 225 times the file itself, 175 992 times `NotRegular(Link)` and 315 times the `Io` of a link in a circle. `links::case_15_a_path_that_ends_in_a_slash_or_a_dot_is_resolved_by_the_system` of the target `platform_mode` passed, in this log and in the two others. The unit tests of `pero-config` ended with `ok. 128 passed`. Cargo ended with `error: 2 targets failed`: `platform_open`, and the unit tests of `pero-platform`, `FAILED. 112 passed; 1 failed`, which is the case of 028.
- The code: `crates/pero-platform/src/open.rs`, `crates/pero-platform/src/mode.rs`, `crates/pero-platform/src/fs.rs`, `crates/pero-platform/src/sys/`, `crates/pero-config/src/links.rs` (`with_name`, `open_step`, and the unit test that is case 41 of 136), `crates/pero-ops/src/prune/root.rs`.
- The frozen targets `tests/acceptance/tests/platform_open/` and `tests/acceptance/tests/platform_mode/`, and `tests/acceptance/tests/config_link_premise/` as the model of a premise target.
- The specifications of 135, 026, 034, 018 (its L2), 139 (section 11) and, from its branch, 028.
- The sources of XNU from the public repository `apple-oss-distributions/xnu`, tag `xnu-12377.121.6`, the newest published tag of the line of macOS 26, and tag `xnu-11417.140.69` of the line before: `bsd/vfs/vfs_cache.c` (`cache_lookup_path`), `bsd/vfs/vfs_lookup.c` (`lookup_handle_found_vnode`, `lookup_handle_symlink`), `bsd/vfs/vfs_subr.c` (`vn_authorize_open_existing`). Section 4.2 of the specification says what was read there. The build 25G342 of the runner was not matched to a tag, and no source of macOS 27 is published.

### The probes

Three Python programs under `target/design1-035/probe/`, run on the Mac of the loop (macOS 27.3.1, arm64, an ordinary user), each in temporary folders of its own. They call `open`, `stat`, `lstat`, `readlink` and `access` directly. `R` is `O_RDONLY | O_NONBLOCK | O_NOCTTY | O_NOFOLLOW` and `F` the same without `O_NOFOLLOW`. `l` is a link to a regular file.

| Staging | Questions | Calls | Answers |
| --- | --- | --- | --- |
| A. Nothing changed between the calls | `open R l/`, `open F l/`, `open R l//`, `open R l/.`, `open F l/.`, `open R l/./`, `open R l/..`, `stat l/`, `lstat l/`, `readlink l/` | 200 each | `ENOTDIR`, every call |
| B. The folder above the target renamed before each first call; the text of the link absolute, then relative | The ten of A, a first and a second call | 200 rounds each | `ENOTDIR`, every call |
| C. The shape of the frozen case 15, a new folder for every round; alone, then beside three threads that make and remove temporary folders | `open R l/`, `open R l/.`, `open F l/` | 2 000 rounds each | `ENOTDIR`, every call |
| D. The mode of a folder on the way to the target set again to the mode it has, before each first call; five layouts, the text absolute and relative | The ten of A and `access l/`, a first and a second call | 200 rounds each | `ENOTDIR`, every call; `access` refused |
| E. No link on the path: a regular file below folders whose mode is set again | `open R f/`, `open R f/.` | 200 each | `ENOTDIR`, every call |
| F. The text of the link spells a folder in another case | `open R l/`, `open F l/`, `open R l/.`, `stat l/`, `lstat l/` | 200 each | `ENOTDIR`, every call |
| G. The mode of a folder on the way changed before each call, `0o700` and `0o755` in turn | The five of F | 200 each | `ENOTDIR`, every call |
| H. The folder above the target renamed to a new name before each call | The five of F | 200 each | `ENOTDIR`, every call |
| I. The link leads to `/dev/null` | The five of F | 200 each | `ENOTDIR`, every call |

The controls answered as expected in every staging: `open R l` was `ELOOP`, and `open F l` gave the file, or the device in I. The probes were run twice, at the start of the design and again at its end, with the same counts. The fault was not reproduced. macOS 27.3.1 is not macOS 26.

### The prototype

A scratch copy of the tree at 723da82, under `target/design1-035/tree/`, with:

- in `crates/pero-platform/src/open.rs`: the three private functions and the constant of section 7.3 of the specification, the comment of section 7.4, three unit tests of the three functions, and, for the stand-in only, two environment variables that the copy read: one made `open_regular` open a path that ends in `/` without its slashes and with links followed, the other made it use the answer of `look` in place of that of `opened_answer`;
- `tests/acceptance/tests/platform_open_slash/main.rs`: one file of 492 lines with three tests: the premise, the fixed rows, and the function under the three stagings.

On the Mac (macOS 27.3.1, arm64, rustc 1.101.0, an ordinary user), in the copy:

| Command | Result |
| --- | --- |
| `cargo test -p pero-platform --lib open::` | 6 passed: the three of main and the three of the prototype |
| `cargo clippy -p pero-platform --all-targets -- -D warnings` | Clean |
| `cargo test -p pero-config -p pero-platform` | 128 passed and 88 passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps` | Clean, with the comment of section 7.4 |
| `cargo test -p pero-acceptance --test platform_mode --test platform_open` | 27 passed, with case 25; 31 passed, with the cases 15, 16, 21 and 26 |
| `cargo test -p pero-acceptance --test platform_open_slash`, several times | 3 passed, in 0.78 to 1.24 seconds |
| The same with the first shape of the target, which ran two threads beside the staging `plain` | 3 passed, in 27.21 seconds and in 8.88 seconds on the loaded Mac; the threads were taken out |
| The stand-in, with the answer of `look` used | `platform_open`: `FAILED. 29 passed; 2 failed`: case 15 with `case 15: open(t/l/, R) behind a link to a regular file: expected Io with the kind NotADirectory, got Ok(OpenedFile { … mode: 416, … size: 4 })`, and case 21, because the stand-in also opens `t/f/` as `t/f`. `platform_open_slash`: `FAILED. 1 passed; 2 failed`: the fixed rows at `f/, Follow`, and the function at `staging plain, round 0, Refuse`, both with an `Ok` |
| The stand-in, with the code of the prototype | `platform_open`: `ok. 31 passed`. `platform_open_slash`: `ok. 3 passed`, and for each staging `Refuse with a slash: 0 refused by the system, 200 by the function; Follow with a slash: 0 refused by the system, 200 by the function; Refuse with a slash and a dot: 200 refused by the system, 0 by the function` |

The lines of the last run of the prototype target on the Mac, the same for the stagings `plain`, `mode` and `name`:

```text
platform_open_slash: case 1, staging plain: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
platform_open_slash: case 3, staging plain: 200 rounds; Refuse with a slash: 200 refused by the system, 0 by the function; Follow with a slash: 200 refused by the system, 0 by the function; Refuse with a slash and a dot: 200 refused by the system, 0 by the function
```

The prototype wrote the function’s line as “case 3” and in its own words; the specification gives the case the number 6 and the line the form of Q11.

In a Linux container (`ubuntu:26.04` on arm64, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, the user id 1001, the copy read-only, the build on the volume for build output), two runs of the whole script:

| Command | Result |
| --- | --- |
| `cargo test --locked --offline -p pero-platform -p pero-config` | 82 passed and 128 passed |
| `cargo test --locked --offline -p pero-acceptance --test platform_open_slash --test platform_open --test platform_mode`, with `TMPDIR` on ext4, twice | `platform_mode` 27 passed; `platform_open` 31 passed, 20 of 20 rounds in its swap cases, the third answer of K5 3 or 4 times in case 25 and 0 or 1 times in case 24; `platform_open_slash` 3 passed, in 1.16 and 1.36 seconds |
| The same with `TMPDIR` on tmpfs, twice | The same three results; the third answer 0 times; `platform_open_slash` in 0.02 seconds |
| `cargo clean` in the container | `Removed 1575 files, 1.2GiB total`, in each run |

On Linux every count of the prototype target was `200 NotADirectory, 0 a regular file, 0 anything else` and `200 refused by the system, 0 by the function`. The first container run had 500 rounds and the two threads; the second had the final rows and 200 rounds. The fifth question of the premise, `symlink_metadata(l/.)`, was added after the second container run and ran on the Mac only. A row of the prototype that expected `Folder` for `shut/.`, a folder without rights asked with a dot, failed on the Mac with `Io` of the kind `PermissionDenied` and was taken out: the specification has `shut/` and `shut//` only.

Not run: anything on macOS 26; the target as six tests; the lint for the target of the other system; the amendments of section 11 as applied texts.

### The old texts of the amendments

Each of the thirteen old texts of section 11.1 of the specification was searched as a fixed text in `tasks/135-config-secrets-open/spec.md` at 723da82 and stands exactly once, on the lines 9, 153, 154, 155, 157, 176, 190, 218, 228, 300, 301, 343 and 371. Each of the three old texts of section 11.2 stands exactly once in `tasks/135-config-secrets-open/test-cases.md`, on the lines 9, 138 and 206.

### Found beside the task

- `set_socket_mode` of 018 gives the system the path as it is and, on macOS, judges it by one `std::fs::symlink_metadata`. By the reading of section 4.3 of the specification that look can name the socket behind a link for a path that ends in `/`. The frozen case 15 of `platform_mode` has that shape and passed in all three logs. No file under `crates/` outside `crates/pero-platform/` names `set_socket_mode`. The specification proposes a task (D16, sections 14 and 15); the board changes on the word of the design reviewer.
- A search of `crates/` for code that builds a path ending in `/` found two places outside tests, `with_name` in `crates/pero-config/src/links.rs` and one loop in `crates/pero-ops/src/prune/root.rs`; both put a name behind the `/`. It was a search by pattern and not an audit.

### Safety checks

- `ls -d ~/.pero` at the start and at the end of the design: the folder does not exist.
- The disk had between 53 and 105 GB free at each check before a build or a container run.
- No container is left: `docker ps -a --filter name=pero-linux-design1-035` printed no row.
- Nothing was pushed, no pull request was opened, and no workflow was started.

### Leftovers

These can be removed only with `rm`, which no session of the loop runs. They are left in place for the person:

- In the worktree, the scratch folder `target/design1-035/`, which git ignores: the three logs; the probes and their outputs; the downloaded source files of XNU; `tree.tar` and the scratch copy `tree/`, whose build output was removed with `cargo clean`; the two container scripts; the outputs of the runs. It lies in the worktree as the build output of the task does.
- On the Docker volume `pero-linux-ext4`: the folder `design1-035` with an empty folder `tmp`.
- On the Docker volume `pero-linux-target-137`: the empty folder `u035`, whose build output was removed with `cargo clean` inside the container.

## Acceptance tests

Step 2a. Written from `spec.md` and `test-cases.md` of design iteration 1 and from the section “The acceptance test author” of `design-review-1.md`. Before the work, main f0ba9cf was merged into the task branch (merge commit e071f27, no conflict), so the branch holds 028 and 030.

### Files

All are new, in the folder `tests/acceptance/tests/platform_open_slash/`. No file under `tests/acceptance/` that exists on main is changed, `tests/acceptance/Cargo.toml` included: Cargo finds the target by its folder.

| File | What it holds |
| --- | --- |
| `main.rs` | The rules of the target (Q1 to Q8, Q11), the two lines of Q11, and the six tests |
| `support.rs` | The conventions of `test-cases.md`: `t/<rest>` joined as bytes, the entries, what a case expects of an answer, the write of a line |
| `stagings.rs` | The three stagings of Q7: `plain`, `mode`, `name` |
| `premise.rs` | Case 1 |
| `fixed.rs` | The cases 2 to 5 |
| `staged.rs` | Case 6 |

### The tests

Six tests, one for each case of kind A (Q6). All are in `main.rs`, so a test has no module in its name.

| Test | Case | Checks |
| --- | --- | --- |
| `case_1_what_the_system_answers_for_a_slash_behind_a_link_to_a_regular_file` | 1 | Q7, Q8, Q9, Q11; section 4.6 |
| `case_2_what_is_not_a_folder_and_is_asked_for_as_a_folder_is_not_a_directory` | 2 | F3, F5, F7, F10 (a) |
| `case_3_a_folder_that_is_asked_for_as_a_folder_is_a_folder` | 3 | F3, F4, F7, F10 (b), F10 (c); Q2 |
| `case_4_nothing_behind_the_name_stays_not_found` | 4 | F7, F10 (d) |
| `case_5_names_with_dots_that_do_not_ask_for_a_folder_are_opened` | 5 | F2, F8 |
| `case_6_a_path_that_asks_for_a_folder_gets_no_file_under_the_three_stagings` | 6 | F3, F5, F8; Q7, Q8, Q10, Q11 |

The control of finding 9 of the design review, `open_regular(t/ls, Refuse)` is `NotRegular` with `Link`, is not added: the review rules that it is not for the author to add (Q6 and Q10 bind the six tests and the five calls) and that it is for the backlog.

### What the specification leaves open, and what the tests take

None of these changes a statement. They are written down so that nobody has to read them out of the code.

1. *The order inside the step of `plain`* (Q7). The step makes the new temporary folder with its three entries first and removes the folder of the step before afterwards, so for a moment both exist.
2. *“One line for every staging that ended”* (Q11). A staging writes its line when it has run all its 200 rounds. A staging in which a case fails writes none, so a run in which case 1 or case 6 fails has fewer than six lines, and the failure names the staging and the round.
3. *`<first>`* (Q11) is the first answer of the class “anything else” of that staging, in the order of the questions as they were asked; each line has its own.
4. *`File::open(l/)`* (Q9). An open that succeeds and a `metadata()` of the handle that fails is counted as anything else, with the kind of that error.
5. *Rounds in a message* are counted from 1: `staging plain, round 1 of 200`.
6. *Row (c) of case 3.* The rights are given back by a guard, which also runs when the test fails; after it the case reads the mode back and fails when it is not `0o755`, before any answer is judged.
7. *A staging asks the system nothing about its entries after it has made them*, apart from the two modes that `mode` reads back before its first round. So the text of a link is not read back: such a question would be the first after the step, in the place of the question of the case. That `t/ls` has the text `l/` is seen in the line of case 1: with the text `l` the question `metadata(ls)` would count a regular file.
8. *The start check of `mode` and the steps* fail a case with a message that names what could not be done (Q5). In case 1 these are, with the control, the only ways to fail.

### What was verified, and how

Everything outside the worktree’s own tree ran in the scratch folder `target/acc-035/`, which git ignores. **Neither system is macOS 26, and no run met the fault of the system**: on the real systems every refusal that was counted was one of the system.

**On the Mac of the loop** (macOS 27.3.1, arm64, rustc 1.101.0, an ordinary user), in the worktree, against the function as main has it:

- `cargo test -p pero-acceptance --test platform_open_slash`: `ok. 6 passed; 0 failed`, four runs: three in 0.83 to 0.86 seconds, and one with one test thread in 2.67 seconds. Every run printed the six lines, each with `200 NotADirectory, 0 a regular file, 0 anything else` for the five questions of case 1 and `200 refused by the system, 0 refused by the function` for the three calls of case 6. So on this system the target passes before the developer has written the rule, as section 16 of the specification says.
- `cargo clippy -p pero-acceptance --test platform_open_slash -- -D warnings`: clean. `cargo fmt --all -- --check`: clean.

**The stand-in.** A scratch copy of the tree of the branch, `target/acc-035/tree/`, with `crates/pero-platform/src/open.rs` changed: the code of section 7.3 and the comment of section 7.4 of the specification, and three switches that a process sets through environment variables or through one extra function of the copy:

- *how the system loses the tail of a path at the open*: not at all; `slash`, the stand-in of case 22 (slashes at the end are dropped and links are followed); `slash-dot` (slashes and `/.`); `tails` (slashes, `/.` and `/..`);
- *how the system loses the tail at the question after a failed open*: the same four;
- *a seeded fault of the function*, 43 of them, below.

With no switch set, the copy is the prototype on the real system: `platform_open_slash` 6 passed, `platform_open` 31 passed, `platform_mode` 27 passed, `platform_walk` 24 passed.

The statement P4 of the specification, on the Mac, with the six tests as the test runner starts them:

- The stand-in `slash` with the function of main: `platform_open` ended with `FAILED. 29 passed; 2 failed`, case 15 with `case 15: open(t/l/, R) behind a link to a regular file: expected Io with the kind NotADirectory, got Ok(OpenedFile { …, mode: 416, …, size: 4 })`, the message of H3, and case 21, because the stand-in is wider than the fault. `platform_open_slash` ended with `FAILED. 4 passed; 2 failed`: case 2 with `platform_open_slash: case 2: open(t/f/, F): expected Io with the kind NotADirectory, got Ok(OpenedFile { … })` and case 6 with `platform_open_slash: case 6, staging plain, round 1 of 200: open(t/l/, R): expected Io with the kind NotADirectory, got Ok(OpenedFile { … })`.
- The stand-in `slash` with the prototype: `platform_open` 31 passed, `platform_open_slash` 6 passed, and case 6 wrote for each staging `open(l/, R): 0 refused by the system, 200 refused by the function; open(l/, F): 0 refused by the system, 200 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function`.
- The stand-in `tails` with the prototype: both targets passed, and case 6 wrote `0 refused by the system, 200 refused by the function` for all three calls in each staging.

**The seeded faults.** A scratch test of the copy runs the cases 2 to 5 and 6, as they are written, against each fault under each of six stand-in systems (`real`; `slash`, `slash-dot` and `tails` at the open and at the question; `open-tails`, only at the open; `ask-tails`, only at the question), 270 runs of the five cases in all with the two runs of the prototype for each system. The prototype passed under all six. Of the 43 faults, 35 were caught under at least one system and 8 under none.

Caught on the real system, without a stand-in, 14: a text rule that is too wide (a last part that begins with a dot, that ends with one, with one dot or with two at either end, or that is only dots; seven faults, each caught by case 5; the names `.b`, `a.` and `...` are each the only name that catches one of them); a folder that is refused when it was opened (case 3 (a)); a folder that is not named after a failed open (case 3 (c)); an error of the function in the place of the error of a failed open (case 4); a refusal before the open (cases 3 and 4); a look at the link in front of the open that answers `Link` (cases 2, 3, 4 and 6); `O_NOFOLLOW` never or always (the two controls of case 6).

Caught only under a stand-in system, 21: the function of main, and `look` in the place of `opened_answer` (cases 2 and 6); `failed_answer` that names every kind, which is the function of main after a failed open (case 2, under `ask-tails`, by the rows of the link `t/n` to `/dev/null`); a text rule without the slash, without the dot, without the two dots (case 2, by the tail `/..`), only with the slash, or only with one slash (case 2, by the tail `//`); the rule only for `Refuse` or only for `Follow`; an `Ok` that passes; an `Ok` turned into `NotRegular`; a kind other than `Folder` that passes (case 2, by the rows of `t/n`); a source of the kind `Other` or `InvalidInput`; three wrong texts of the source, and a source without a text of its own; a path in the error without its slashes, or built again from its parts.

**Survivors**, each with the unit test that holds it:

| Seeded fault | Why no acceptance case sees it | The unit test |
| --- | --- | --- |
| The refusal of F5 has a number of the system (`from_raw_os_error` of the number of `ENOTDIR`) | Q4 and Q10: an error with a number is counted as one of the system, and any split passes. The line of case 6 would then say “refused by the system” where the function refused | Unit case 8 as it is written: `source.raw_os_error()` is `None` |
| After a failed open whose error is of the kind `NotADirectory`, the function gives its own error of F5 in the place of the error of the open | The kind is the same, and the text is the one that Q4 asks of an error without a number. The line of case 6 would say “refused by the function” on a system without the fault, which is the count that V5 reads | **Not held by unit case 11**, which gives `failed_answer` only the number 13. Asked of the developer: a row of case 11 with an error of the kind `NotADirectory` that has a number, for a text that asks for a folder and each `named` but `Some(Folder)`; the answer is `Io` with that number |
| A path that is not UTF-8 never asks for a folder | No case has such a path; a volume of macOS takes no such name | Unit case 7 as it is written: the rows of the bytes `0xff` |
| The empty path asks for a folder | The answer is the same: the open fails, the question fails, and the call is `Io` with the error of the open | Unit case 7 as it is written: the empty path |
| A last part that is a dot with a space before or behind it asks for a folder | Case 5 has the five names of its row, and none has a space | Unit case 7 as it is written: `a/. ` and `a/ .` |
| The path in the error of F5 is written again through a lossy text | The same bytes for every path that is UTF-8 | **Not held by unit case 8 or 9**, whose texts are UTF-8. Asked of the developer: one text more in case 8 that is not UTF-8, for example the bytes `[0xff, b'/']`; the bytes of the path in the error are those bytes |
| After a failed open the call has the error of the question in the place of the error of the open | Both errors have the same kind for every path of the cases | No unit test can see it: `failed_answer` is given the error. The reading case 12 holds it (`failed_answer` with the error of the open) |
| `O_NOFOLLOW` is left out for a path that asks for a folder | The system follows the link for such a path with the flag too | No unit test: the reading case 12 holds it (the open with `sys::open_flags(last_link)`, for every path) |

**Case 1 with answers that are not refusals**, which no machine of the loop gives. In the scratch copy only, the paths of the questions were changed: with `l` in the place of `l/` for three questions and a name that is missing in the place of `ls`, the case passed and wrote, for each staging, `metadata(l/): 0 NotADirectory, 200 a regular file, 0 anything else; symlink_metadata(l/): 0 NotADirectory, 0 a regular file, 200 anything else; File::open(l/): 0 NotADirectory, 200 a regular file, 0 anything else; metadata(ls): 0 NotADirectory, 0 a regular file, 200 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else; the first of anything else: symlink_metadata(l/) gave an entry that is not a regular file`; with only the missing name, the line ended `; the first of anything else: metadata(ls) gave the error kind NotFound`. So no count fails the case. With a control that asks a wrong path in round 7 the case failed with `platform_open_slash: case 1, staging plain, round 7 of 200: the control std::fs::metadata(t/l) must be a regular file of four bytes, got Err(…): the staging has broken its own entries`. With a staging `name` that does not rename back, case 6 failed at `staging name, round 1 of 200: open(t/l/, R)` after the lines of `plain` and `mode`, and case 1 failed at the step. With a mode that does not read back, the cases 1 and 6 failed at the start of `mode` and case 3 at row (c), each with the mode and the path, and no answer was judged. The copies of the tests were set back to the files of the worktree afterwards (`diff -r` printed nothing).

**On Linux** (`ubuntu:26.04` in a container, kernel 7.0.12-linuxkit, arm64, 12 processors, rustc 1.101.0, the user id 1001, the tree read-only):

- The tree of the branch, the function as main has it: `platform_open_slash` `ok. 6 passed; 0 failed` with the temporary folders on ext4, twice (1.06 and 1.04 seconds), and on tmpfs (0.02 seconds); `platform_open` 31 passed and `platform_mode` 27 passed on both. The six lines had the counts of the Mac in every run: `200 NotADirectory, 0 a regular file, 0 anything else` and `200 refused by the system, 0 refused by the function`.
- The scratch copy with the stand-in, built alone, with the temporary folders on ext4. The prototype on the real system: `platform_open_slash` 6, `platform_open` 31 and `platform_mode` 27 passed. The stand-in `slash` with the function of main: `platform_open` `FAILED. 29 passed; 2 failed`, case 15 with the message of H3 and case 21; `platform_open_slash` `FAILED. 4 passed; 2 failed`, the cases 2 and 6 with the same two messages as on the Mac. The stand-in `slash` with the prototype: both targets passed, with `0 refused by the system, 200 refused by the function` for `open(l/, R)` and `open(l/, F)` and `200 refused by the system, 0 refused by the function` for `open(l/., R)` in each staging.
- The 270 runs of the seeded faults, on ext4 and again on tmpfs: every row is the row of the Mac, so the same 35 faults were caught, by the same cases, and the same 8 survived.

A first container run built the tree of the branch and then the scratch copy into the same `CARGO_TARGET_DIR`. Its part for the scratch copy was void and is not counted: the members of both workspaces get the same hashes there, Cargo took the sources of the copy, which were older than the build, for fresh, and the tests of the copy ran against the function of main. The second run built the copy alone into the cleaned folder. **For the code reviewer (case 22) and the integration tester (case 21):** a scratch copy and the tree of the branch must not share one target folder, or it must be cleaned between them.

### What could not be verified

- Nothing ran on macOS 26. That the system gives the file, and what case 1 counts there, is first known from the run of section 13 of the specification.
- On the machines of the loop the cases 2 and 6 pass with the function of main. That they tell the rule from its absence was shown only under the stand-in.
- The branches of case 1 for a regular file and for anything else ran only with changed paths in the scratch copy, never by an answer of a system.
- The lint for the target of the other system was not run for the new target; the target was built and run on both systems.
- `scripts/check.sh` as a whole was not run: the task has no code yet. The new target was formatted, linted with warnings as errors and run.
- As the user 0 nothing was run.

### Safety checks

- `ls -d ~/.pero` at the start and at the end of the step: the folder does not exist.
- The disk had between 102 and 109 GB free at each check before a build or a container run.
- No container is left: both runs were `docker run --rm` with the name `pero-linux-acc-035`.
- Nothing was pushed, no pull request was opened, and no workflow was started. The `pero` binary was never started.

### Leftovers of step 2a

These can be removed only with `rm`, which no session of the loop runs. They are left in place for the person:

- In the worktree, the scratch folder `target/acc-035/`, which git ignores: `tree.tar` and the scratch copy `tree/` with the stand-in in `crates/pero-platform/src/open.rs` and the scratch test `tests/acceptance/tests/acc035_matrix/`, whose build output was removed with `cargo clean`; the four container scripts under `linux/`; the outputs of the runs under `out/`. The outputs hold paths of temporary folders of this machine; none of them is committed.
- On the Docker volume `pero-linux-ext4`: the folder `acc-035` with an empty folder `tmp`.
- On the Docker volume `pero-linux-target-137`: the folder `u035`, empty, whose build output was removed with `cargo clean` inside the container in both runs.
- The build output of the worktree itself, `target/debug/`, is that of the task and stays for the next session.

## Development 1

Step 3, iteration 1, on the frozen head 97d2a62. No file under `tests/acceptance/` is changed.

### What was changed, file by file

- `crates/pero-platform/src/open.rs`:
  - the code of section 7.3 of the specification: the constant `NOT_A_FOLDER` and the private functions `asks_for_a_folder`, `opened_answer` and `failed_answer`, with the names, the signatures and the bodies of the prototype; `open_regular` gives every opened handle to `opened_answer` and the error of every failed open, with the kind that the one question named, to `failed_answer`. `look`, `not_regular` and the public items are unchanged. One import is new, `std::os::unix::ffi::OsStrExt`, for the bytes of the path;
  - the four places of the comment of section 7.4, character for character. The third and the fourth limit are as main f0ba9cf has them, with the three lines of 028;
  - seven unit tests and their helpers, in the test module (below).
- `tasks/135-config-secrets-open/spec.md`: the pointer paragraph and the twelve texts of section 11.1, (a) to (m).
- `tasks/135-config-secrets-open/test-cases.md`: the pointer paragraph and the two texts of section 11.2.
- This file.

The size: `open.rs` 357 lines added and 12 removed, of which about 60 are code and private comments outside the tests, 21 are new lines of the public documentation, and the rest is the test module; the two documents of 135 together 28 lines added and 22 removed.

### Departures from the specification

None in the code, in the comment of 7.4 or in the texts of section 11. Two things that the specification does not name and that change no statement:

- The three private functions and the constant have documentation comments of their own words; 7.3 says that the statements bind and not its text.
- Two unit tests more than the five cases, below: the row that the acceptance test author asked for, as a test of its own, and the control of finding 9 of the design review.

### The unit tests

All are in the test module of `open.rs`, so their names begin with `open::tests::`. Every path in an answer is compared with the given path by its bytes.

| Test | Covers |
| --- | --- |
| `asks_for_a_folder_reads_the_end_of_the_text` | Case 7 (F2): the 17 texts that ask and the 17 that do not, the four of the byte `0xff` among them |
| `opened_answer_refuses_a_regular_file_for_a_path_that_asks_for_a_folder` | Case 8 (F3, F5, P1): the eight texts of the case, each with a new handle of the regular file; and two texts more that are not UTF-8, the bytes `0xff`, `/` and `t/` with the bytes `0xff`, `/`, `.`, which the acceptance test author asked for: the path in the made error is the given one, byte for byte |
| `opened_answer_names_only_a_folder_for_a_path_that_asks_for_a_folder` | Case 9 (F4, F5): (a) and (b) |
| `opened_answer_is_the_look_for_a_path_that_asks_for_no_folder` | Case 10 (F8, F11): (a), (b) and (c) |
| `failed_answer_names_only_a_folder_for_a_path_that_asks_for_a_folder` | Case 11 (F7, F8): the six texts, each with `None` and the six kinds, with the number 13 |
| `failed_answer_keeps_a_not_a_directory_error_of_the_system` | The row of case 11 that the acceptance test author asked for: an error of the system of the kind `NotADirectory` with its number (20 on both systems), for six texts that ask for a folder, one of them not UTF-8, and each `named` but `Some(Folder)`. The answer is `Io` with that number and not the text of `NOT_A_FOLDER`. This is what keeps the count “refused by the function” of case 6 at 0 on a system that refuses by itself |
| `a_link_whose_own_text_ends_in_a_slash_is_refused_as_a_link` | Finding 9 of the design review: `open_regular(t/ls, Refuse)` is `NotRegular` with `Link` and the path `t/ls`, for a link `ls` with the text `l/` and a link `l` to a regular file. It goes through the real system: on macOS 27 and on Linux it holds; on macOS 26 it is first run by the runner |

The unit tests 27 and 28 of 135 and the test of K2 are unchanged and pass.

**Two of the four that were asked for are not written, because no unit test can see them.** Both were survivors of the seeded faults that only the reading case 12 holds:

- *The error of the question in the place of the error of the open.* `failed_answer` is given the error and cannot tell which it is, and F11 binds the private shape, so there is no seam between the question and `failed_answer` to give a stand-in to. Through `open_regular` on a real system the two errors are the same wherever the question fails too: the same path is refused for the same reason. A unit test would need a new private function, which is a statement the specification does not make.
- *`O_NOFOLLOW` left out for a path that asks for a folder.* The system follows the link of such a path with the flag too, so no answer differs on a system at hand, and `sys::open_flags` is unchanged and not a function of the path. The same holds.

Both stay with the reading case 12: `open_regular` passes `source`, the error of the open, to `failed_answer`, and calls `sys::open_flags(refuse)` for every path.

### The P3 findings of design review 1

| Finding | Taken? |
| --- | --- |
| 1, 2, 3 (rows of section 13) | Not mine: the publish session and the main session read them by ruling 5 |
| 4 (the texts on 028 are overtaken) | Followed as the review binds: the third and the fourth limit stay as main f0ba9cf has them, with the lines of 028. No text of the specification of 035 was changed |
| 5 (the id of the proposed task) | Not mine |
| 6 (the comments of `OpenError::Io` and of its field `source`) | Not taken. The main session asked to take it where the text is mine to write; the review binds the opposite in its section for the developer (“stay as they are in this task. They are for the backlog”), and 7.4 names four places. The binding was followed. For the backlog |
| 7 (the sentence of 135, section 7, “From the handle”, point 2) | Not taken, for the same reason: section 11 does not list it, and M1 says that no other line of that file differs |
| 8 (“never seen on macOS 27 or on Linux” in 11.1 (l)) | Not taken: the review binds the texts of section 11 character for character. For the backlog |
| 9 (no case for `open_regular(t/ls, Refuse)`) | Taken, as a unit test (above) |
| 10 (the empty line in `docs/open-questions.md`) | Not taken: the file is not in the list of what the developer changes |

### What was run

**Neither system is macOS 26, and no run met the fault.** What shows the rule is the unit cases 8 and 9, which give `opened_answer` a handle that is not a folder for a path that asks for one; through `open_regular` every refusal that was counted was one of the system. That the function refuses what a system with the fault opens rests on those unit cases and on the reading of `open_regular`, and on the stand-in of case 22, which is the code reviewer’s and was not run here.

On the Mac of the loop (macOS 27, arm64, rustc 1.101.0, an ordinary user), in the worktree:

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-platform` | 122 passed, the ten tests of `open::tests::` among them |
| `platform_open_slash`, `platform_open`, `platform_mode`, `platform_walk`, three runs (two alone, one in the check) | 6, 31, 27 and 24 passed in each run; no failure and nothing run again after a failure |
| `config_links`, `config_open`, `config_secrets`, two runs (one alone, one in the check) | 20, 31 and 64 passed |
| `scripts/check.sh`, whole, once | `==> all checks passed`; 83 test programs, none failed; the unit tests of `pero-config` among them |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps` | Clean |

The lines of `platform_open_slash` were the same in every run and for every staging: case 1, `200 NotADirectory, 0 a regular file, 0 anything else` for each of the five questions; case 6, `200 refused by the system, 0 refused by the function` for each of the three calls.

On Linux (`ubuntu:26.04` in a container, kernel 7.0.12-linuxkit, arm64, 12 processors, rustc 1.101.0, the user id 1001, the tree read-only, the temporary folders on ext4, the build in a folder that was cleaned before and after):

| Command | Result |
| --- | --- |
| `cargo test --locked --offline -p pero-platform` | 119 passed, the ten tests of `open::tests::` among them |
| `cargo test --locked --offline -p pero-acceptance --no-fail-fast --test platform_open_slash --test platform_open --test platform_mode --test platform_walk` | 6, 31, 27 and 24 passed; the six lines with the counts of the Mac |

### What was not run

- Anything on macOS 26.
- The stand-in for the fault (case 22) and any seeded fault: no scratch copy was made in this step.
- The new target 20 times in a row (case 17): it ran three times on the Mac and once on Linux.
- The whole workspace on Linux; the tmpfs variant; anything as the user 0.

### For the reviewer

- The role file asks that every shell command begins with `cd <worktree> &&`, and the working folder of this session does not stay between calls; so every `cargo` command and the check ran as `cd <worktree> && <one command>`. Nothing else was chained.
- The first output of this session, of case 67, was written to `target/dev1-035-case67.txt` before the scratch folder existed; it lies beside the folder.

### Safety checks

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- The disk had 104 GB free before the builds and the container run.
- One container, `docker run --rm` with the name `pero-linux-dev1-035`; none is left.
- Nothing was pushed, no pull request was opened, no workflow was started. The `pero` binary was never started by hand.

### Leftovers of development 1

These can be removed only with `rm`, which no session of the loop runs:

- In the worktree, which git ignores: the scratch folder `target/dev1-035/` with the outputs of the runs and the two container scripts under `linux/`, and the file `target/dev1-035-case67.txt`.
- On the Docker volume `pero-linux-ext4`: the folder `dev1-035` with an empty folder `tmp`.
- On the Docker volume `pero-linux-target-137`: the folder `u035`, empty, cleaned with `cargo clean` inside the container.

## Code review 1

Step 4, iteration 1, on the head 5f63f47. The review is `code-review-1.md`, and its first line is the verdict. No tracked file was changed but that file and this section.

### Leftovers of code review 1

These can be removed only with `rm`, which no session of the loop runs. They are left in place for the person:

- In the worktree, the scratch folder `target/cr1-035/`, which git ignores: `tree.tar` and the scratch copy `tree/`, with the stand-in and the seeded faults in `crates/pero-platform/src/open.rs`, one changed line in `crates/pero-platform/src/lib.rs` and the scratch target `tests/acceptance/tests/cr035_matrix/`, whose build output was removed with `cargo clean`; the six container scripts under `linux/`; the two documents of 135 as rebuilt from main, under `amend/`; the outputs of the runs under `out/`. The outputs hold paths of temporary folders of this machine; none of them is committed.
- On the Docker volume `pero-linux-ext4`: the folder `cr1-035` with the folder `tmp`, which holds 561 small temporary folders of test cases. They are a mistake of this review. In the second container run a seeded fault that keeps handles open used up the 1024 descriptors of the test process, and the temporary folders of the cases that ran after it could not be removed by their own cleanup. The third run, with a limit of 65536 descriptors, left none: the folder held 561 entries before it and 561 after it.
- On the Docker volume `pero-linux-target-137`: the folder `u035`, empty, cleaned with `cargo clean` inside the container in each of the three runs.

## Integration 1

Step 5, iteration 1. First, `origin/main` at 630e6e6 was merged into the branch (merge commit d49b35f, no conflict), and that tree was tested. The report is `integration-1.md`, and its first line is the verdict. No tracked file was changed except that file and this section.

### Leftovers of integration 1

Only `rm` could remove these, and no session of the loop runs it. They are left in place for the person:

- In the worktree, the scratch folder `target/it1-035/`, which git ignores. It holds the two repeat scripts, the two container scripts under `linux/`, and the outputs of every run under `out/`. The outputs contain paths of temporary folders on this machine; none of them is committed.
- On the Docker volume `pero-linux-ext4`: the folder `it1-035` with an empty folder `tmp`.
- On the Docker volume `pero-linux-target-137`: the folder `u035`, empty, cleaned with `cargo clean` inside the container.

## Publish

Publish, attempt 1. No code and no test was changed. This section is the last commit before the push. What follows it (the push, the pull request, the check on Linux, the one run of `check-macos` by V2 of section 13) is in the report of the publish session to the main session and not in this file, because nothing is committed after the push.

All on the Mac of the loop (macOS 27.3.1, build 26C91, 12 processors), in the worktree. The outputs are in `target/publish-035/` of the worktree, which git does not track.

| Step | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero`; `df -h /System/Volumes/Data` | No such folder. 61 GiB free |
| 2 | `git fetch origin`; `git merge --no-edit origin/main` | The branch was at `9707c30`, main at `3746d9f` (one commit ahead of the `630e6e6` that the branch held: task 159). The merge was clean, by the strategy `ort`, with one file merged by git itself (`docs/open-questions.md`). The merge commit is `b889754` |
| 3 | `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, alone and first (`case67.log`) | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out` |
| 4 | `scripts/check.sh`, once, whole (`check.log`) | Exit code 0, `==> all checks passed`. 86 lines that start with `test result: `; in all 4249 passed, 0 failed, 0 ignored. The unit tests of `pero-platform`: `test result: ok. 122 passed; 0 failed`. The target `platform_open`: `test result: ok. 31 passed; 0 failed`. The target `platform_open_slash`: `test result: ok. 6 passed; 0 failed` |
| 5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.log`) | Exit code 0, no line that starts with `warning` or `error` |
| 6 | `git diff --exit-code 97d2a6281d60afacbefad72317f11784d9ef783e HEAD -- tests/acceptance/tests/platform_open_slash/` | Exit code 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` names the six added files of `tests/acceptance/tests/platform_open_slash/` and nothing else |
| 7 | `git diff origin/main...HEAD`, written to `branch.diff` and searched | No added line holds a home folder, a path of the worktree or of the checkout, a temporary folder of a user of this machine, a user or account name, an `@` sign or an email address. So no file was changed for this step. What stays: `~/.pero` as the name of what was checked, and the names and paths inside the containers |

The six lines of `platform_open_slash` in the check, in every staging (`plain`, `mode`, `name`) the same counts:

```text
platform_open_slash: case 1, staging <s>: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
platform_open_slash: case 6, staging <s>: 200 rounds; open(l/, R): 200 refused by the system, 0 refused by the function; open(l/, F): 200 refused by the system, 0 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function
```

The head that is pushed is the commit of this section, on top of the merge `b889754`.

### Said plainly

- The three cargo calls (steps 3, 4 and 5) were given as `cd <worktree> && …`, as the role file asks, so each joined two commands.
- Nothing ran on Linux locally in this step; the `pero` binary was never started by hand.

### Leftovers of the publish

In the worktree, not tracked by git and removable only with `rm`: `target/publish-035/` (`case67.log`, `check.log`, `clippy-linux.log`, `branch.diff`, and after the push the body of the pull request and the log of the macOS run).
