Verdict: changes requested

# 027-harness-exe-callers: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and `frozen-change.diff` at `eef1647`, judged against main `f0ba9cf`. This review is also the specification review of the change of the frozen harness files. I read the harness, repeated the search for callers on main and on the three open branches, applied the diff in a scratch copy of main `f0ba9cf` and ran it there, and then built the alternative of D7 in the same copy and ran that too. “What was run” has the commands.

The design is careful and it is honest. What it says the guard does, the guard does; the diff applies to main as it is today; no merged test changes its result; and the limits are stated (D11, sections 9, 15 and 16). There is no P0 and no P1.

Two findings block, and both make the task smaller.

- **F1.** The same guard is had by making the function private to the library: one changed line and one removed line of code, with two assertions of 020 moved into the library, against 55 lines of a rule at run time, a list, and 16 new tests.
- **F2.** The method for the `PATH` of a step has no user, rests on an assumption about a design that is not written, and belongs to the task that needs it.

No hunk of `frozen-change.diff` is applied on this verdict. If the person rules for the list as designed, F1 is closed by that word and nothing else of design 1 stands in the way; point 1 of the rulings says which hunks then apply as written.

## Findings

### P2

**F1 (P2). The guard is a rule at run time with a list of files, where the visibility of the function gives the same guard at compile time with almost no code and one test. The reasons given against that do not carry.**

Specification: D1 to D5, D7, G1 to G8, section 5 (exe-1 to exe-6), section 15 (“For the person”, 2); test cases 1 to 7 and 9 to 17. Rules: `CLAUDE.md`, “Tests”: everything this task adds to the harness is frozen from its merge on and changes only through a specification review; `tasks/020-skeleton/spec.md`, section 10, “All tasks that use the harness”: later tasks do not share frozen lines. So the mechanism is chosen now or not at all, and it should be no larger than the purpose of D11 needs.

Measured in a scratch copy of main `f0ba9cf`, both forms built and run:

| | Design 1: the list at run time | The function private to the library |
| --- | --- | --- |
| Code of the guard | `exe.rs` +55 −1 | `exe.rs`: `pub` becomes `pub(crate)`; `lib.rs`: the line `pub use exe::pero_exe;` leaves. With three comment lines and a documentation test of four lines: `exe.rs` +8 −1, `lib.rs` −1 |
| The frozen test file of 020 | Unchanged. It stays on the list as the one test file that may take the path (A5) | `tests/skeleton/harness.rs` +2 −22: the one line of case 37 that names the function, the whole of case 39, and two imports |
| Where those assertions are afterwards | In the test file | In unit tests of the library, word for word (+32 in `sandbox.rs`), where the cases 44 to 46 of 020 and 69 to 73 of 233 already are. None is lost |
| New tests | 16: the cases 1 to 7 and 9 to 17. Three of them (7, 15, 16) hold what the compiler of today does with a function that is not called by its name | One documentation test with `compile_fail`. It passed, and it failed when I made the function public and exported it again |
| A call written in a test file | Compiles; panics when it runs, with a message that names the right way | Does not compile: `error[E0432]: unresolved import pero_acceptance::pero_exe`, “no `pero_exe` in the root” |
| What changes at run time for the merged tests | A check in front of every call of the one function that every start of `pero` goes through. A spelling of a file name that the rule does not know fails every such test at once (G7). Not run on Linux (section 16) | Nothing |
| Results | Library 8, `skeleton` 43, `wrapper_run` 22, `ops_wire_prune` 47 passed | Library 10, `skeleton` 42, `wrapper_run` 22, `ops_wire_prune` 47 passed; the documentation test passed; `cargo clippy -p pero-acceptance --all-targets -- -D warnings` ended with 0, so no other target names the function |
| `sb.command(&[]).get_program()` in a test file | Gives the path | Gives the path |

The three reasons of D7:

- *“It changes the frozen test file of 020 and the interface of 020.”* True, and it is the one reason of weight. But a specification review exists to allow exactly that, this task changes three frozen files already, and no assertion is lost: both move unchanged. Against it stands that design 1 changes what a frozen function does for every target and gives all of them one new way to fail together, while the other form changes nothing that runs.
- *“Its message does not name the rule.”* True. The comment of the function names it, one step from the error, and so does the rule in `lib.rs`.
- *“The board names the other mechanism.”* That is no reason of merit. “For the board” changes the row.

Where the list holds more than the visibility does. Both take code written on purpose, and D11 claims the slip only:

