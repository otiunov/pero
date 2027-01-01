Verdict: approved

# 027-harness-exe-callers: design review 2

Reviewed: `spec.md`, `test-cases.md`, `frozen-change.diff` (git object `819ca4a52a38`), `notes.md` and the section `## 027-harness-exe-callers` of `docs/open-questions.md`, at `9cb1c89`. Judged against main `3746d9f`. While the review ran, 035 was merged and main became `07828a7`; the four harness files are the same there. This review is also the specification review of the change of four frozen files. I applied the diff in a scratch copy of main `3746d9f` and ran it there, compared the moved lines by machine, seeded the two faults of the design and one of my own, and repeated the search for callers. “What was run” has the commands.

Both blocking findings of review 1 are resolved, and the six minor ones are taken. The rewritten design is the small form that review 1 asked for, it says exactly what it holds and what it does not, and everything it reports of its own runs I found to be so. There is no finding at P0, P1 or P2. Three P3 findings are for the backlog; none asks for a change of the diff.

**What this verdict approves.** The seven hunks of `frozen-change.diff` as they stand at `9cb1c89`, and no other line under `tests/acceptance/`. The acceptance test author may apply them.

## The findings of review 1

| Finding | State | Where |
| --- | --- | --- |
| F1 (P2), the list at run time | Resolved | D1 to D5, G1 to G5, M1 to M5, sections 5 and 8. `pero_exe` is `pub(crate)`, `lib.rs` loses its export, one assertion of case 37 and the whole of case 39 of 020 stand in unit tests of the library, and one `compile_fail` documentation test holds the name. Built and run here |
| F2 (P2), the method for the `PATH` of a step | Resolved | No hunk touches `src/sandbox.rs`. Section 12 keeps the text as a proposal “approved by nobody”, with the advice of F2 for 231 |
| F3 (P3), the head says more than the design holds | Taken | The title and the first lines say what the task holds, the function, and what it does not, the path; D8 |
| F4 (P3), section 11 was stale | Taken | Searched again on `630e6e6`, with a note on `3746d9f`. It is one merge old again; point 4 has my search |
| F5 (P3), the one return to design | Taken | Section 10, “Findings after step 2a”: another harness line goes through a `test-change-N.md` and does not use the return up |
| F6 (P3), nobody shows that the tests can fail | Taken | Section 10, step 4; the cases 17 and 18 |
| F7 (P3), the copy of `exe.rs` | Taken | Section 9 has the row, and it says that the copy not building as two lines is a side effect and no guard |
| F8 (P3), only for the list | Falls with the list | Its point (c) is kept as case 14, a duty of the integration tester |

## Findings of this review

None at P0, P1 or P2.

### P3, for the backlog

- **F9 (P3). Of the four forms of G2, only the import has a case.** Specification: G2 and section 7; `test-cases.md`, “Coverage”, row G2 (the cases 3, 11 and 18, which all use `use pero_acceptance::pero_exe;`). Rule: `CLAUDE.md`, “Tests”: the tests are written from the specification, so a statement is the measure of its cases. The full path, the bare name behind a glob and the path through the module were run by the design (its log `probe-names-1.log`, read: E0425, E0425 and E0603) and follow from G1 by the rules of visibility, and case 21 reads G1. No frozen line has to change for this: the code reviewer can write the four lines of section 7 into the throwaway target of case 18 and see four errors in one build.
- **F10 (P3). The documentation test holds the name in the root of the library and not the path through the module.** Specification: G3 and section 15, “Limits”, which names two trees that the test does not tell apart. A third is not named: with `pub mod exe;` in `lib.rs` and the function `pub`, the test still passes while `pero_acceptance::exe::pero_exe()` compiles (by the rules of visibility; not run). Rule: `CLAUDE.md`, “Tests”: it takes two changed lines in two frozen files, so a specification review, and case 21 reads `mod exe;`. Nothing is asked of this task. If `src/exe.rs` is opened again for another reason, a second block with `use pero_acceptance::exe::pero_exe;` would hold it.
- **F11 (P3). `notes.md` holds two sets of instructions.** The sections “For the acceptance test author” and “For the main session” of iteration 1 stand above those of iteration 2 and are no longer so: “run case 19 alone” (it is case 4 now, and case 19 is a reading case), the word `track_caller`, a freeze of five files. The sentence that says they are a record is at the head of the section of iteration 2, below them. Rule: `CLAUDE.md`, “Process”: a role session starts by reading its task folder. “For the board” has what the main session tells the author; no document has to change.

