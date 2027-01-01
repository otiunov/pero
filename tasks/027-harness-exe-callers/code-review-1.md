Verdict: approved

# 027-harness-exe-callers: code review 1

Reviewed: the local diff between main `07828a7` and the head of the task branch, commit `053d957` (`git diff main...HEAD`), on the freeze `af685bb`. Eleven files: the four harness files under `tests/acceptance/`, the six files of the task folder, and the section of the task in `docs/open-questions.md`. The task has no step 3: the acceptance test author applied `frozen-change.diff` as design review 2 approved it, and this review reads that the branch holds exactly that change and that it does what `spec.md` says.

No finding of the levels P0, P1 or P2 is open. Three findings of the level P3 are listed for the backlog. None asks for a line of this task and none is a finding against the diff, so nothing goes back to the design.

`scripts/check.sh` is green in the worktree: exit 0, `==> all checks passed`, 4 251 tests passed, 0 failed, 0 ignored. Both seeded faults fail as `test-cases.md` expects, and the four forms of naming the function of finding F9 give four errors in one build. Nothing ran on Linux: that is case 14, the integration tester’s.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. The documentation test has no counterpart that must compile.** `tests/acceptance/src/exe.rs`, lines 17 to 19; G3 and the second limit of section 15 of `spec.md` (“A `compile_fail` test passes on any error of its one line”). The block is the only documentation test of the whole workspace: in the check the thirteen other libraries report `running 0 tests`. So no run of the check shows that a documentation test of this library resolves the crate `pero_acceptance` at all, and a build in which it did not would let the test pass while the name is public. What shows it is the seeded fault of case 17, which the design, design review 2 and this review each ran by hand, on macOS. At this head the one error of the line is the right one (ruling 4). Nothing is asked of this task. A second, ordinary block that imports a name the library does export, such as `use pero_acceptance::Sandbox;`, would make every check show it; that is a line of a frozen file and belongs with F10 of design review 2, for the day `src/exe.rs` is opened again.

2. **P3. F10 of design review 2 is now shown by a run, and one sentence of the comment says a little more than the test holds.** `tests/acceptance/src/exe.rs`, lines 14 and 15 (“The test below fails when the name is public again”); G3; `design-review-2.md`, F10, which says “not run”. In the scratch copy, with `pub mod exe;` in `lib.rs` and the function `pub`, the documentation test passed and a test file that names `pero_acceptance::exe::pero_exe` was built. The test holds the name in the root of the library, which is what G3 states, and not every way in which the name can become public. That tree takes two changed lines in two frozen files, so a specification review, and case 21 reads `mod exe;`. Nothing is asked of this task; the second block that F10 proposes would hold it.

3. **P3. The text with which an author of a later task starts does not say it.** `tests/acceptance/src/lib.rs`, lines 5 to 22; the last paragraph of section 7 of `spec.md`, D7 and A4. The change is stated in three texts of the harness, as the specification asks: the comment of the function (`src/exe.rs`, lines 12 to 15), the fifth way of WT1 in the module comment of `src/prune.rs` (lines 34 to 40), and the header of `tests/skeleton/harness.rs`. The module comment of `lib.rs`, which holds the “Rules for every task that uses it”, is unchanged. Its rule “Start `pero` only through `Sandbox`” still says the right thing, but for the interface it points to section 5.8 of `tasks/020-skeleton/spec.md`, which lists `pub fn pero_exe()` (line 389) and is not amended. An author who follows that pointer writes the import and the build stops with E0432, whose text names no rule; a search for the name then leads to the comment of the function, which rustdoc does not show for a private item. The price is one failed build and one search, and nothing is started, which is what the task is for. Nothing is asked of this task: a sentence in `lib.rs` is a line of a frozen file. Until one is written, the main session can hand the notes of section 12 (“A test file of yours cannot name `pero_exe`”, and what follows it there) to the acceptance test authors of 231, 232, 300 and 301.

## Rulings on the five points

### 1. The cases of the code reviewer

