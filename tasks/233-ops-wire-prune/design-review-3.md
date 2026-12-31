Verdict: approved

# 233-ops-wire-prune: design review 3

Reviewed at `077b8be`: `spec.md`, `test-cases.md`, `notes.md` and the section `## 233-ops-wire-prune` of `docs/open-questions.md`, with `git diff 9687385 077b8be` (four files, 168 lines added, 85 removed; nothing under `crates/` or `tests/`). Read against `design-review-2.md`, the harness as it is on the branch and on main `b72afad`, and the board. Main was not merged into the branch.

F17, the one blocking finding of review 2, is closed, by way (a). F18 to F25 are closed. There is no open P0, P1 or P2. Eight P3 notes follow; none of them changes what is built, and each names who takes it.

This review ran no program. Everything below was checked by reading and by searches in the worktree. The tries of reviews 1 and 2 stand as they were reported there; the design that they were run against lost one barrier since (the gate, which review 2 asked to go) and gained none that needs a new try.

## The findings of review 2

| Finding | Level | State | By what |
| --- | --- | --- | --- |
| F17, the gate of `pero_exe()` | P2 | Closed | Way (a). WG6, WG7, case 68 and the line in `exe.rs` are gone; `exe.rs` stays as on main. D18 claims the refusal for “every start through the harness and no other”; the fifth way of WT1 says that a test’s own `Command` on the binary is refused by no code; the new sub-section “What this section does not hold” names the three ways that remain; “What anybody may run” gives WR5, WG1 and WH5 as its reasons and limits them to the tests of this task |
| F18, `front(&["--config"])` | P3 | Closed | WH5, check 2: a `--config` that ends the list is refused. Case 59 (e) |
| F19, a link made during a call | P3 | Closed, as a stated limit | The first paragraph of “Why the seven checks hold”, the last sentence of WT6, “What this section does not hold”, the note for 301. Case 54 has `thread::` in its pattern; case 57 reads for it |
| F20, what case 67 holds | P3 | Closed, as a stated limit | “What this section does not hold”; the note for 300 says what the frozen test freezes and that the crate gets no library target; the notes for 162 and 232 point to it; A11 |
| F21, case 53 | P3 | Closed | The two runs are compared by the names of the tests (see F27 for one sentence of it) |
| F22, a special file and `.` | P3 | Closed | Case 58 (i), a socket below `TMP`; case 37 (q), the text `.`; WT4 |
| F23, `is_cleanup` and a new global option | P3 | Closed | Notes for 300 and 162 |
| F24, the marker of 235 | P3 | Closed | `make_root` in the conventions; the note for 235 |
| F25, case 55 | P3 | Closed | The third search is read with `git diff main...HEAD -- crates/pero/src`; I checked what it finds on the branch today: three lines, in `daemon.rs` and `main.rs`, all of main; none in `tests.rs`; no `Command::new` |

## New findings

### P0, P1, P2

None.

### P3, for the backlog, the test author and the developer