- A copy of `exe.rs` that a test target takes in with `#[path = "../../src/exe.rs"]` was refused under the list and returned the path under the private function (two lines of a test file; run both ways).
- A new file of the library needs an entry of the list. Under the private function it needs only the review that every file of the harness has.

The list also has a price later: `CALLERS` with its length, case 4 and table 1a are frozen lines that every later file of the library that needs the path would have to change, which is what the rule of 020 for `lib.rs` was written to avoid.

Resolved when the design makes `pero_exe` private to the library and moves the two assertions, as “What iteration 2 has to show” lists; or when the person rules for the list, which closes the finding without a change.

**F2 (P2). `Sandbox::command_with_pero_on_path` is built for a design that does not exist.**

Specification: D8, D9, A1, P1 to P4, section 5 (sandbox-1), section 12 (“231-ops-system-space”), section 15 (“For the person”, 3); test cases 8, 18 and 33. Rules: `tasks/020-skeleton/spec.md`, section 10 (the harness is frozen, and “a later task changes it through its own acceptance test author”: the task that needs a helper adds it); `tasks/230-ops-prune/spec.md`, “Notes for 231”, first note; `CLAUDE.md`, “Technical decisions”, “Dependencies”, which states the same rule for a dependency: it is listed by the task that first uses it.

- Nothing on main and nothing in this task uses the method but its own two tests. Its one user would be 231, whose design is not written; A1 says so itself.
- The note of 230 for 231 says that the command of the built-in workflow has the path of the daemon’s own executable in front and that “the `PATH` of steps need not hold `pero`”. How 231 names that path decides whether a workflow of a test needs the `PATH` at all: if, for example, the daemon hands the path to the step in a variable, a test needs nothing of the harness.
- The row of the board asked the design to read what 231 needs. What the design found is that the need is not known. The answer to the row is then “nothing yet”, with the text kept ready.
- The method is a second place where a test file reads the path: the folder that I read off `get_envs()` of its command, joined with `pero`, was equal to `get_program()`. D8 says “no function returns the folder or the path”; that holds only by the letter. It adds nothing to what `get_program()` gives already, but it does not belong in the task that narrows the ways.
- P2 has a branch that no test can stage, because the check of the folder is written into the method (case 33).

Resolved by taking `sandbox-1`, P1 to P4, D8, D9, A1 and the cases 8, 18 and 33 out of this task, as section 15 offers, and by keeping the text of section 4.2 and of P1 to P4 in the notes for 231 as a proposal. 231 adds the method through its own specification review if its design needs it, with the check of the folder in a private function that a unit test can call.

### P3, for the backlog; the one-line ones can go into the next pass

- **F3 (P3). The title, section 1 and the text `REFUSAL` say more than D11.** “Gives the path of the binary to the harness only” and “cannot get the path of the binary”: one test file is on the list, and every test file gets the path in one line from a command of the sandbox (run: `get_program()` gave an absolute path of a file named `pero`; the `Debug` text of the `Launcher` held it too). D11 and the sections 9 and 15 are exact; word the head of the document as they are. Reference: D11 and section 9, which the head contradicts; F17 and F26 of the design reviews of 233 are the precedent for a sentence that says more than the design holds. Under F1 the sentence becomes true of the function and stays untrue of the path.
- **F4 (P3). Section 11 is three merges old.** Main is `f0ba9cf`; 028 and 030 are merged; `task/200-engine-core` is at `16592f5` and `task/159-api-stub-run-changes` at `81518fb`, both with commits of their own; `task/035-platform-open-slash-macos-26` (`5f63f47`) is new. The result is unchanged (point 2). Refresh the table in the next pass.
- **F5 (P3). Section 10 spends the one return to design on any changed harness line.** “A finding that needs another harness line … goes back to design, which is its one return.” In `CLAUDE.md`, “Findings and limits”, the one return is for P0 and P1 findings that remain after five code reviews. A changed line of a frozen file is a change that goes through specification review (`CLAUDE.md`, “Tests”; the role file of the design reviewer: `test-change-N.md`), and it should not use the return up. One sentence.
- **F6 (P3). No role is asked to show that the new tests can fail.** In this task one role writes the harness lines and their tests. Ask the code reviewer for seeded faults in a scratch copy: for the form of F1, the function exported again; for the list, a rule that compares the ending, `src/exe.rs` on the list, the check behind the build, the attribute taken off. Reference: section 10; `CLAUDE.md`, “Tests” (in the usual route the tests are written before the code and by another role, so they are known to fail without it).
- **F7 (P3). Section 9 does not name the copy of `exe.rs`.** A test target can take `src/exe.rs` itself in with `#[path]`. Under the list the copy refused a call from the file of the target; under the private function it returned the path. Add the row and say which.
- **F8 (P3). Only if the list is kept by the word of the person.** (a) G5, “a refused call builds nothing”, is held by reading alone (case 29), though the design ran a command that holds it: the test program of the library with `CARGO` naming a program that does not exist. Make it a case of kind C. (b) Case 4 fails for a comment that holds the word `track_caller` in one of four files; say so in the comment of `CALLERS`. (c) Case 27 lets the integration tester skip Linux “if the session has no container”; the rule depends on how the compiler spells a file there and nothing has run there, so the first run on Linux would be the check of the pushed branch. Make the container run a duty.