| Case | What was done | Result |
| --- | --- | --- |
| 4 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first in the worktree | 1 passed |
| 10 | `git apply --check --reverse tasks/027-harness-exe-callers/frozen-change.diff`; `git diff --numstat main...HEAD -- tests/acceptance` | The first passes. The second names four files and no other: `src/exe.rs` 47 and 1, `src/lib.rs` 0 and 1, `src/prune.rs` 6 and 4, `tests/skeleton/harness.rs` 7 and 24. The reverse check finds every added line and every context line of the diff in the tree, and the numbers leave room for no other line, so the four files are main with the diff applied. The diff at the head is the git object `819ca4a52a38`, the one that design review 2 approved at `9cb1c89`. `git diff --exit-code af685bb HEAD -- tests/acceptance` ends with 0 |
| 13 | `scripts/check.sh`, whole, once, after case 4 | Exit 0, `==> all checks passed`. 86 `test result:` lines (72 test programs and the documentation tests of 14 libraries), 4 251 passed, 0 failed, 0 ignored. The steps of the formatter and of the linter are clean |
| 17 | Scratch copy: the function `pub` and `pub use exe::pero_exe;` back in `lib.rs`; `cargo test -p pero-acceptance --doc` | The test of case 3 fails: “Test compiled successfully, but it’s marked `compile_fail`.” Before the fault, in the same copy: 1 passed |
| 18 | Scratch copy as the task leaves it: a new target `tests/acceptance/tests/cr1_probe/main.rs` with `use pero_acceptance::pero_exe;` and one test whose body is `let _ = pero_exe();`; `cargo test -p pero-acceptance --test cr1_probe --no-run` | Not built: `error[E0432]: unresolved import pero_acceptance::pero_exe`, “no `pero_exe` in the root”. Nothing was started. With the fault of case 17 still in the copy the same file was built, so the error comes from the missing export and from nothing else in the file |
| F9 | The same target with the four forms of G2, each in a module of its own so that no failed import stands in for another name; one build with `--no-run` | Four errors, one for each form: the import, E0432; the full path `pero_acceptance::pero_exe()`, E0425 “cannot find function `pero_exe` in crate `pero_acceptance`”; the bare name behind `use pero_acceptance::*;`, E0425 “cannot find function `pero_exe` in this scope”; the path through the module, E0603 “module `exe` is private”. They are the messages of the table of section 7 |
| 19 | Read, and compared by machine: the diff of the four files with `--color-moved=plain --color-moved-ws=allow-indentation-change` | The removed assertion of case 37 and every removed line of case 39 (the attribute, the line of the function, the 14 lines of the body, the closing line) are marked as moved, each with its counterpart in `src/exe.rs`. New and not moved in `src/exe.rs`: the comments, the attribute and the head of the module with its two imports, the name of the unit test of case 37, and `let command = sb.command(&["daemon"]);`, which stays in the test file and is written once more. The test of case 39 has the same name |
| 20 | Read: `tests/skeleton/harness.rs` at the head against main | Case 37 has every line but line 160 of main. The 24 removed lines are the two of the header, the import of `Command`, the two lines of the import list, the assertion, and the 18 lines of case 39. `std::process::Command` had the one user of line 329 of main; `std::path::Path` is still used in line 173 |
| 21 | Read: `src/exe.rs` and `src/lib.rs` | `pub(crate) fn pero_exe() -> &'static Path`, with the signature and the body of main. The lines 24 to 87, between the function and the module of tests, are the lines 15 to 78 of main. `lib.rs` differs by the one line, has `mod exe;` and no `pub use` that names `exe` |
| 22 | Read: every `pub` item of `tests/acceptance/src/` and the 11 lines of exports of `lib.rs` | No public function, constant or field gives the path or the folder of the binary as a path or as a text. `Sandbox::command` gives a `Command`, `launcher` a `Launcher`, `PruneCall::run` starts the process itself. The task adds no public item and takes one away |
| 23 | Read: the hunk of `src/prune.rs` | The lines 34 to 37 of main became six, all of them lines of the module comment. Line 38 of main is untouched, and so are the import and the call, the lines 92 and 608 at the head. What the six lines say is so: case 18 and the four forms show that a test file which names the function is not built, and the three other ways are open, as section 9 says |
| 24 | Read: the three tests | Case 1 builds a command and starts nothing. Case 2 starts `pero --version` through `Sandbox::run`, behind the refusal of `HeldChild::spawn` as before. Case 3 is not compiled. No sleep, no reading of the time, no network, no `unsafe`, no `cfg(target_os)`; the files of a test are in the temporary folder of its `Sandbox` |
| 25 | Read: the comments that the diff adds | Each says what is so after the change, with the one sentence of finding 2. The header names the cases 33 to 38, 40, 41 and 43, which are the nine tests of the file, and says where case 39 and the assertion are. No file under `tests/acceptance/tests/` holds the text `pero_exe`. A remark and no finding: the first line still gives the statements as “H1 to H6”, and H3 has its one case in `src/exe.rs` now; the sentence behind it says so |

