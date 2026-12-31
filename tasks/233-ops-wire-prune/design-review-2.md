Verdict: changes requested

# 233-ops-wire-prune: design review 2

Reviewed at `0eeb151`: `spec.md`, `test-cases.md`, `notes.md` and the section `## 233-ops-wire-prune` of `docs/open-questions.md`, with `git diff bcb3964 0eeb151`. Read against `design-review-1.md`, `tasks/230-ops-prune/spec.md`, `tasks/020-skeleton/spec.md` (H1 to H15 and its note “All tasks that use the harness”), `tasks/130-config-main/spec.md`, `CLAUDE.md`, and the harness as it is on the branch and on main `3276e18`. Main was not merged into the branch.

Every P0, P1 and P2 finding of review 1 is closed. One new P2 is open, F17: the gate of `pero_exe()` (WG6, WG7). It is the only thing that blocks, and the last section says exactly what closes it. There is no new P0 and no P1.

I built the helper, the refusal of the harness, the gate and the source scan from the letter of section 6 and tried again to get out of the temporary folder. The ten ways of review 1 are refused before a process starts. Of the new tries, two reach a folder outside: a second thread that swaps a root of the sandbox for a link while a call is being checked (F19), and a unit test that reads the variables of its own process and calls the library function itself (F20). Both take code written for that purpose. I count neither as P0 by the bar of review 1, and say so here so that the person can rule otherwise.

## The findings of review 1

| Finding | State | By what, and what I ran |
| --- | --- | --- |
| F1 (P0), a link below `TMP` | Closed | Check `link` (WH5), `create_new` in `write_config` (WH2), cases 58 and 64. S1, S1b, S1c and S5 are refused by `link`; with the check taken away S1, S1b and S1c get out again, so case 58 fails without it. S6 panics with `File exists` for a link and for a link that leads nowhere, and the file outside is as before |
| F2 (P0), a relative text; names of variables | Closed | The two closed forms and the checks `text` and `name`; cases 37 and 60. S2, S2b and S3 are refused; without their checks they get out |
| F3 (P0), a unit test that runs the arm | Closed | WR5, D17, cases 67 and 74. A unit test that calls `run` with `Commands::Prune` and the variables of its process got `TestBuild`, and the 16 777 240 bytes of the decoy log stayed (`unit-arm-1.log`). What the gate does not hold is F20 |
| F4 (P2), a variable that is set and empty | Closed | Check `root`, case 62 (b) and (c). S4 and S4b are refused |
| F5 (P2), the cleared environment and the user 0 | Closed | WH4 with case 70, WH1 with case 69. `/usr/bin/env` printed exactly the variables of case 70 and `/bin/pwd` printed `TMP`; with the user 0 handed in, `new` panicked before it made anything |
| F6 (P2), the searches hold one target, once | Closed | WG1 to WG4 (cases 71 to 73) hold every start through the harness, whatever the command was built from, and WG5 (case 67) runs in every check. That is “one of the two” that the finding asked for. The second mechanism, WG6 and WG7, is the new finding F17 |
| F7 to F16 (P3) | Closed | F8 confirmed by a run of the parser (`parse-1.log`: both forms show `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`); F7 and F13 by the controls of cases 23, 26 and 66; F9 to F12 and F14 to F16 by the text. F11 leaves one gap, F18 |

## New findings

### P2

**F17. The gate of `pero_exe()` is a text search inside a frozen function that every target uses. It stops where nothing can happen, and it passes exactly where its own rule sends the next task.** Specification: D18 (second half), D19 (first half), WG6, WG7, WT1 (fifth way), “What anybody may run”, section 11 (“Notes for 231”, “Notes for 300”), A10 (the half about `exe.rs`), A11 (the half about the gate); cases 52, 53, 54, 57 and 68. Rule: `CLAUDE.md`, “Tests” (the harness is a frozen part of 020; H3 of 020 says what `pero_exe()` does), and OT8 of 230.

Built from the letter of WG6 and run on sample folders (`target/dr2-233/samples/gate/`, `drive-3.log`):