## Rulings

### 1. The change of the frozen files, hunk by hunk

The diff has seven hunks in four files. `git apply --numstat` gives 47 and 1, 0 and 1, 6 and 4, 7 and 24, as section 5 says. Applied here three times:

- to a scratch copy of main `3746d9f`: every hunk without an offset;
- to the four files of main alone, in a second folder: the same, and that folder is what the comparisons below were made with;
- to the four files of the branch as it stands, made from `dcafbb5`: the hunk of `lib.rs` three lines higher and the last hunk of the test file one line higher, as the design says.

On main `07828a7` the four files are byte for byte those of `3746d9f`, so the diff applies there as well. Whether the author applies it to the branch as it stands or after an update with main makes no difference to the result: a three-way merge of the two files that differ between the branch and main (`git merge-file`, with the branch as the base) ended without a conflict and gave exactly the files of main with the diff applied.

| Hunk | Changes of section 5 | What it does | May it be applied as written? |
| --- | --- | --- | --- |
| `src/exe.rs`, first | exe-1, exe-2 | `pub` becomes `pub(crate)`; nine comment lines, three of them the documentation test. The signature and the body are untouched | **Yes** |
| `src/exe.rs`, second | exe-3 | The module `tests` with the two moved tests, after the last line of the file. The lines 12 to 78 of main are untouched | **Yes** |
| `src/lib.rs` | lib-1 | The line `pub use exe::pero_exe;` leaves | **Yes.** The ruling on D5 is in point 2 |
| `src/prune.rs` | prune-1 | Four comment lines of the fifth way of WT1 become six. No line of code | **Yes.** The ruling on D6 is in point 2 |
| `tests/skeleton/harness.rs`, first | harness-1, harness-2, harness-3 | The header names the cases that the file still holds and where the others are; `use std::process::Command;` and the name `pero_exe` leave the imports | **Yes** |
| `tests/skeleton/harness.rs`, second | harness-4 | The assertion of case 37 on the program of the command leaves | **Yes** |
| `tests/skeleton/harness.rs`, third | harness-5 | Case 39 leaves | **Yes** |

With the diff applied to main `3746d9f`, `cargo clippy -p pero-acceptance --all-targets -- -D warnings` ended with 0 and without a warning, so every target of that main builds, none names the function, and no import is left unused; `cargo fmt --all -- --check` ended with 0. The line numbers that the design gives for the files afterwards are right: the documentation test at line 17 of `exe.rs`, the moved tests at 101 to 103 and 107 to 123, and the lines of test case 12.

**Does a merged frozen test change its meaning?** Two cases of 020 change their place and no test changes what it asserts. Case 37 keeps its name and every line but one; case 39 is the same test in the test program of the library. Every other test is untouched: the library (10), `skeleton` (42), `wrapper_run` (22) and `ops_wire_prune` (47) passed here on `3746d9f`, and the design’s whole run on `630e6e6` (its log `whole-1.log`, read) shows 58 test programs that ended well and no failure; its two sorted lists of names differ by the one name that is gone and the three that are new, 3095 against 3097.

One text next to the change stays as it is and stays true: the head of `tests/skeleton/main.rs` names the cases 44 to 46 as unit tests of the harness and is silent about case 39. The header of `harness.rs` says where it is.

### 2. The three rulings that section 10 asks for by name, and A7

- **D5, the line of `lib.rs` that leaves against the rule of 020: approved.** The rule (“touches this file only by the lines that declare and export that file”) keeps tasks that run at the same time from changing the same frozen lines. This line is removed once, through this review. Its one user outside the library is moved by the same diff, the three callers inside import `crate::exe::pero_exe`, and no other crate of the workspace depends on `pero-acceptance` (searched). Of the open branches, 201 and 231 have no commit of their own, so none touches the line or one next to it.
- **Section 8, the two cases of 020 that move: approved.** Point 3 has the comparison.
- **D6 and A3, the comment of the frozen file of 233: approved.** Comment lines only. What they say is so after the change, and they keep the sentence that matters, that a path from `Command::get_program`, from `std::env::current_exe()` or written out is refused by no code. No test reads a file of `tests/acceptance/src/` (searched on main `07828a7`; the tests that read source files read below `crates/` and the manifests).
- **A7 and D3, the moved tests in `src/exe.rs` and not in `src/sandbox.rs`: approved.** Review 1 left the file to the design. `exe.rs` is the file of the function that both tests name and the task changes it anyway, so `sandbox.rs` stays untouched and the freeze has four files, not five. The price is a unit test in `exe.rs` that imports `crate::sandbox::Sandbox`, which is harmless.