- **F26 (P3). One sentence of `test-cases.md` still says more than section 6 holds.** “Removal safety of the tests”: “a test starts `pero prune` only through `PruneSandbox`, and the harness refuses every other start”, and further on “the unit tests of the binary cannot reach it”. After F17 the harness refuses every other start *through it* (D18, WG1), and the unit tests cannot reach the cleanup *through the code of the binary* (WR5, “What this section does not hold”). The specification is the binding text and is exact in every place I searched; the note for 300 already has the right words. Resolve with the next change of the file. For the acceptance test author: the module documentation of the helper takes WT1 to WT3 from the specification, not from this sentence.
- **F27 (P3). Case 53 and the note for the author, by their letter.** “For each target of the first run, the lines `test <name> ... <result>` of the two runs, sorted, are the same” does not hold for the library target, which gains the five tests of the cases 69 to 73. The sentence before it has the rule: every test that the first run had has the same result in the second. The test author reads it so: every line of the first run is a line of the second. And `notes.md`, “For the acceptance test author”, says that every other case of the target fails at step 2a. The cases 2 and 6 expect the exit code 2 and a usage and nothing more, which a binary without the command gives as well, so by my reading they pass there; I did not run it. Case 53 itself asks only for the cases that must pass, and the note asks the author to say which pass; that list is what counts.
- **F28 (P3). Case 52 compares with the tip of main.** `git diff --stat main -- crates tests scripts .github Cargo.toml` lists the files of other tasks whenever the branch is behind main; today it would list those of 158. Case 55 was changed to `main...HEAD` for the same reason. The integration tester reads the three commands of case 52 with `main...HEAD`, or runs them after the branch has main.
- **F29 (P3). Two command lines that no case fixes** (WH5, check 2; WG2): `front(&["--config", "--config"])`, and `is_cleanup` of `pero --config --config prune`. Both readings are harmless: the product answers the wrong usage of D5 with the exit code 2, and the environment is the cleared one. For the test author: read both rules as one walk from the left in which an argument that is exactly `--config` takes the next argument as its value, whatever that argument is.
- **F30 (P3). Texts of the new target that hold `pero_ops`, and names of tests that need the word `prune`.** `notes.md` tells the author to build `pero_ops::prune(` from two pieces so that the search of case 54 passes the target. The same holds for `use pero_ops::PruneArgs;` of case 67 and for a message that names a rule. And the unit tests of the cases 69 to 73 are best named `case_69_…` to `case_73_…`, as the tests of the target are, so that no filter of `cargo test` has to hold the word.
- **F31 (P3). The order of the developer’s work.** The gate of WR5 holds from the moment `prune.rs` has both functions `run`. Today no unit test of the crate calls `run` or `command` (I searched `crates/pero/src`: the only callers are `main` and `run` itself), so nothing that exists reaches a half-written arm; a test written in the same sitting could. `notes.md`, “For the developer”, should say: first `prune.rs` with the two functions and case 74, then the arm in `main.rs`; and never a direct call of `pero_ops::prune` from `main.rs`, also not for one build. The acceptance tests are safe on every half-built binary, because the helper clears the environment and names every root.
- **F32 (P3). The tree of the harness does not tell an empty folder from a link.** `pero_acceptance::tree` gives `Option<Vec<u8>>` for a path, and a folder, a link and a socket are all `None`. So the look after a call (WH6, WH8) does not see an empty folder that was swapped for a link, the second way of “What this section does not hold”. No finding for this task, whose tests have no writer during a call. For the change of the helper that 301 asks for (note for 301): let the helper’s own walk record what kind each entry is.
- **F33 (P3). The row of the proposed task** is fit in substance and needs four small things before it goes on the board; they are in the answer to question 3.

## The questions of the main session

**1. Is F17 closed, with no sentence left that claims more than the design holds? Does anything that was removed leave a hole?**

Closed. I searched the three documents and the section of `docs/open-questions.md` for `WG6`, `WG7`, `refuse_foreign`, `exe.rs`, `68`, `gate`, `gives no path`, `gets no path`, and for the strong forms `every other start`, `any other way`, `the one way`, `by construction`, `cannot reach`, `reaches no`, `no code`. What is left of the gate is history: the two header sentences that say it was taken out and that the number 68 is not used, and the lists in `notes.md`. Every other `gate` is the gate of WR5. `exe.rs` is named in section 2, as a file that exists, and in the proposed row. Every claim of the specification is qualified where it has to be (“through the harness and no other”, “through the code of the binary”, “no code holds it”). The one sentence that is not is F26, in `test-cases.md`.