- It refuses a file that holds a comment naming `pero_exe()` and a workflow named `prune`, and a file that holds `pero_exe` and the word `pruned`. Each such file stops every test of the acceptance crate that needs the binary, in every target. A line of documentation in `sandbox.rs` that points a reader to `PruneSandbox` “for pero prune” would do the same. The result of the frozen tests then depends on text that is not compiled, in files that need not be committed.
- It returns for the path taken in one file and the word given in another, for a path read off `Sandbox::command(&[]).get_program()`, for a path made from `std::env::current_exe()`, and for `Command::new("pero")`. WT1 names the first two and says of a `Command` on `pero_exe()` that it “is the one that would inherit the environment of the test”; a `Command` on any path of the built binary does. D18 says more than holds: “a test cannot start the command with a `Command` of its own, because it gets no path”.
- The first way past is the one the design recommends. The message of the panic ends with “or move what names pero_exe into a file without the word”, and the note for 231 tells it to put what needs the path “into a file of its own that does not hold the word”. 231 is the target in which every file holds the word. Once it has that file, a `Command` on the path with the word `prune` is one line there, and the gate sees nothing. So the gate does its false stops in every target and ends where the risk is highest.
- The cost in time is not the problem: 93 to 109 ms for the 419 files of this worktree, once in a test process.

What holds without it: WG1 to WG4, by construction, for every start through the harness. A `Command` that a test builds and starts itself cannot be held by the harness in any form, because a test process can always name the binary.

Resolution, one of two. Both are spelled out in the last section.

- (a) Take WG6 and WG7 out, with everything that rests on them, and leave `exe.rs` as it is on main. WT1 then says plainly that a `Command` of a test’s own on a path of the binary is held by no code. This is the smallest design, and I would approve it.
- (b) Hold the hand-out of the path in the way WG1 holds the start: by who asks, and not by what a file holds. `pero_exe()` with `#[track_caller]` knows the file of its caller. This is what I recommend, in this task or as a task of its own before 231 reaches step 2a.

A text search in `pero_exe()` in a reduced form, with word boundaries or without comments, is not a resolution: the way past through two files stays.

### P3, for the backlog; the one-line ones can go into the next pass

- **F18.** WH5 check `front`, case 59. `front(&["--config"])` passes the check by its letter: the option ends the list, so its value is the word `prune`, and the command is the first argument of `behind`. With `behind(&["daemon"])` and `PERO_DAEMON_DATA_ROOT` in `TMP` the helper started `pero --config prune daemon` (`drive-3.log`, N7). Today that is the wrong usage `COMMAND`; once 300 lifts D3 it is a daemon, inside `TMP`. “So the helper starts no other command than `prune` and its help” does not hold. Let `front` refuse a `--config` that ends the list, and add the sub-case to 59.
- **F19.** WH5 check `link`, “Why the seven checks hold”, WT6; OR8 of 230. The checks are a look at one moment. A second thread of the test that swaps `TMP/data` between a folder and a link to a folder outside got 5 of 39 calls through, and the process cleaned the folder outside (`drive-3.log`, N2; with a thread that swapped as fast as it could, 0 of 400 in `drive-2.log`). The helper cannot close this, because the product follows a link at the data root by design. Say that the argument holds for a folder that nobody changes between the walk and the end of the process; forbid in WT6 a thread or a process of the test that writes below `TMP` during a call; and add to the note for 301 that a daemon in the same folder is such a writer, so its change of the helper has to answer this.
- **F20.** WR5, WG5, WW3, case 67, A9, A11. What case 67 holds is one text, `pero_ops::prune(`, once, in one file, below one attribute, and the absence of `use pero_ops` and `CARGO_BIN_EXE`. It does not see the function taken as a value (`let cleanup = pero_ops::prune;`): a unit test of my stand-in that read the variables of its process and called it that way trimmed the decoy log from 16 777 240 to 4 194 280 bytes, and the scan named nothing (`unit-arm-1.log`, `drive-3.log`). It does not see a library target of the crate either: an integration test links the build in which `run` is the real function (`caller-1.log`). And it fails after the unit test has run. Add the rule “no `src/lib.rs` below `crates/pero` and no `[lib]` in its manifest” to WG5, or a note for 300. Say in the notes for 300, 162 and whoever wires `pero install` that case 67 freezes the name `crates/pero/src/prune.rs`, the line `pub(crate) async fn run(` and “no `use pero_ops`” for the whole crate.
- **F21.** Case 53, WG4. The case compares, for each target, the number of tests passed and failed. Compare the names of the tests with their results: two tests that change places keep the numbers.
- **F22.** WH5 check `link`, case 58; “Two words”, case 37. The check names a socket, a pipe and a device, and no sub-case has one; the try N3, a named pipe, is refused in the prototype. Other targets make a pipe with `mkfifo` in their support files. Case 37 has `..` as a text and not `.`.
- **F23.** WG2, section 11. `is_cleanup` passes over the value of `--config` alone, so `pero --socket s prune` is no command of `pero prune` for it. The note is written for 162; 300 owns the top-level command and needs it as well.
- **F24.** Section 1, section 11; the board rows of 118 and 235. After 235 the cleanup refuses a data root without the marker of 118, and by the board the store does not write that marker. Then every case of this target that expects a cleanup is refused. Section 11 has no note for 235. Let one function of the target’s support file make every data root, by the store or by hand, so that 235 changes one place, and add the note.
- **F25.** Case 55, third search. “The three lines that main has today” is a number of one moment; 162 and 300 work in the same files. Say what must hold: no line in `tests.rs`, one line in `prune.rs` with `vars_os()`, and no other line that this task added.