### 3. The moved assertions are those of 020, and nothing they assert is lost

Compared by machine: a diff between the four files of main and the same files with the diff applied, made with `--color-moved=plain --color-moved-ws=allow-indentation-change`, marks every removed line of case 39 (the attribute, the line of the function, the 14 lines of its body and the closing line) and the removed assertion of case 37 as moved, each with its counterpart in `src/exe.rs`. So they are the same characters but for the indentation. The lines of `exe.rs` that the comparison marks as new and not as moved are the comments, the name of the unit test of case 37, and `let command = sb.command(&["daemon"]);`, which stays in the test file and is written once more.

Nothing is lost:

- The assertion of case 37 stands on a command of the same form, `Sandbox::new()` and `sb.command(&["daemon"])`, and the arguments and the seven variables are asserted in the test file as before. Seeded here: with `Sandbox::command` built on another program, `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program` failed at `tests/acceptance/src/exe.rs:103`. So the assertion holds in its new place what it held in the old one.
- Case 39 asserts “built once” inside one process, as before, and runs the binary through the same `Sandbox::run`. The library has `cfg(test)` only on its three modules of tests (searched), so a unit test sees the harness that a test target sees.
- `scripts/check.sh` runs `cargo test --workspace`, which runs the unit tests and the documentation tests of the library; the manifest of the crate does not turn documentation tests off. Somebody who runs `--test skeleton` alone no longer runs case 39; section 15 says so.

### 4. The callers

`git grep -n pero_exe <ref> -- tests/acceptance crates scripts`, on main `3746d9f` and again on `07828a7`: the name stands in `src/exe.rs` 11, `src/lib.rs` 40, `src/prune.rs` 35, 90 and 606, `src/sandbox.rs` 17 and 195, `src/wrapper.rs` 24 and 35, and `tests/skeleton/harness.rs` 13, 160, 319 and 320. Nowhere else, and never under `crates/` or `scripts/`.

- `task/035-platform-open-slash-macos-26` was searched at `dc35e44` before it was merged: as main; it added one target and changed no other file of the acceptance crate.
- `task/201-engine-retries-check` and `task/231-ops-system-space` are at `630e6e6` and have no commit of their own.
- A trial merge of the task branch with main `07828a7` (`git merge-tree`, which changes no branch and no worktree) is clean.
- Work that is not committed in the other worktrees was not looked at. W5 repeats the search on the day of the change and at the publish.

### 5. The route without step 3, what section 10 asks of each role, and the seeded faults

The route fits, as review 1 ruled, and A6 records it as an assumption, which is right: `CLAUDE.md` describes no task without a developer. Against design 1 it is better in one point: the diff holds the tests too, so the review ruled on every line that will stand under `tests/acceptance/`, and the author writes none.

- **The acceptance test author** applies the diff and no other line, runs case 67 first and alone, the whole acceptance crate before and after with a comparison by the names of the tests, the library, the documentation test, the three targets, the linter, the search and the check. Nothing to add. If the formatter or the linter of the author’s run wants another line, the author does not change it and it comes back here as a `test-change-N.md`; on `3746d9f` both are clean.
- **The code reviewer** has what a review of this task needs: the lines under `tests/acceptance/` against the diff (`git apply --check --reverse` and the four pairs of numbers pin them from both sides), that no other file there changed, the reading cases, the two seeded faults, and `scripts/check.sh` after case 67.
- **The integration tester** runs the library, the documentation test, the three targets and the check on the Mac, and the same targets on Linux in a container as an ordinary user. That is what review 1 asked; the session needs a container, as those of 230 and 233 had.
- **The publish session** changes no file, repeats the search after the update with main and reports the check on Linux.
- **A finding after step 2a** goes to the author and counts toward the five rounds of code review; one that needs another harness line goes through a specification review of that line.

**The two seeded faults are the right ones.** Case 17 shows that the one new test of the task can fail, and for the right reason; case 18 shows the guarantee itself in a real target. Both run here on `3746d9f` with the diff applied: under case 17 the documentation test failed with “Test compiled successfully, but it’s marked `compile_fail`”; under case 18 the target was not built, with `error[E0432]: unresolved import pero_acceptance::pero_exe`, “no `pero_exe` in the root”, and nothing was started. The two moved tests need no fault of the code reviewer: their text is that of 020 (point 3), and one of them was seen to fail in its new place here. F9 has one thing that the code reviewer can add to case 18 without a change of the design.