Nothing that was removed leaves a hole. The clause of WG4, “and it does not name `pero_exe`”, had one purpose: `child.rs` gains the word `prune` in its message, and the gate would have refused a file with both. Without the gate the clause holds nothing. WG4 still says that nothing else of the file changes and that it gains no test, and case 52 compares the file with main. The refusal that I counted on in review 2 is the one in `HeldChild::spawn`, and it does not depend on the clause. I checked the harness again on main `b72afad`: `Sandbox::run`, `Sandbox::pero` and `Daemon::start` start their process there and nowhere else; the one other user of `pero_exe()` in the library, `launcher` in `wrapper.rs`, hands the path to `pero_wrapper::Launcher`, which clears the environment of the wrapper (`launcher.rs:65`), and the wrapper clears that of the step (`shell.rs:184`).

**2. Did the changes for F18, F21, F22, F24 and F25 keep every case able to fail, and is the document consistent?**

Yes to both.

- Case 59 (e): the call passes `link` and is refused by `front`. Without the new rule every later check passes, the process starts, and `REFUSED(front)` fails. What would start is `pero --config prune daemon`, which the binary of this task answers with the exit code 2.
- Case 37 (q): refused by `text`. If `.` counted as a plain word, check `root` would refuse the call, with another word, and the sub-case fails.
- Case 58 (i): `tree` of the harness lists a socket and does not fail on it, so the convention `REFUSED` works. A helper that refused links alone would start the call. The path of the socket is short enough in a temporary folder of the system, and the case fails and says why where it is not.
- Case 53: fit, with F27. Case 55: fit; its numbers agree with the branch today. `make_root` is consistent with `full` and with the cases whose data root is made by hand (10, 31, 34, 58).
- Consistency: 61 statements in the specification; every statement that a case names exists; `WG6` and `WG7` are named only as history. 73 rows in the tables, numbered 1 to 67 and 69 to 74; 47 A, 13 U, 6 C, 2 R, 5 H, which is the header and section 8. No case, coverage row or note refers to case 68 as a case. A1 to A11 are in section 12 and in `docs/open-questions.md`.
- The designer’s logs of iteration 3 agree with what the cases expect (`target/design3-233/logs/drive-2.log`, lines 203 to 220 and 281 to 287): refused by `front`, by `text`, by `link`.

**3. The row for `027-harness-exe-callers`: fit to go on the board?**

Yes, with these four things.

- **Id.** `027` is free: the board has rows 020 to 026, 028 and 029, and names `027-` only in the log line about this proposal.
- **Part.** The board has no part for the harness. 020, which made it, is “Assembly”, and 233 and 162 are “Assembly (crate `pero`)”. In that form: “Assembly (acceptance harness, crate `pero-acceptance`)”. It has the steps 1, 2 and 2a, then a code review of the change of the harness and the integration run, and no step 3; 026 is the precedent for an acceptance test author who changes a frozen file through specification review.
- **Depends on.** 233, merged (and 020, closed). It cannot be built before 233: its list of callers names `src/prune.rs`.
- **Who waits.** 231. The simplest board form is to add 027 to the cell “Depends on” of 231: its design needs the answer too, because it has to say how the step of a test finds the binary. If the main session wants the design of 231 to run beside 027, the cell says “027, before step 2a”. 232, 300 and 301 come after 231 by their own dependencies and need no new entry; they are bound by the guard, not blocked by it. 162 is not blocked.

To add to the scope, one clause each: its design repeats the search for callers of `pero_exe()` on main and on every local branch of that day (on main `b72afad` the name stands in `src/exe.rs`, `src/lib.rs`, `src/sandbox.rs`, `src/wrapper.rs` and `tests/skeleton/harness.rs`, as the row says); and its design reads what 231 needs of the binary, the folder for the `PATH` of a step, and says whether the harness sets that inside `Sandbox`. A function that returns the folder as a value hands the path of the binary to a test file again, by another door.

**4. The three ways that no code holds, and whether any of them stops the task on this machine before 027 exists.**