## Rulings on the eight points

### 1. The change of the frozen files, hunk by hunk

The diff has one hunk for each of its three files. `git apply --check` passes in the worktree, and on main `f0ba9cf` the three files are byte for byte those of `dcafbb5` (`git diff --stat` between the two is empty for `tests/acceptance/src`). `git apply --numstat` gives 55 and 1, 7 and 5, 18 and 0, as section 5 says. The line numbers of the specification are those of `dcafbb5`; on main `tests/skeleton/harness.rs` has one line more, so its calls stand in the lines 160, 319 and 320.

| Hunk | Is it right as written? | May it be applied? |
| --- | --- | --- |
| `src/exe.rs` (exe-1 to exe-6) | Yes. It does what G1 to G7 say: the message is the text of section 4.1 character for character, the check is the first statement, the stored path and the build are untouched, the signature and the export are as before | **Not on this verdict**: F1 replaces it. If the person rules for the list, it applies as written |
| `src/prune.rs` (prune-1) | Yes. Comment lines only, inside the module comment, and what they say is true of the list. No merged test reads them: the tests that read source files read below `crates/` and the manifests, and none reads a file of `tests/acceptance/src/` (searched on main) | **Not as written**: under F1 its second sentence is reworded (the function is private to the library). If the person rules for the list, it applies as written |
| `src/sandbox.rs` (sandbox-1) | Yes. An added method; `Sandbox::command` and `STEP_PATH` are untouched, so the frozen cases 14, 15 and 37 of 020 hold what they held | **No**, in either case: F2. It goes to 231 |

**Does a merged frozen test change its meaning?** Under the diff as written: no. With it applied to main `f0ba9cf` the library tests (8), `skeleton` (43, with the cases 37 and 39, which call the function from the listed test file), `wrapper_run` (22) and `ops_wire_prune` (47) passed here; these four go through all four listed files. The design ran the whole acceptance crate on `dcafbb5`, 53 test programs. Under the resolution of F1: one assertion of case 37 and the whole of case 39 leave the frozen test file of 020 and stand unchanged in the unit tests of the library. That is a change of two frozen cases of 020, to be stated as such in design 2 and approved by its review. Nothing they assert is lost, and `skeleton` then has 42 tests.

### 2. The list of callers

Right, on every ref. `git grep -n pero_exe <ref> -- tests/acceptance crates scripts` on `origin/main` (`f0ba9cf`), `task/200-engine-core` (`16592f5`), `task/035-platform-open-slash-macos-26` (`5f63f47`) and `task/159-api-stub-run-changes` (`81518fb`):

- On each the name stands in `src/exe.rs` 11, `src/lib.rs` 37 (40 on 200), `src/prune.rs` 35, 90 and 606, `src/sandbox.rs` 17 and 195, `src/wrapper.rs` 24 and 35, and `tests/skeleton/harness.rs` 13, 160, 319 and 320. Nowhere else, and never under `crates/` or `scripts/`.
- So the callers are the four files of D4 on every ref, and a merge of the diff as written turns no check red.
- None of the three branches changes `src/exe.rs`, `src/sandbox.rs`, `src/prune.rs` or `tests/skeleton/harness.rs`. 200 changes `src/lib.rs`, `src/daemon.rs`, `src/wait.rs` and the manifest of the crate and adds `src/within.rs`; 159 and 035 add one target each.
- For F1: the only file outside `src/` that names the function is `tests/skeleton/harness.rs`, on every ref. 200 changes other lines of `lib.rs` than the export; they are not next to it.
- Work that is not committed in the other worktrees was not looked at. W5 repeats the search on the day of the change and at the publish; keep that statement in either form.

### 3. What `#[track_caller]` holds