### 6. The test cases

Every statement of section 6 has a case, and the coverage table is right but for F9. G5 and W6 are held by reading alone, which the document says for G5 and which is all that can hold them. Each case can fail: the cases 1 to 3 were seen to fail here under a seeded fault (the cases 1 and 3) or would fail with no binary built (case 2); the commands have counts and names that a wrong change moves; case 10 pins the harness lines from both sides. The counts are right on `3746d9f`: 10, 1, 42, 22 and 47. The expected lines of case 12 are the lines that the search finds in the files with the diff applied. The two numbers of case 9 are those of `630e6e6`, and the case says that they are others on another base while the four differences are the same.

### 7. The assumptions

A3, A4, A6 and A7 are recorded in `docs/open-questions.md`, section `## 027-harness-exe-callers`, with what was not verified and four entries for the person. None contradicts the concept, which says nothing about the test harness. A1, A2 and A5 of design 1 are gone with the method and the list, and the section says so.

The task stays inside the crate `pero-acceptance`, adds no dependency, changes no manifest and no product code, builds nothing of a later wave, and fits one pull request: 60 added and 30 removed lines in four files.

## For the board

- **Row 027.** Design approved at review 2. Next is step 2a: the acceptance test author applies `tasks/027-harness-exe-callers/frozen-change.diff` as it stands at `9cb1c89` and writes no other line under `tests/acceptance/`. Then the code review, in which the reviewer seeds the faults of the cases 17 and 18 in a scratch copy, the integration run, which needs a container for case 14, the publish and the merge; no step 3. The first half of the description cell (`#[track_caller]`, the list of caller files, “reads what 231 needs of the binary … and sets it inside `Sandbox`”) no longer describes the task; the sentence that review 1 added does.
- **The freeze of 027 is four files,** recorded when step 2a ends: `tests/acceptance/src/exe.rs`, `tests/acceptance/src/lib.rs`, `tests/acceptance/src/prune.rs` and `tests/acceptance/tests/skeleton/harness.rs`. There is no fifth: the moved tests stand in `src/exe.rs` (A7), and `src/sandbox.rs` is not touched. Before the merge, test case 16 is the main session’s.
- **Row 231: its text on the board is damaged, and the cause is my search of review 1.** The pattern held the character that separates the cells of a table, so the row was cut there: the word `get_envs` is gone from the search, and the state “Design 1 running …” stands inside the description. The same search without that character: `git grep -n -e pero_exe -e get_program -e get_envs -e current_exe <branch> -- tests/acceptance/tests`, with every line that main does not have read by the main session or the code reviewer. It is for the freeze checks of 231, 232, 300 and 301.
- **Row 231, otherwise.** “Depends on 230, 131, 027 (before step 2a only)” stays. The pointer to “the text of 027 design 1, section 4.2 and P1–P4” becomes section 12 of `tasks/027-harness-exe-callers/spec.md`, where the text now stands as a proposal that nobody has approved.
- **When step 2a is started,** tell the author that the instructions are in `test-cases.md`, “Notes for the acceptance test author”, and in the section “Design pass 1, iteration 2” of `notes.md`; the sections of iteration 1 in `notes.md` are a record and no longer hold (F11).
- **Main moved during this review,** from `3746d9f` to `07828a7` (035). Nothing changes for this task: the four files are the same, the search gives the same lines, and a trial merge of the branch is clean.
- **No new task,** and no change of another row.

## For the person

**Whether the task should exist.** My advice is the one of review 1, and the case for it is stronger now: keep it. Nothing of the first version needs the task; it changes no product code, and no test that exists is wrong without it. What it closes is one mistake in the test targets that are still to be written (231, 232, 300, 301): a test file takes the path of the binary from the function that the harness offers for it, builds a command of its own and starts it, and that process has the environment of whoever runs the tests, so with the word `prune` it cleans their real data root. In the form that is now designed the price is one changed and one removed line of code, a few comment lines, two tests of 020 that change their place, and one documentation test of three lines; nothing that runs changes for the tests that exist. For that, a test file that names the function is not built. It is a guard against the slip and not a barrier: a test that wants the path still reads it in one line off a command of the sandbox, and the design says so. If you strike the task, the hold that is left is the search under “For the board” in the freeze checks of those four tasks. If you want the list at run time of design 1 in its place, that design is at `eef1647`, and section 15 of the specification says what it would hold more and what it costs.

## What was run