The cases 5, 6 and 7 are the author’s and the integration tester’s. They ran here once more, alone, as the main session asked: the library 10 passed, with `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program` and `exe::tests::case_39_the_executable_is_built_once_and_runs`; the documentation test 1 passed, named `tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail`; `skeleton` 42 passed, with `harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment` and no name that holds `case_39`. These are the counts of M5.

W1 holds: outside `tests/acceptance/` the branch changes the task folder and adds the one section `## 027-harness-exe-callers` to `docs/open-questions.md`, 15 lines. Nothing under `crates/`, `scripts/` or `.github/`, no manifest, no lock file, not `clippy.toml`, not `CLAUDE.md`. The merge `be4848a` left no difference from main in any of them. The commit messages carry no co-author line, and the committed files hold no path of a machine.

### 2. The moved assertions say what they said in the test file of 020

- **The same characters.** Case 19 above: the assertion of case 37 and the whole of case 39, but for the indentation.
- **The same function.** The unit tests call the function that the test file called through the export, with the same stored path. The library has `cfg(test)` on its three modules of tests and nowhere else, and no attribute of the crate, so a unit test sees the harness that a test target sees.
- **Case 37.** Of H5 of 020, the program of the command is held by the unit test, and the arguments and the seven variables by the test file, each on a command of the same form, `Sandbox::new()` and `sb.command(&["daemon"])`. No assertion of the case looked at two of these together, so the split loses nothing.
- **Case 39.** “Built once” is asserted inside one process, as before. The run of `--version` goes through the same `Sandbox::run`; its command is built on the path and inherits the environment of the test, as it did in the test file, and it is now built inside the library.
- **Both run in every check.** `scripts/check.sh` runs `cargo test --workspace`, which runs the unit tests and the documentation tests of the library, and the manifest of the crate does not turn documentation tests off. In the log of the check both names stand in the test program of the library and the documentation test in `Doc-tests pero_acceptance`. A remark for whoever changes `scripts/check.sh`: `cargo test` with `--all-targets` runs no documentation tests.
- **What is different** is what section 15 says: somebody who runs `--test skeleton` alone no longer runs case 39.

Nothing that 020 froze is weakened or lost. I seeded no fault for the two moved tests: their text is that of 020, and design review 2 saw the assertion of case 37 fail in its new place.

### 3. Who still needs the export

**In the tree, nobody.** `git grep -n pero_exe HEAD -- tests/acceptance/tests crates scripts` finds nothing. Under `tests/acceptance/src` the name stands in the lines that case 12 expects: `exe.rs` 18, 20, 90, 103, 109 and 110; `prune.rs` 36, 92 and 608; `sandbox.rs` 17 and 195; `wrapper.rs` 24 and 35. The three callers import `crate::exe::pero_exe`. No other crate of the workspace depends on `pero-acceptance`. The linter of the check builds every target of the workspace and ended with 0.

**The other local branches,** `git grep -n pero_exe <ref> -- tests/acceptance/tests crates scripts`:

| Ref | Commit | Where the name stands | What the branch changes under `tests/acceptance/` against main | Trial merge with this head |
| --- | --- | --- | --- | --- |
| `main` | `07828a7` | `tests/skeleton/harness.rs` 13, 160, 319 and 320 | | |
| `task/036-platform-walk-bound-macos-26` | `d420bbc` | As main, which is main’s own text | Two files of the target `platform_walk` | Clean |
| `task/037-platform-mode-slash-macos-26` | `a91f126` | As main | The seven files of the new target `platform_mode_slash` | Clean |
| `task/201-engine-retries-check` | `04cfc11` | As main | The eleven files of the new targets `engine_retries` and `engine_retries_real` | Clean |
| `task/231-ops-system-space` | `89da1bb` | As main | Nothing | Clean |

None of the four branches changes one of the four files of this task, a file of `tests/acceptance/src/` or the manifest of the crate. In each of the four merged trees (`git merge-tree`, which changes no branch and no worktree) the same search finds nothing.

**What a branch that merges after 027 meets:** nothing to do. It gets the four files with its next update from main, at the latest in its publish session, without a conflict. No test file of its own names the function, so its targets build; that is reasoned from the search, and the merged trees were not built. A test file that is written later and names the function stops at the build with the first message of case 18, before anything is started.

Not looked at: work that is not committed in the other worktrees. W5 repeats the search at the publish.

### 4. The code rules, and whether the documentation test can pass for a wrong reason

**The code rules.** The changed lines of code are one keyword of visibility, one removed export and two tests. The `unwrap` of case 39 stands in a module under `cfg(test)`, in a crate of test code. No `unsafe`, no `cfg(target_os)`, no reading of the time, no sleep, no network; comments in English; no dependency and no manifest. The formatter and the linter with warnings as errors are steps of the check and passed.

**Which error makes the block fail to compile.** Exactly one, and it names the name: with the mark `compile_fail` taken off in the scratch copy, the documentation test failed with `error[E0432]: unresolved import pero_acceptance::pero_exe`, “no `pero_exe` in the root”, and no other error. The crate itself resolves in a documentation test, because with the export back the same block compiles (case 17). So at this head the test passes for the reason it is there for.

**Whether another error could hide a regression.** The test is not bound to an error code, so every error of its line passes it. What could stand in for the right one:

- The two ways that section 15 names: the crate gets another name, or the function is renamed and exported under the new name. Each is a change of a frozen file.
- An attribute of the crate that makes a lint an error in documentation tests, of the form `#![doc(test(attr(deny(…))))]`: the import is unused, so the block would not compile although the name is public. The library has no attribute of the crate today, and such a line would be a change of the frozen `lib.rs`.
- A build of the documentation tests in which the crate does not resolve. Nothing in the check would show it; this is finding 1.

Not an error but a tree that the test does not see: the path through the module, finding 2. With the function `pub` and not exported the test passes, and rightly, as section 7 says.

### 5. Where a later author reads the change

It is stated in the harness’s own documentation in the three places that the specification names: the comment of the function says that the harness gives a test no function for the path, what a test uses in its place, and points to WT1; the fifth way of WT1 in the module comment of `src/prune.rs`, which is the text of that rule for every test, says what the library no longer gives and what no code refuses; the header of the frozen test file of 020 says where its two assertions went. All three are true at this head. The module comment of `lib.rs` does not state it, and its pointer to section 5.8 of 020 leads to a list that still has the function; this is finding 3, and the design chose it (D7, A4) with the approval of design review 2.

## What was run

macOS 27.3.1 (Darwin 27.3.0, arm64), an ordinary user, rustc 1.101.0. Each `cargo` command of this review outside the check had `--offline` and a manifest path, and each test command `--locked`; the output of every run went to a file below `target/cr1-027/logs/`, which git ignores. At most one test program ran at a time.

In the worktree, in this order:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole: the numbers of case 13.
- `cargo test -p pero-acceptance --lib`: 10 passed. `--doc`: 1 passed. `--test skeleton`: 42 passed.

