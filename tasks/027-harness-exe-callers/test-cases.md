# 027-harness-exe-callers: test cases

25 cases: 2 H, 1 D, 13 C, 2 S, 7 R. The statements are those of `spec.md`, section 6. Line numbers of `tests/acceptance/src/exe.rs` are those of the file with `frozen-change.diff` applied to main `630e6e6`.

**Kinds.**

- **H**: a unit test of the harness library, in the module `tests` at the end of `tests/acceptance/src/exe.rs`. Both are tests of 020 that move there word for word (specification, section 8). They are in `frozen-change.diff`; the acceptance test author applies them and does not write them anew. They are frozen with the file.
- **D**: the documentation test of the library, in the comment of `pero_exe`. It is in `frozen-change.diff` too, and frozen with the file.
- **C**: a command, with what it must show. Who runs it is named in the case.
- **S**: a seeded fault. The code reviewer makes it in a scratch copy of the branch under `target/` (a `git archive` of the branch unpacked there, with its own build folder), never in the tree of the worktree, and takes it out again. It shows that a test of this task can fail.
- **R**: a point that is read in review.

**Which are acceptance tests, and which are left to unit tests.** The task has no developer and no product code, so no case is left to a developer’s unit tests. It adds no test target either: a target cannot hold “this does not compile”, and the other two tests name a function that a target can no longer name. So the three tests of the task (the cases 1 to 3) are tests of the harness library, and the acceptance test author adds them by applying the diff.

**No case starts the `pero` binary outside the harness.** Case 1 builds a command and starts nothing. Case 2 runs the binary with `--version` through `Sandbox::run`, as the case did in the test file. Case 3 is not compiled. The seeded faults start nothing. Nobody runs the binary by hand (W6).

## H and D: the tests of the library

| # | Kind | Starting state | Action | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 1 | H | `let sb = Sandbox::new()` | `let command = sb.command(&["daemon"]);`, not started | `Path::new(command.get_program())` equals `pero_exe()`. The test is `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program`; its assertion is line 160 of `tests/skeleton/harness.rs` of main, character for character | M3, G4 |
| 2 | H | None | `let p = pero_exe(); let q = pero_exe();`, then a `Command` on `p` with the argument `--version`, run with `Sandbox::run` of a new sandbox | `p` is absolute, is a file and has the file name `pero`; `q` equals `p`; the run ends with the code 0. The test is `exe::tests::case_39_the_executable_is_built_once_and_runs`; its name and its body are those of the lines 318 to 332 of `tests/skeleton/harness.rs` of main, character for character but for the indentation | M3, G4 |
| 3 | D | None | The compiler is given the one line `use pero_acceptance::pero_exe;`, as a code block marked `compile_fail` in the comment of `pero_exe` | The line does not compile, so the test passes. The test program names it `tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail` | G1, G2, G3 |

## C: commands

Each is run in the worktree of the task, as a user that is not root, with a time limit, and its output goes to a file.