macOS 27.3 on arm64, an ordinary user, the pinned toolchain 1.101.0. Everything ran below `target/dr2-027/` of the worktree, which git ignores; the scratch copy is `target/dr2-027/ws/`, a `git archive` of main `3746d9f`, with its own build folder, and the logs are in `target/dr2-027/logs/`. Each command was `cargo … --offline --locked --manifest-path <the scratch copy>/Cargo.toml -p pero-acceptance …`. The `pero` binary was never started by hand; it ran only inside tests of the harness, in the scratch copy. Every seeded fault was made in the scratch copy and taken out again; at the end its library files are those of main with the diff applied.

| Log | What | Result |
| --- | --- | --- |
| `case67-1.log` | With the diff applied: `--test ops_wire_prune case_67`, first and alone | 1 passed |
| `lib-1.log` | `--lib` | 10 passed, with the two tests of `exe::tests` |
| `doc-1.log` | `--doc` | 1 passed: `tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail` |
| `skeleton-1.log` | `--test skeleton` | 42 passed; case 37 is among them and no name holds `case_39` |
| `wrapper-run-1.log`, `ops-wire-prune-1.log` | The two other targets that go through the files that call the function | 22 and 47 passed |
| `clippy-1.log`, `fmt-1.log` | `cargo clippy -p pero-acceptance --all-targets -- -D warnings`; `cargo fmt --all -- --check` | Both ended with 0 |
| `doc-2-seeded.log` | The fault of case 17: the function `pub` and exported again; `--doc` | Failed: “Test compiled successfully, but it’s marked `compile_fail`.” |
| `probe-1-seeded.log` | The fault of case 18: a throwaway target `tests/acceptance/tests/dr2_probe/` that names the function, built with `--no-run` | Not built: E0432, “no `pero_exe` in the root”. The target was emptied afterwards |
| `lib-2-seeded.log` | A fault of my own: `Sandbox::command` built on a program that does not exist; only `--lib exe::tests::case_37`, which starts nothing | Failed at `tests/acceptance/src/exe.rs:103` |
| `moved-2.log` | The comparison of point 3 | Every removed line of the two cases is marked as moved |
| `clean-1.log` | `cargo clean` in the scratch copy | 13 646 files, 2.2 GiB removed |

Also, with git alone: `git apply` of the diff on three bases and `--numstat`; `git merge-file` for `lib.rs` and the test file; `git merge-tree` of the branch with main `07828a7`; the searches of point 4; the search for another crate that depends on `pero-acceptance` and for code that reads the four files. Read, not written: the designer’s logs `probe-names-1.log` and `whole-1.log` and the two sorted lists of names below `target/design2-027/logs/`.

`ls -d ~/.pero` at the start, after case 67, after the test runs and at the end: no such file or directory, each time. `df -h` before the first build: 64 GiB free.

One slip of mine: a `grep` over a log was given a pattern with backticks inside double quotes, against the rule for commands. The shell tried to run a program named `pero_exe`, which does not exist, and said so; nothing was started and the search itself ran.

## Not run, not looked at

- Nothing on Linux, in a container or on GitHub.
- The whole acceptance crate and `scripts/check.sh`. The design ran the first on `630e6e6`; I ran the library, the documentation test and the three targets on `3746d9f`, and the linter over every target.
- Nothing was built on `07828a7`: against `3746d9f` it adds one target, which does not name the function, and changes one file of `pero-platform`.
- The tree of F10, and the second and third tree of the table in section 7.
- Work that is not committed in the other worktrees.

## Leftovers

The build output of the scratch copy was cleared with `cargo clean`. What only `rm` could remove stays, about 62 MB below `target/dr2-027/` of the worktree, ignored by git, and goes with the worktree:

- `target/dr2-027/ws.tar` and `target/dr2-027/ws/`: the scratch copy of main `3746d9f` with the diff applied and the emptied throwaway target `tests/acceptance/tests/dr2_probe/`;
- `target/dr2-027/base.tar`: the four harness files of the branch;
- `target/dr2-027/pristine/`, `target/dr2-027/applied/` and `target/dr2-027/merge/`: the harness files of main untouched, the same with the diff applied, and the files of the three-way trial;
- `target/dr2-027/logs/`: the logs above and `moved.log`, 8.6 MB, a first comparison that took in too wide a folder and is of no use.

Nothing was written outside `target/dr2-027/`, this file and `notes.md`. No file of the worktree’s own source tree was changed, no branch was switched, nothing was pushed, and nothing was written into the scratch folders of the designer.