## The questions of the main session

1. **Getting out, against this text.** The table below has every try. Nothing that a slip, a default, a variable left over in the caller, a missing file, a half-built binary or a failing test could do reached a folder outside `TMP`. Three ways remain that code can be written for: F19, F20, and a `Command` of a test’s own on a path of the binary (F17).
2. **F3 and A9.** `#[cfg(not(test))]` on product code is allowed: no rule of `CLAUDE.md` and no merged specification speaks against code that differs in a test build, and the same crate has it on main already (`crates/pero/src/backend.rs:305`). The stand-in with both functions passes `cargo clippy --all-targets -- -D warnings` under the lints of the workspace, in both builds (`clippy-1.log`). The acceptance tests and the lightness budget tests start the binary that `pero_exe()` builds, which is not a test build, so they run the real function. The gate stops every unit test that goes through the code of the binary (`run`, `command`, `prune::run`). It does not stop a unit test that calls the public function of `pero-ops` itself; that test names its data root itself, as every test of `pero-ops` does, and reaches a real root only when it also reads the variables of its process. Choice (a) of A9 is right: under choice (b) one line in a test, the variables of the process handed to `run`, is the bare command. What case 67 holds exactly is in F20.
3. **F6, A10 and A11: the ruling.** The refusal at `HeldChild::spawn` with its second door is sound, exact, and enough for the bar: it holds every start through the harness, and nothing in the harness can hold a start that does not go through it. The gate in `pero_exe()` is a hazard and goes: F17. Of the hazards named: false stops, yes; tests that pass or fail by a comment, yes; a build without sources and the working directory, no, because `exe.rs` already needs the source tree at the path compiled into it; speed, no. If the hand-out of the path is to be held at all, it is held by the file of the caller, which is exact and fails only the test that asks. In my prototype `std::panic::Location::caller().file()` gave the test’s own file for a call in a test file and in a closure, the support file for a call through a wrapper there, and the file that defines the function for a call through a function pointer (`caller-1.log`).
4. **The change of `child.rs` and `exe.rs`, and the frozen tests of other tasks.** Confirmed by my own search on main `3276e18`. Every command of `pero` that reaches `HeldChild::spawn` is built by `Sandbox::command` or `Sandbox::pero`, and its first argument is `daemon`, `run`, `--help`, `--version`, `nope` or nothing; the one `Command` on `pero_exe()` itself, in `skeleton/harness.rs`, carries `--version`. The 27 `.rs` files that hold the text `prune` are in seven targets that start no `pero` process, and none of them holds `pero_exe` or `Sandbox`. No entry below `tests/acceptance` is a link. So neither WG1 nor WG7 changes the result of a frozen test. `child.rs`, `exe.rs` and `lib.rs` are the same on the branch and on main, and none of the local branches 018, 158 and 221 changes a file of `tests/acceptance/src`. The change of `child.rs` is the kind that 020 foresees (“a later task changes it through its own acceptance test author”), and it keeps H15: a child is held from the moment `start` returns. The author shows it with case 53, the whole acceptance crate before and after, by the names of the tests (F21); the publish step shows it again on the merged tree.
5. **Size.** About 2 450 lines, of which a reviewer reads 140 of product code, 320 of unit tests, the helper of about 740 with its tests, and a target of about 1 200 that is written as tables. That fits one session, and with resolution (a) it is about 150 lines less. No split. Keep what the designer and review 1 both ask for: the files of `tests/acceptance/src` are read against section 6 after step 2a and before step 3.
6. **The cases.** Each of the 47 acceptance cases can fail. Every sub-case of the cases 37 and 58 to 63 passes the checks in front of its own and names its word, so each of the seven checks has a case that fails when the check is taken away; I took each check away in the prototype, and the call then started or was refused under another word. `write_config` is case 64, the user case 69, the environment case 70, the refusal of the harness cases 72 and 73, the gate of the test build case 74. The gaps are small and listed: F18 (a `--config` that ends the front list), F21 and F22.