For a call of the function itself, the claim holds. I repeated the rows 1, 2 and 10 of section 7 in the scratch copy and read the designer’s logs for the others; they say what the table says. A direct call in a test file was refused with the file and the line of the call; a call through `Sandbox::command` and through `launcher` was served; a copy of `exe.rs` taken in with `#[path]` refused the file of the target. I found no form of calling `pero_exe` from a file outside the list that is served: a call is counted for a listed file only when its text stands in that file, and a macro of a listed file counts for the file that uses it.

What a test file can still do, and whether the design says so:

| The way | After design 1 | Does the design say it? |
| --- | --- | --- |
| A helper inside a listed file that hands the path out | Closed only by G8, which is reading; case 4 searches four files for one word | Yes: G8, section 15 |
| `Command::get_program()` of a command of the sandbox; `get_envs()`; the `Debug` text of the `Launcher` | **Open, in one line.** Run here | Yes: section 9 |
| `env!("CARGO_BIN_EXE_pero")` | Closed by Cargo for the acceptance crate; for the package `pero`, case 67 of 233 | Yes: section 9. Not run by me; the designer’s log `ws-binexe-1.log` shows the compile error |
| `std::env::current_exe()` and a walk; a path written out; a build the test runs | Open | Yes: section 9 |
| A renamed import, the full path, a re-export | Closed: the file of the call counts | Yes: section 7, row 6 |
| `Command::new("pero")` on a machine where it is installed | Open | Yes: section 9 |
| A copy of `exe.rs` taken in with `#[path]` | Closed for a call from the file of the target | No: F7 |

So it is a guard against a mistake and not a barrier, and the design says that in D11 and in the sections 9 and 15. The title, section 1 and the message say more: F3.

### 4. `pub(crate)` in its place

F1. The design gives one sound reason, the frozen test file of 020, and it is outweighed: the alternative is one changed and one removed line of code and one test, it refuses at compile time, and it changes nothing that runs. It is as strong against the slip, which is all that D11 claims, and equally open to intent. It is weaker in the two places that F1 names. No accessor method on the sandbox is needed for anything that exists: the two assertions that used the function move into the library.

### 5. `Sandbox::command_with_pero_on_path`

F2. It belongs to 231, or to whichever task first has a test that needs it.

### 6. The route without a development step

It fits. `CLAUDE.md`, “Tests”, gives a change of frozen files to the acceptance test author after a specification review; the role file of the author puts shared helpers in `tests/acceptance/src/` and lets the author read the existing helpers; the task has no product code for a developer. Writing the harness lines into the design as a diff is the right order for this kind of task, because the review then rules on exact text. A6 records the route as an assumption, which is correct: `CLAUDE.md` describes no task without step 3. With F5 and F6 taken, the roles are asked this:

- **The acceptance test author** applies the approved diff and no other harness line, writes the tests of `test-cases.md`, runs case 67 of 233 alone and first, the whole acceptance crate before and after and compares by the names of the tests, and repeats the search for callers.
- **The code reviewer** reviews `git diff main...HEAD`: the harness lines against the approved diff, line for line; that no other file under `tests/acceptance/` changed; the tests against `test-cases.md`; the reading cases; seeded faults in a scratch copy; `scripts/check.sh`, after case 67.
- **The integration tester** runs case 67 alone and first, the library tests, `skeleton`, `wrapper_run`, `ops_wire_prune`, the documentation tests and `scripts/check.sh` on the Mac, and the same targets on Linux in a container as an ordinary user.
- **The publish session** changes no file, repeats the search after the update with main, and reports the check on Linux.
- A finding after step 2a goes to the author and counts toward the five rounds of code review. One that needs another harness line goes through a specification review of that line.

### 7. Whether the task should exist

The paragraph is under “For the person”.

### 8. The test cases

For design 1 as written, every statement of section 6 has a case, and each case of kind H and A can fail. This is by reading, not by a run: I went through each case against a harness without the attribute (the function then names its own file, so every call is refused and the cases 8, 9 and 17 fail), with a rule that compares the ending (table 2a fails), with `src/exe.rs` on the list (the cases 2 to 7 fail), and with the function as on main (the cases 5 to 7 and 9 to 17 fail, the others do not compile). Three statements are held by reading alone: that a refused call builds nothing (G5, case 29), the last two clauses of G8 (case 30) and P2 (case 33). The cases 7, 15 and 16 hold only “refused”, by design. Nothing in the tests is a finding at P2. They are, however, most of the price of design 1, and under F1 the cases 1 to 7 and 9 to 17 have no subject.