| # | Kind | Who | Command | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 4 | C | Everybody, as the first command on a tree on which the whole check has not run | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone | 1 passed | W4 |
| 5 | C | Author, integration tester | `cargo test -p pero-acceptance --lib` | 10 passed: the eight of main (the cases 44 to 46 of 020 in `daemon::tests` and 69 to 73 of 233 in `prune::tests`) and the two tests of the cases 1 and 2 in `exe::tests` | M3, M5, K3 |
| 6 | C | Author, integration tester | `cargo test -p pero-acceptance --doc` | 1 passed, the test of case 3 | G3, M5 |
| 7 | C | Author, integration tester | `cargo test -p pero-acceptance --test skeleton` | 42 passed. No test has `case_39` in its name. `harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment` is among them | M1, M2, M5, K3 |
| 8 | C | Author, integration tester | `cargo test -p pero-acceptance --test wrapper_run`, then `--test ops_wire_prune` | 22 passed and 47 passed, as on main. With `skeleton` these targets go through the three files of the library that call the function: `sandbox.rs`, `wrapper.rs` and `prune.rs` | G4, K1, K3 |
| 9 | C | Author | Before the diff is applied and after it: `cargo test -p pero-acceptance --no-fail-fast`, each into a file. From each file take the lines that begin with `test ` and end with `... ok`, `... FAILED` or `... ignored`, and sort them | No line names a failure. The second list is the first without one line, `test harness::case_39_the_executable_is_built_once_and_runs ... ok`, and with three lines more: the two tests of the cases 1 and 2 and the documentation test of case 3. Every other line stands in the second list as often as in the first. On a tree that has main `630e6e6` the design counted 3095 names before and 3097 afterwards; on another base, such as the branch as it was made from `dcafbb5` or a tree with a later main, the two numbers are others and the four differences are the same | K3, W3 |
| 10 | C | Code reviewer | `git apply --check --reverse tasks/027-harness-exe-callers/frozen-change.diff`, and `git diff --numstat main...HEAD -- tests/acceptance` | The first passes. The second names four files and no other, with these numbers: `src/exe.rs` 47 and 1, `src/lib.rs` 0 and 1, `src/prune.rs` 6 and 4, `tests/skeleton/harness.rs` 7 and 24 | W1, W2, K1, K2 |
| 11 | C | Author; publish session after the update with main | `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | Ends with 0. Every target of the acceptance crate is built, so no test file of the tree names the function, and no import of the changed test file is left unused | G2, M4 |
| 12 | C | Author on the day of the change; publish session after the update with main | On the branch: `git grep -n pero_exe -- tests/acceptance/tests crates scripts`, and `git grep -n pero_exe -- tests/acceptance/src`. With `main` and every local task branch as the ref: `git grep -n pero_exe <ref> -- tests/acceptance/tests crates scripts` | On the branch the first search finds nothing. The second finds `exe.rs` (lines 18, 20, 90, 103, 109 and 110), `prune.rs` (36, 92 and 608), `sandbox.rs` (17 and 195) and `wrapper.rs` (24 and 35), and no other file. On a ref that does not have this task the third search finds `tests/skeleton/harness.rs` and no other file. Another file is reported to the main session: after the merge of this task its target does not build | M4, W5 |
| 13 | C | Author, code reviewer, integration tester, publish session | `scripts/check.sh`, after case 4 | Green | K4 |
| 14 | C | Integration tester | On Linux in a container, as an ordinary user, as the integration runs of 230 and 233 were made: the commands of the cases 4 to 8 | All pass, with the counts of those cases | K3; specification, section 16 |
| 15 | C | Publish session | The check of the pull request on Linux | Green | K4 |
| 16 | C | Main session | When step 2a ends, and before the merge: `git diff --exit-code <recorded commit> HEAD --` with the four files of the specification, section 10, and `git diff --stat main...HEAD -- tests/acceptance` | The first ends with 0. The second names the four files and no other | W1, K1; `CLAUDE.md`, “Tests” |

## S: seeded faults

| # | Kind | The fault, in a scratch copy | Command | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 17 | S | In `tests/acceptance/src/exe.rs` the function is `pub fn pero_exe()` again, and `tests/acceptance/src/lib.rs` has the line `pub use exe::pero_exe;` again | `cargo test -p pero-acceptance --doc` | The test of case 3 fails, with the text “Test compiled successfully, but it’s marked `compile_fail`” | G1, G3 |
| 18 | S | A new file `tests/acceptance/tests/<a name>/main.rs` with the line `use pero_acceptance::pero_exe;` and one test whose body is `let _ = pero_exe();` | `cargo test -p pero-acceptance --test <that name> --no-run` | The target is not built. The compiler reports the import as unresolved; on the pinned toolchain that is `error[E0432]`, “no `pero_exe` in the root”. Nothing is started | G2 |

The design ran both, and two more trees for the documentation test (specification, section 7).

## R: reading

| # | Kind | What is read | Expected | Statement |
| --- | --- | --- | --- | --- |
| 19 | R | The lines that `frozen-change.diff` removes from `tests/skeleton/harness.rs`, against the lines that it adds to `src/exe.rs` | The assertion of case 37 and the 14 lines of the body of case 39 are the same characters in both places, but for four more spaces in front of each line that is not empty. The test of case 39 has the same name. The unit test of case 37 has the two statements in front of its assertion that the case has in the test file | M1, M2, M3 |
| 20 | R | `tests/skeleton/harness.rs` after the change | Case 37 has every line it had but line 160. No assertion but that one and those of case 39 is gone from the file. `std::process::Command` had no user but case 39, and `std::path::Path` still has users | M1, M2, M4 |
| 21 | R | `src/exe.rs` and `src/lib.rs` after the change | The function is `pub(crate)`, and nothing else of its signature or of its body differs. The lines between the function and the module of tests are those of main. `lib.rs` differs by the one line, and it has `mod exe;` and no `pub use` of that module | G1, G4 |
| 22 | R | The public items of the library | None returns the path or the folder of the binary as a path or as a text. The task adds no public item | G5 |
| 23 | R | The module comment of `src/prune.rs` | Only the lines 34 to 37 of main differ, and they are comment lines. What they say is so: the library gives a test no function for the path; a path from `Command::get_program`, from `std::env::current_exe()` or written out is refused by no code | K2 |
| 24 | R | The three tests of the task | None starts a process but case 2, and that one through `Sandbox::run`. None reads a path off a command but case 1, which is inside the library and only compares it. Nothing sleeps, reads the time or uses the network; there is no `unsafe` and no `cfg(target_os)` | W6; `CLAUDE.md`, “Code rules” |
| 25 | R | The comments that the diff adds: of the function, of the module of tests and of its two tests, and the header of the test file | Each says what is so after the change. The header names the cases that the file still holds, 33 to 38, 40, 41 and 43, and where case 39 and the assertion are. No file under `tests/acceptance/tests/` holds the text `pero_exe` | G3, M4 |

## Coverage

| Statement | Cases |
| --- | --- |
| G1 | 3, 17, 21 |
| G2 | 3, 11, 18 |
| G3 | 3, 6, 17, 25 |
| G4 | 1, 2, 8, 21 |
| G5 | 22 |
| M1 | 7, 19, 20 |
| M2 | 7, 19, 20 |
| M3 | 1, 2, 5, 19 |
| M4 | 11, 12, 20, 25 |
| M5 | 5, 6, 7 |
| K1 | 8, 10, 16 |
| K2 | 10, 23 |
| K3 | 5, 7, 8, 9, 14 |
| K4 | 13, 15 |
| W1 | 10, 16 |
| W2 | 10 |
| W3 | 9 |
| W4 | 4 |
| W5 | 12 |
| W6 | 24 |

G5 is held by reading alone: no test can say that a library has no function of some kind.

## Notes for the acceptance test author

- The tests of this task are in the diff. Apply it from the root of the worktree with `git apply tasks/027-harness-exe-callers/frozen-change.diff` and write no other line under `tests/acceptance/` (W2). On a branch that has main `630e6e6` every hunk lands without an offset; on the branch as it was made from `dcafbb5` two hunks land three lines and one line higher.
- The run “before” of case 9 is made before the diff is applied, and case 4 comes before both runs.
- `cargo fmt --all -- --check` passed on the applied diff in the run of the design. If the formatter or the linter of your run wants another line, do not change it: say so in `notes.md`, and the line goes through a specification review (specification, section 10).
- The two unit tests carry the numbers of their cases of 020, 37 and 39, not numbers of this document: they are those cases.
- In `notes.md`, list the three tests by the names of the cases 1 to 3, and say that `harness::case_39_the_executable_is_built_once_and_runs` is gone from `skeleton`.