1. A test that builds its own `Command` on a path of the binary and starts it: the process inherits the environment of the test, `HOME` included, and no code refuses it.
2. A thread or a process of a test that swaps a root of the sandbox for a link between the look of the helper and the end of the call: the product follows a link at the data root by design (230, OR8).
3. A unit test of the crate `pero` that reads the variables of its own process and calls the function of `pero-ops` itself, as a value or through a library target: the source test of case 67 does not see it.

None of them should stop 233. Each takes code written against a stated rule, and for the files of 233 each is closed by a read or a search that is listed below. 027 cannot come first, and it holds only the plainest form of the first way, for the targets of later tasks. What must wait for the person’s word on 027 is step 2a of 231.

Until the developer’s first build no process on this machine can clean anything: the binary of the branch has no command `prune`, and every call ends with the exit code 2. From that build on, the barriers are the frozen helper, the gate of WR5 and the rule that nobody types the command.

**The commands.** In the worktree of the task, as a user that is not root, each with a time limit.

The acceptance test author, step 2a (changes nothing under `crates/`):

```
cargo test -p pero-acceptance --no-fail-fast          # case 53: before any change, and at the end; output to a file under target/
cargo test -p pero-acceptance --lib                   # the cases 69 to 73
cargo test -p pero-acceptance --test ops_wire_prune   # also with case_NN, and with -- --nocapture
cargo test -p pero-acceptance --test skeleton
cargo test -p pero-acceptance --no-run
cargo build --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
git status, git diff, git grep, git add, git commit
```

The developer, step 3:

```
cargo build --workspace
cargo test -p pero                                    # also with the name of a test
cargo test -p pero-acceptance --test ops_wire_prune   # also with case_NN and -- --nocapture: case_07 shows a report, case_01 the help
cargo test -p pero-acceptance --lib
cargo test -p pero-acceptance --test skeleton
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
scripts/check.sh
the git grep and git diff commands of the cases 52, 54 and 55
```

Never, for both and for every later session: a command line in which the word `prune` is an argument of a `pero` binary. Not `pero prune`, `pero help prune`, `cargo run -p pero -- prune` or `target/debug/pero prune`, with whatever other arguments. My advice is the wider and simpler rule: this task needs no `cargo run -p pero` and no start of `target/debug/pero` by hand at all, so give the sessions “never”. A filter of `cargo test` is not such a command line: it goes to the test program, whose cleanup is not compiled in (WR5).

**Between step 2a and step 3.** Who: a design reviewer session, in the form that the role file gives for a change of frozen acceptance tests, because two frozen files of 020 change (`child.rs`, `lib.rs`). It writes `tasks/233-ops-wire-prune/test-change-1.md` with a verdict line. The main session records the freeze and starts the developer only on `Verdict: approved`; otherwise the acceptance test author corrects and the read is repeated. It is no design review and should not count toward the three. What it checks:

1. `git diff --stat main...HEAD` names, outside the task folder, only `tests/acceptance/src/prune.rs` (new), `tests/acceptance/src/lib.rs` (two added lines), `tests/acceptance/src/child.rs` and files below `tests/acceptance/tests/ops_wire_prune/`. Nothing under `crates/`; no `Cargo.toml`, `Cargo.lock`, `scripts` or `.github`; `exe.rs` as on main.
2. `child.rs` is WG4 and nothing else: the old body of `spawn` is the body of the private `start`, unchanged; `spawn` begins with the refusal; `spawn_checked` takes a `&Checked`.
3. `src/prune.rs` against WH1 to WH9, WG2 and WG3, by the points of case 57: the user is asked for in `new` before anything is made; one function sets the environment, with `env_clear` first, no `env_remove`, the working directory and the standard input; one private function makes the seven checks in their order, on bytes, with `symlink_metadata` and the link count, and it alone makes a `Checked`, which has a private field and no `Default`, `Clone` or public constructor; one place starts the binary, through `spawn_checked`; `write_config` uses `create_new`; `Pruned` panics when it is dropped without a look.
4. The search of case 54 over the target gives no line of code. The same words in `src/prune.rs`: `pero_exe()` once; `Command::new` for the one start of the binary, for `/usr/bin/env` and `/bin/pwd` of case 70, and for the commands of the cases 71 and 72, which are never started but through `HeldChild::spawn` at a path where nothing is; no `pero_ops`.
5. The two lists of case 53 in `notes.md` agree by the names of the tests. The cases 37, 58 to 65 and 69 to 73 pass. Any other case of the target that passes is one that expects the exit code 2 and a usage and nothing more (the cases 2 and 6, F27), and `notes.md` names it. The reader may run `cargo test -p pero-acceptance --lib` and `--test ops_wire_prune` again. The tree is clean.