## What iteration 2 has to show

The smallest design I would approve:

1. `pero_exe` is `pub(crate)` and `lib.rs` no longer exports it. The specification says that one line of `lib.rs` leaves, against the rule of 020 for that file, through this review.
2. The line of case 37 that names the function and the whole of case 39 move into unit tests of the library, unchanged, under names that carry their numbers. The specification states this as the change of two frozen cases of 020: what leaves `tests/skeleton/harness.rs` (with the two imports that only these lines used), where each assertion stands afterwards, and the counts, 42 in `skeleton` and 10 in the library.
3. One documentation test with `compile_fail` holds that the name is not public.
4. The comment of `src/prune.rs` says what then holds: the harness offers no function for the path; a path that a test takes from `Command::get_program`, from `std::env::current_exe()` or writes out is still refused by no code.
5. D11 and section 9 stay, with the row of F7. The head of the document is worded as D11 (F3).
6. No method for the `PATH` of a step (F2); its text stays in the notes for 231.
7. A new `frozen-change.diff`, and test cases for the points 1 to 4: the two moved tests, the documentation test, the commands (case 67 first, the library, the three targets, the whole crate before and after by the names of the tests, the search, the check, Linux), and the reading cases.
8. Section 10 as it is, with F5 and F6; section 11 refreshed (F4).

The numbers of F1 come from such a change in my scratch copy. It is evidence that the form works, not a text to copy.

## For the board

- **Row 027.** The mechanism changes: instead of “`#[track_caller]` and a fixed list of caller files in `tests/acceptance/src/exe.rs`”, the function becomes private to the library (`pub(crate)`, not exported), and the two assertions of 020 that name it move into the unit tests of the library. The clause “reads what 231 needs of the binary (the folder for the `PATH` of a step) and sets it inside `Sandbox`” leaves the row. The route stays: steps 1, 2 and 2a, a code review, the integration run, no step 3. Next: design iteration 2.
- **Row 231.** Its design says how a step of a test finds the binary. If it is by the `PATH`, 231 adds the method to `Sandbox` through its own specification review; the text of design 1 of 027 (section 4.2, P1 to P4) is ready for it. Its cell “Depends on” becomes “230, 131, 027 (before step 2a)”: with F2 the design of 231 needs nothing from 027 and can start when a slot is free. Only its acceptance tests wait for the merge of 027.
- **No new task.**
- **Freeze.** The freeze of 027 will name the files of the new diff. Under F1 these are frozen files of 020 and 233: `src/exe.rs`, `src/lib.rs`, `src/prune.rs`, `tests/skeleton/harness.rs`, and the file of the library that takes the two moved tests.
- **A search for the freeze check of 231, 232, 300 and 301,** in either form and also if 027 is struck: `git grep -n -E 'pero_exe|get_program|get_envs|current_exe' <branch> -- tests/acceptance/tests`, with every line that main does not have read by the main session or the code reviewer. It covers the ways that no code holds.
- **If the person strikes 027:** 231 loses the dependency; the search above is then the only hold.
- **If the person rules for the list:** iteration 2 is design 1 with `sandbox-1`, P1 to P4 and the cases 8, 18 and 33 taken out (F2), its review has only that to check, and the hunks of `src/exe.rs` and `src/prune.rs` then apply as written.

## For the person

**Whether the task should exist.** Nothing of the first version needs it: it changes no product code, and no test that exists is wrong without it. What stays at risk without it is one mistake in the test targets that are still to be written (231, 232, 300, 301): a test file calls the exported `pero_exe()`, builds a `Command` of its own on the path and starts it. That process inherits the environment of whoever runs the tests, and with the word `prune` it cleans their real data root (230, D27; 233, WT1). Today only a rule and reading hold that; this machine and the runner have no such data root, a machine of somebody who uses Pero would. With the task, that one call fails before anything is started. It does not stop a test that wants the path: `sb.command(&[]).get_program()` gives it in one line, in either form of the guard (run here). So the task buys a guard against a mistake, not a barrier, and its worth is the price of that mistake against its own cost. In the form of F1 the cost is one changed line, one removed line, two moved tests and one documentation test, and the guard is clearly worth having. In the form of design 1 it is 55 lines of a rule at run time, a list to keep and 16 new frozen tests, and the balance is close: the search under “For the board”, made a duty of the freeze check, would hold merged code nearly as well, because a slip then cannot reach main, and on this machine there is nothing for it to clean. My advice: keep the task, in the small form.