## What I tried, to reach a folder outside the temporary folder

Every root that a try could reach was a decoy below `target/dr2-233/`. The stand-in of the binary has a guard of its own that refuses a data root or a `HOME` outside that folder. “Without the check” means the prototype was run again with that check taken away.

| Try | How it ended |
| --- | --- |
| S1, S1b: a link at `TMP/data`, with `--config F` and with `--step` | Refused by `link`. Without the check: out |
| S1c: `HOME` a link, `PERO_CONFIG` empty | Refused by `link`, then by `root`. Without both: out |
| S2, S2b: `x<TMP>/hand.toml` as `--config=` and as `PERO_CONFIG` | Refused by `text`. Without the checks behind it too: out |
| S3: `=` in the name of a variable | Refused by `name`. Without it and `root`: out |
| S4, S4b: `PERO_CONFIG` or `PERO_DAEMON_DATA_ROOT` set and empty | Refused by `root`. Without it the process starts and stays in `TMP` |
| S5: a link at `TMP/data/runs` | Refused by `link`. Without it the product stops by itself |
| S6: `write_config` onto a link, and onto a link that leads nowhere | Panics with `File exists`; the file outside is as before |
| A unit test that calls `run` with `Commands::Prune` | `TestBuild`; the decoy log kept its 16 777 240 bytes |
| N1: a hard link, `TMP/data/daemon.log` as a second name of a log outside | Refused by `link` (“2 names”). Without it the product fails one step and leaves the file as it is |
| N2: a link made between the walk and the start, by a second thread | **Out**, 5 of 39 calls, with the thread holding the link 6 ms and the folder 2 ms. F19 |
| N3: a named pipe below `TMP` | Refused by `link` |
| N4: the temporary folder made through a link, as `/var` is before `/private/var` | `TMP` is the canonical path; a path in the other spelling is refused by `text` |
| N5: bytes that are not UTF-8 in a data root and in `HOME` | The file system refuses such a name; the product refuses the value, or makes no home check and cleans inside `TMP` |
| N6: a plain word as the data root (`other`, `~`, the step variable `data`) | The helper starts it; the product refuses it as not absolute; nothing changes |
| N7: `front(&["--config"])` with `behind(&["daemon"])` | The helper starts another command than `prune`; inside `TMP`. F18 |
| N8: `--step` without `HOME`, the data root at `TMP/home` | Cleans inside `TMP` |
| A variable that the function for the environment adds itself | None: `/usr/bin/env` printed exactly the variables of case 70 |
| The second door of `HeldChild` | Not run; it is the language: `Checked` has a private field, and `HeldChild` is `pub(crate)` |
| A root that is a mount point or a firmlink | Not run; it cannot be made without root. `TMP` is canonical, and the other spelling of such a path is refused by `text` |
| A `Command` of the test’s own: on `pero_exe()` in one file; in two files; off `get_program()`; from `current_exe()`; by the name alone | The gate refuses the first and returns for the other four. Only the gate function was run; no process. F17 |
| A `build.rs` | Not built. A build script is code of its own; section 9 lists none, and case 52 would show one |
| A unit test of the crate `pero` that reaches the cleanup past `prune::run` | **Out** of any sandbox, to the `HOME` of the test process, here the decoy: it read the variables itself and called the function as a value. F20 |
| A test of `pero-ops` | Not this task: OT1 to OT8 of 230, and `PruneSettings` has no default |
| The user 0 | `new`, given the user 0, panics before it makes anything. Nothing ran as root |