## What I ran, and where

Only in the worktree, on `task/233-ops-wire-prune`, read-only: `git diff`, `git log`, `git status`, `git grep`, `grep`, `awk` and `sed -n` over the task folder, the harness, `crates/pero/src`, `crates/pero-wrapper/src` and the designer’s logs; `git show board:tasks/board.md` into a scratch file. Nothing was built, no test program and no `pero` binary was started, nothing ran on Linux or as root, and I did not look at the real `.pero` folder of the account. Scratch is in `target/dr3-233/logs/`.

## The assumptions

A1 to A11 are recorded and none contradicts the concept. A7 says truthfully what was not run. A10 and A11 were reworded for F17 and say what holds. The new entry “For the person (what no code holds)” states the three ways and the two choices for the first.

## For the main session

- **233:** design approved at iteration 3. Next is step 2a.
- **Freeze list** at the end of step 2a: `tests/acceptance/src/prune.rs`, `tests/acceptance/src/lib.rs`, `tests/acceptance/src/child.rs` and every file of `tests/acceptance/tests/ops_wire_prune/`. `tests/acceptance/src/exe.rs` does not change. Record it after the read above is approved.
- **Give the sessions** the commands above, the rule “never start the binary by hand”, F27 and F30 to the acceptance test author, F31 to the developer, F28 to the integration tester.
- **Rows of other tasks,** as `notes.md`, “For the main session”, lists them: 300, 162, 231, 232, 235, 301. Add to 301: F32.
- **The proposed task:** `027-harness-exe-callers`, part “Assembly (acceptance harness, crate `pero-acceptance`)”, depends on 233 (and 020), no developer step; 231 waits for it. The scope is the designer’s text with the two clauses of question 3. It goes on the board as a recommendation to the person, not as a decision of this review.

## For the person

- **To decide: `027-harness-exe-callers`.** I recommend opening it. It is one function, a table and one case; it holds the plainest slip in the one later target where the path of the binary and the word `prune` meet (231). It does not hold a path that a test reads off a command of the harness, takes from `std::env::current_exe()` or writes out.
- **The three ways that no code holds** are in question 4, one line each. I rate none of them P0 by the bar that was set for this task: none is a default, a variable left over, a missing file, a half-built binary, a failing test or a documented command. Rule otherwise if you read the bar more widely.
- **This machine.** By the main session’s word on the board there is no `.pero` folder in the home folder here; I did not look. If so, a bare call fails today with `the data root … does not exist` and removes nothing. That is the state of one day and no barrier: it ends when a daemon with default roots is first started here.
- **Not run anywhere, by anyone:** Linux, the user root, the real binary with the command. The first run on Linux is the check of the pull request.
- **As before:** A1 (the interim refusal of `--config` for `daemon` and `run`, which 300 lifts), A9, A10, A11.

## Leftovers

Nothing was removed with `rm`. In the worktree, ignored by git, removed by `cargo clean` there or with the worktree:

- `target/dr3-233/logs/`: four small files (`diff-2-3.patch`, `statements.txt`, `named.txt`, `board.md`).
- `target/dr2-233/`, about 689 MB, and `target/dr1-233/`, about 453 MB, of the earlier reviews, as listed there.

No process of mine is running. Nothing was written outside the worktree.