**The two choices that the design put to you,** and how this review ruled, so that you can overrule: `pub(crate)` in the place of the list (F1: yes, at the price of moving two assertions out of the frozen test file of 020); the method for 231 now or later (F2: later, in 231). The fourth, a type of the harness in the place of `std::process::Command` to close `get_program()`, I agree is not worth a task.

## The assumptions

A1 to A6 are recorded in `docs/open-questions.md`, section `## 027-harness-exe-callers`, with the four entries for the person, and none contradicts the concept, which says nothing about the test harness. A1 is the subject of F2. A2 and A5 fall with F1. A3, A4 and A6 stand.

## What was run

macOS 27.3 on arm64, an ordinary user, the pinned toolchain 1.101.0. Everything ran in a scratch copy of main `f0ba9cf` (`git archive`), in `target/dr1-027/ws/` of the worktree, with its own build folder; the logs are in `target/dr1-027/logs/`. The `pero` binary was never started by hand; it ran only inside tests of the harness, in the scratch copy. Each command was `cargo test --offline --manifest-path <the scratch copy>/Cargo.toml -p pero-acceptance …`.

| Log | What | Result |
| --- | --- | --- |
| `a-case67-1.log` | With `frozen-change.diff` applied; `--test ops_wire_prune case_67`, first and alone | 1 passed |
| `a-probe-1.log` | A throwaway target of three tests that start nothing | A direct call refused with `tests/acceptance/tests/dr1_probe/main.rs:28`; `get_program()` of `Sandbox::command` an absolute path of a file named `pero`; the folder off `get_envs()` of `command_with_pero_on_path` joined with `pero` equal to it; the `Debug` text of the `Launcher` holds it; a copy of `exe.rs` taken in with `#[path]` refuses the file of the target |
| `a-lib-1.log`, `a-skeleton-1.log`, `a-wrapper-run-1.log`, `a-ops-wire-prune-1.log` | The library and the three targets that go through the listed files | 8, 43, 22 and 47 passed |
| `b-private-compile-1.log` | The diff taken out again; the function `pub(crate)` and not exported; the probe of before built | `error[E0432]: unresolved import pero_acceptance::pero_exe`, “no `pero_exe` in the root” |
| `b-lib-1.log`, `b-skeleton-1.log`, `b-wrapper-run-1.log`, `b-ops-wire-prune-1.log` | The two assertions moved into the library | 10, 42, 22 and 47 passed |
| `b-probe-1.log` | A throwaway target of two tests that start nothing | `get_program()` gives the path as before; a copy of `exe.rs` taken in with `#[path]` returns the path |
| `b-clippy-1.log` | `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` | Ended with 0 |
| `b-doc-1.log`, `b-doc-2-seeded.log` | The documentation test with `compile_fail`; then the function public and exported again | Passed; then failed with “Test compiled successfully, but it’s marked `compile_fail`” |

Also: `git apply --check` and `--numstat` of the diff in the worktree; the searches of point 2; `git diff --stat` of the harness files between `dcafbb5`, the branch and `origin/main`.

## Not run, not looked at

- Nothing on Linux, in a container or on GitHub.
- The whole acceptance crate and `scripts/check.sh`: the design ran the first on `dcafbb5`; I ran the library and the three targets that go through the changed files.
- `cargo fmt --check` and the linter on the diff as written: the design ran both on `dcafbb5`, and `clippy.toml`, the toolchain file and the manifests are unchanged since.
- The rows 3 to 9 and 11 to 17 of section 7: read in the designer’s logs `tiny-2.log` and `ws-callers-1.log`, not repeated.
- Work that is not committed in the other worktrees.
- `ls -d ~/.pero` at the start, after the test runs and at the end: no such file or directory, each time.

## Leftovers

The build output of the scratch copy was cleared with `cargo clean` (14 038 files, 2.1 GiB). What only `rm` could remove stays, about 52 MB, ignored by git, and goes with the worktree:

- `target/dr1-027/ws.tar` and `target/dr1-027/ws/`: the scratch copy of main `f0ba9cf` in the form of F1, with the throwaway target `tests/acceptance/tests/dr1_probe/`;
- `target/dr1-027/main-harness.rs`: the frozen test file of 020 as on main, for a count of lines;
- `target/dr1-027/logs/`: the fifteen logs above.

Nothing was written outside `target/dr1-027/` and this file and `notes.md`. No file of the worktree’s own source tree was changed, no branch was switched, nothing was pushed.