## What I ran, and where

On macOS (Darwin 27.3.0), as the user 502, with no `PERO_` variable in the shell. A throwaway package `target/dr2-233/proto/`, no member of the workspace, built offline against the merged crates of this worktree into `target/dr2-233/build/`. Every program ran with `env -i HOME=<worktree>/target/dr2-233/decoy/home`, under an alarm, with its output in `target/dr2-233/logs/`. No `pero` binary was started, nothing ran as root, nothing on Linux, no container. I did not look at the real `$HOME/.pero`.

- `drive-3.log` (exit 0): the helper from the letter of WH1 to WH9 with the controls of cases 7, 15, 21, 23, 26 and 66, the tries above, `is_cleanup` on the table of case 71 and six more commands, the environment, the gate of WG6 on nine sample folders and on `tests/acceptance` of the worktree, the source scan of WG5, and the user 0. `drive-1.log` and `drive-2.log` are earlier runs.
- `unit-arm-1.log`: four unit tests of the stand-in of `crates/pero`, in its test build.
- `caller-1.log`: what `Location::caller().file()` gives for six kinds of call.
- `parse-1.log`: 36 command lines through the parser of section 5.3, no process.
- `clippy-1.log` (exit 0, no warning): the stand-in under the lints of the workspace, all targets.
- `search-main-1.log` to `search-main-5.log`, `search-branches-1.log`, `main-since-base.log`: the searches of question 4.

## The assumptions

A1 to A8 as in review 1. A9: accepted, choice (a). A10: the half about `child.rs` is accepted; the half about `exe.rs` falls with F17, or is rewritten for resolution (b). A11: the source test of the crate `pero` is accepted with the limits of F20; the half about the gate falls with F17. None contradicts the concept.

## What must change for iteration 3, and the smallest design I would accept

Iteration 3 is the last. It has one finding to close, F17, and I will read the diff for that alone. Sections 5 and 7, WR1 to WR5, WH1 to WH9, WG1 to WG5, and the cases 1 to 67 and 69 to 74 are reviewed; please change them only where F17 removes a reference, or where a P3 above is taken with one line.

**Resolution (a), the smallest safe design: this design without WG6, WG7 and case 68.**

- `spec.md`: take out WG6 and WG7; in section 1 the words about giving the path of the binary; in D18 everything from “The harness also gives the path” on, so that one frozen file of 020 changes, `child.rs`; in D19 the sentence about the gate of D18; in the first paragraph of section 6 the fourth place; in WG4 “and `exe.rs` by the one line of WG7”; in section 9 `exe.rs`, and the freeze list names three files of `src`; in section 11 the half about the gate in the last note for 300 and in the last note for 231, and the numbers of the split; in A10 and A11 the halves about `exe.rs` and the gate.
- WT1, the fifth way, reads as what holds: a `Command` that a test builds on a path of the binary and starts itself, whether the path comes from `pero_exe()`, from `Command::get_program`, from `std::env::current_exe()` or is written out, inherits the environment of the test and is refused by no code. It is forbidden by this rule and by the rule of the library, and it is found by reading. “What anybody may run” gives WR5, WG1 and WH5 as its reasons, and says that a `cargo test` of a later task is safe only as far as the tests of that task keep WT1.
- `test-cases.md`: take out case 68 and its row in the coverage; in cases 52, 53 and 57 the parts about `exe.rs` and the gate; in case 54 the last sentence; the counts.
- `notes.md` and `docs/open-questions.md`: the same, where they speak of the gate, of “a task in flight”, and of the text `pero_exe` in `child.rs` or in a file of a later target.

**Resolution (b), if the hand-out of the path is to be held: by the caller, exactly.** What I would accept:

- `pero_exe()` carries `#[track_caller]` and, before anything else, panics unless the file of its caller ends with one of a list written in `exe.rs`: the files that call it today, `tests/acceptance/src/sandbox.rs`, `tests/acceptance/src/wrapper.rs` and `tests/acceptance/tests/skeleton/harness.rs`, and `tests/acceptance/src/prune.rs`. `src/exe.rs` is not on the list, because a call through a function pointer reports that file. The message has a fixed beginning and names the file and the line of the caller. No source file is read at run time, and only the test that asks fails.
- The rule is a private function of a text with a unit test over a table, and one case of the new target calls `pero_exe()` from its own file inside `catch_unwind` and expects the panic. That case is harmless without the guard: it gets a path and starts nothing. The search of case 54 then allows that one line.
- WT1 says what this does not hold: a path read off a command of `Sandbox::command`, a path from `std::env::current_exe()` or written out. The notes say that a later task that needs the path, or the folder of the binary for a step, asks for it through its own specification review.
- `exe.rs` stays on the freeze list, A10 names H3 of 020 as the statement that changes, and cases 51 and 53 show that the skeleton target keeps its results. No local branch has a test file that calls `pero_exe()` but `skeleton/harness.rs`.

If the designer is not sure of (b) in one pass, take (a) here; (b) can be a task of the acceptance crate alone.

## For the main session

- 233: design review 2, changes requested: one P2 (F17), eight P3 (F18 to F25). Iteration 3 is the last, and its scope is F17.
- The freeze list of step 2a: `tests/acceptance/src/prune.rs`, `src/lib.rs`, `src/child.rs` and the files of `tests/acceptance/tests/ops_wire_prune/`; `src/exe.rs` only with resolution (b).
- After step 2a and before step 3: one session reads `tests/acceptance/src/prune.rs` and `child.rs` against section 6 and confirms that the cases 37 and 58 to 65 and the unit tests of the library are green on the binary that has no command `prune`. The developer’s first build is the first moment at which a real cleanup can start on this machine.
- Seen on main `3276e18` and on the local branches 018, 158 and 221: none changes a file of `tests/acceptance/src`, none hands the word `prune` to the harness as a command, none has a test file that calls `pero_exe()` but `skeleton/harness.rs`. Work that is not committed in other worktrees was not looked at.
- The row of 300: lift `COMMAND` for `daemon` and `run` (unit case 41), decide A8, keep the gate of WR5 and the rules of case 67 for the whole crate (F20), and put a global option that takes a value into `is_cleanup` through specification review (F23). The row of 162: the arm of `reads_config` for `ui`, and the same about a global option.
- The rows of 231 and 301: every start of `pero prune` goes through `PruneSandbox`; more of the helper comes through specification review; a cleanup beside a daemon has to answer F19.
- The row of 235: it changes the support file of the frozen target `ops_wire_prune` as well as that of `ops_prune` (F24).
- If resolution (a) is taken, a proposal for the person to decide: a task of the acceptance crate alone, before 231 reaches step 2a, that gives the path of `pero_exe()` to the harness only, by the file of the caller (resolution (b) above). 231 is the target where the path of the binary and the word `prune` meet.

## For the person

- **A1** is still the one question of the wiring; choice (a) as assumed is right.
- **A9**: code of the binary that differs in a test build. I agree with it; the crate has one such place on main already.
- **A10 and A11**: the change of `child.rs` and the test that reads the source of the crate `pero` are sound. The gate in `pero_exe()` is not (F17).
- **What no design of the harness can hold**: a test that builds its own `Command` on the binary and starts it itself; a thread that swaps a root for a link during a call (F19); a unit test that reads the variables of its process and calls the cleanup of `pero-ops` itself (F20). Each takes code written against a stated rule. I rated them below P0; if you rate the first differently, resolution (b) is what holds its plainest form.

## Leftovers

Nothing was removed with `rm`. In this worktree, ignored by git, and all of it goes with `cargo clean` in the worktree or with the removal of the worktree by the main session:

- `target/dr2-233/`, about 689 MB: `build/` (673 MB), `proto/`, `logs/`, `samples/gate/` (nine sample folders, one of them with a symbolic link), `decoy/home/.pero/data/daemon.log` (16 MiB), and `scratch/` with the empty folder `private-var` and the link `var` that leads to it.
- `target/dr1-233/`, about 453 MB, of review 1.
- `target/design1-233/` and `target/design2-233/` are the designer’s and are listed in `notes.md`.

No file outside the worktree was written, no file of the source tree but this one was changed, and no process of the prototype is running.