In a scratch copy, `target/cr1-027/ws/`, a `git archive` of the head with its own build folder, after the check had ended:

| Log | The tree | Command | Result |
| --- | --- | --- | --- |
| `s0-doc-baseline.log` | As the task leaves it | `--doc` | 1 passed |
| `s17-doc-seeded.log` | The fault of case 17 | `--doc` | Failed: “Test compiled successfully, but it’s marked `compile_fail`.” |
| `s18-probe-with-export.log` | The fault of case 17, and the target of case 18 | `--test cr1_probe --no-run` | Built; nothing run |
| `s18-probe.log` | As the task leaves it, and the target of case 18 | `--test cr1_probe --no-run` | Not built: E0432 |
| `f9-four-forms.log` | As the task leaves it, and the four forms | `--test cr1_probe --no-run` | Not built: E0432, E0425, E0603, E0425 |
| `p4-doc-without-mark.log` | The mark `compile_fail` taken off | `--doc` | Failed with the one error E0432 |
| `f10-doc-pub-module.log` | `pub mod exe;` and the function `pub`, no export in the root | `--doc` | 1 passed |
| `f10-probe-pub-module.log` | The same, and a target that names `pero_acceptance::exe::pero_exe` | `--test cr1_probe --no-run` | Built; nothing run |
| `clean.log` | | `cargo clean` with the build folder of the scratch copy | 6 995 files, 1.2 GiB removed |

Every fault was made in the scratch copy and taken out again. At the end its library files are those of the head (`git diff --no-index` shows nothing) and its one added file is the emptied throwaway target.

With git alone: the two commands of case 10, the object id of the diff, the freeze check, the comparison of case 19, the searches and the four trial merges of ruling 3, the search for another crate that depends on `pero-acceptance`.

The `pero` binary was never started by hand. It ran only inside tests of the harness, in the worktree. No test of the scratch copy was run: its documentation test is compiled only, and its target was built with `--no-run`.

`ls -d ~/.pero` at the start, after case 67, after the runs in the worktree and at the end: no such file or directory, each time. `df -h /System/Volumes/Data`: 45 GiB free before the check and before the scratch build. `pgrep -fl` for `pero wrapper` and `pero daemon` at the start, after the runs in the worktree and at the end: nothing. No `rm`, no `kill`, no push, no pull request, no workflow started; no branch switched; no other worktree touched; nothing written into the scratch folders of the earlier sessions.

## Not run

- Nothing on Linux, in a container or on GitHub. Case 14 is the integration tester’s and case 15 the publish session’s.
- The whole acceptance crate on its own, and the comparison by names of case 9: the author’s. The check of this review ran every test of it.
- `--test wrapper_run` and `--test ops_wire_prune` alone (case 8): they ran inside the check.
- The merged trees of ruling 3 were not built.
- No fault was seeded for the two moved tests (ruling 2), and the second and the fourth tree of the table of section 7 were not run again.
- Work that is not committed in the other worktrees was not looked at.

## Leftovers

The build output of the scratch copy was cleared with `cargo clean`; its build folder `target/cr1-027/build/` is gone. What only `rm` could remove stays, 55 MB below `target/cr1-027/` of the worktree, ignored by git, and goes with the worktree:

- `target/cr1-027/ws.tar` and `target/cr1-027/ws/`: the scratch copy of the head with the emptied throwaway target `tests/acceptance/tests/cr1_probe/`;
- `target/cr1-027/logs/`: fifteen logs, 0.4 MB.

They are recorded here and not in `notes.md`, because this session was told to change no other document. The build output of the worktree in `target/debug/` was left for the integration run. The check wrote `crates/pero-dashboard/ui/node_modules/` and `crates/pero-dashboard/pages/dist/` again, both ignored by git. The four trial merges wrote their trees into the object store of the repository, where nothing refers to them; git removes such objects by itself.

No file of the worktree’s own source tree was changed but this one.
