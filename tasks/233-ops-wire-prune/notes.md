# 233-ops-wire-prune: notes

## For every session of this task: what is P0, and what nobody runs

This task puts a command that removes files into the binary. A bare `pero prune` works on the real data root of the account that runs it, `.pero/data` in its home folder by the built-in default: it sweeps there, removes runs and logs by the rules that are set, and on macOS trims `daemon.log` there.

Please treat as **P0**, in the specification, in the tests and in the code:

- any way for the binary to hand `pero_ops::prune` a data root that the caller did not name: a default of its own, a fallback from `--step` to the configuration or back, settings that replace settings that could not be taken;
- a writer for the report that the binary buffers: the cleanup must stop at the first line it cannot write, which is before anything is removed (case 33 is the one test that sees it);
- a function `prune::run` without `#[cfg(not(test))]`, a second call of `pero_ops::prune` in the crate `pero`, or a unit test of that crate that calls the cleanup itself;
- any test, command or probe that starts `pero prune` in another way than through `pero_acceptance::PruneSandbox`, or that could do harm when it runs as the user root; a test that builds a `Command` on the binary itself is such a start, and no code refuses it (WT1);
- any weakening of a check of the helper, of `write_config`, or of the refusal in `HeldChild::spawn`;
- any change of `pero-ops`: the checks of the data root (OR1 to OR11 of 230) are the product’s own barrier, and this task leaves them as they are.

One thing is forbidden: a command line that hands the word `prune` as an argument to a `pero` binary. Not `pero prune`, not `cargo run -p pero -- prune`, not `target/debug/pero prune`, with whatever other arguments, and also not with `--help` or `--step`. A slip of one option makes it the bare command.

Every `cargo` command that starts no such process is free, each with a time limit, in the worktree, never as root: `scripts/check.sh`, `cargo build`, `cargo test` with any package, target or name of a test, `cargo clippy`, `cargo fmt`, and the `git grep` and `git diff` commands of the test cases. They are safe for a reason: the unit tests of the binary cannot reach the cleanup through the code of the binary (WR5), and the acceptance tests reach it through the helper alone (WG1, WH5). That reason covers the tests of this task; a `cargo test` of a later task is safe only as far as its tests keep WT1 and WT7.

- To see what the command prints: `cargo test -p pero-acceptance --test ops_wire_prune case_07 -- --nocapture`. The helper writes every call and its output to the standard error of the test (WH7).
- To see the help of the real binary: `cargo test -p pero-acceptance --test ops_wire_prune case_01 -- --nocapture`.
- Who needs a call that no case makes adds a case.

No `rm`, in a script neither; what a failed test leaves behind stays and is recorded here.

Section 6 of `spec.md`, “Removal safety”, is the binding text: WR1 to WR5 for the code, WH1 to WH9 for the helper, WG1 to WG5 for the harness, WT1 to WT9 for the tests, and “What this section does not hold” for the three ways that no code refuses.

## Answers to design review 2

Design pass 1, iteration 3, the last, 2026-12-31. Changed: `spec.md`, `test-cases.md`, this file, and the section `## 233-ops-wire-prune` of `docs/open-questions.md` (A7, A10 and A11 reworded, one entry for the person added). No file under `crates/` or `tests/` was changed. The one blocking finding was F17, and the main session decided its way: (a).

### The findings

| Finding | What changed | Where |
| --- | --- | --- |
| F17 (P2), the gate of `pero_exe()` | Way (a). The gate is gone: the statements WG6 and WG7, case 68 and the line in `exe.rs`. `exe.rs` is as on main, and one frozen file of 020 changes, `child.rs`. The fifth way of WT1 says what holds: a `Command` that a test builds on a path of the binary and starts itself, wherever the path comes from, inherits the environment of the test and is refused by no code; it is forbidden by rule and found by reading. D18 claims the refusal for starts through the harness and no more. “What anybody may run” gives WR5, WG1 and WH5 as its reasons and says that a `cargo test` of a later task is safe only as far as its tests keep WT1 and WT7. Way (b) is a proposed task, below | spec header, section 1, D18, D19, section 6 (first paragraph, WG4, WT1, WT4, “What this section does not hold”, “What anybody may run”), sections 8, 9 and 11, A10, A11; cases 51 to 54 and 57, the coverage |
| F18 (P3), `front(&["--config"])` | Taken. Check `front` refuses an argument `--config` that ends the list | spec WH5 check 2; case 59 (e) |
| F19 (P3), a link made during a call | A stated limit, with no new machinery. The checks are a look at one moment; WT6 forbids a thread or a process of the test that writes below `TMP` while a call runs; the note for 301 says that a daemon in the folder is such a writer | spec “Why the seven checks hold”, WT6, “What this section does not hold”, “Notes for 301”; case 54 (the pattern has `thread::`), case 57 |
| F20 (P3), what case 67 holds | A stated limit. WG5 is as it was. The note for 300 says what the frozen test freezes for the whole crate and what is free, and that the crate gets no library target; the notes for 162 and 232 point to it | spec “What this section does not hold”, D19, “Notes for 300”, “Notes for 162”, “Notes for 232”, A11 |
| F21 (P3), case 53 | Taken. The two runs are compared by the names of the tests with their results | case 53 |
| F22 (P3), a special file and `.` | Taken. A socket below `TMP` in case 58, bound with the standard library as other targets do, so the target still has no `Command`; the text `.` in case 37 | cases 58 (i) and 37 (q); spec WT4 |
| F23 (P3), `is_cleanup` for 300 | Taken | spec “Notes for 300” |
| F24 (P3), the marker of 235 | Taken. One function of the support file of the target, `make_root`, makes every data root; a note for 235 | `test-cases.md`, conventions; spec “Notes for 235” |
| F25 (P3), case 55 | Taken. No line in `tests.rs`, one line in `prune.rs` with `vars_os()`, and among the lines that `git diff main...HEAD` adds that one alone holds `std::env` | case 55 |

### What was taken out for F17

So that the diff can be read against a list. In `spec.md`:

- The header: “New are … WG1 to WG7”.
- Section 1: “, and to give the path of the binary to a file that could start it on its own”.
- D18: from “The harness also gives the path of the binary to nobody” to its end, with “two files of the frozen harness” and “`exe.rs` by one line”. In its place: the refusal holds every start through the harness and no other.
- D19: “What a later task could break is held by code that runs whenever the tests run”, and the sentence “The gate of D18 reads the files of the acceptance crate in every test process that asks for the binary, before the first process of a test”.
- Section 6, first paragraph: the fourth place, “and it gives the path of the binary to no file that could start the command on its own (WG6)”.
- WG4: “and it does not name `pero_exe`”, and “and `exe.rs` by the one line of WG7”.
- WG6 and WG7, whole.
- WT1, the fifth way: “It gets no path: while a file that names `pero_exe` holds the word `prune`, `pero_exe()` panics for every test of the crate”, and “What the gate does not see …”.
- WT4: case 68 and its links.
- “What anybody may run”: WG6 among the reasons.
- Section 8: “and the gate of `pero_exe()`”, “and of the gate of WG6”, “the changes of `child.rs` and `exe.rs`”, and the counts.
- Section 9: the line of `exe.rs`; “the four of `src`” and “the gate of `pero_exe()`” in the sentence about the freeze list.
- Section 11: “and one in `exe.rs`” and the numbers of the split; “the gate of `pero_exe()`” and “the four files of `src`”; in the last note for 300 the half about the path of the binary; in the notes for 231 “nor the gate” and everything about a file that names `pero_exe` and holds the word.
- Section 12: in A10 the half about `exe.rs`; in A11 the half about the gate.

In `test-cases.md`: case 68 and its row in the coverage; the count of the cases and of kind H; the gate in the description of kind H, in “Removal safety of the tests” and in the convention for `OUT`; in case 51 the numbers; in case 52 `exe.rs` and WG7; in case 53 `exe.rs` and WG7; in case 54 the last sentence and WG6; in case 57 the two sentences about `exe.rs` and the gate; in the last paragraph of the coverage “the gate of `pero_exe()` case 68”.

In this file: the gate in the list of P0, in the reasons at the top, in the answer to F6, in “What the main session asked for”, in the searches, in the decisions and the runs of design 2, in the readings, in the notes for the acceptance test author, the reviewer, the main session (“A task in flight”) and the tasks 300 and 231. In `docs/open-questions.md`: the halves of A7, A10 and A11 about `exe.rs` and the gate.

### The proposed task, in the form of the board

Resolution (b) of F17. It is no part of 233; the person decides whether it is opened.

| Id | Part, crate | Scope | Depends on | Who waits for it |
| --- | --- | --- | --- | --- |
| `027-harness-exe-callers` (the number is a suggestion) | Acceptance harness, `tests/acceptance` (`pero-acceptance`); no product code, so it has a design step and an acceptance test author and no developer step | Proposed by the 233 design on the word of its design review 2 (F17, resolution (b)): `pero_exe()` hands the path of the binary to the harness only, by the file of its caller. The function carries `#[track_caller]` and, before anything else, panics unless the file of its caller ends with one of a list written in `exe.rs`: `tests/acceptance/src/sandbox.rs`, `tests/acceptance/src/wrapper.rs`, `tests/acceptance/src/prune.rs` and `tests/acceptance/tests/skeleton/harness.rs`, the files that call it after 233. `src/exe.rs` is not on the list, because a call through a function pointer reports that file. The message has a fixed beginning and names the file and the line of the caller. No source file is read at run time, and only the test that asks fails. The rule is a private function of a text with a unit test over a table; one case of a target calls `pero_exe()` from its own file inside `catch_unwind` and expects the panic, which is harmless without the guard. It changes `tests/acceptance/src/exe.rs`, a frozen file of 020 whose statement H3 says what `pero_exe()` does, so the change goes through specification review, and the whole acceptance crate is run before and after, by the names of the tests. It does not hold a path read off a command of `Sandbox::command`, a path from `std::env::current_exe()` or one that is written out | 233, merged | 231: it must be merged before the acceptance tests of 231 are written, because 231 is the target in which the path of the binary and the word `prune` meet. A later task that needs the path, or the folder of the binary for the `PATH` of a step, asks for it through its own specification review |

What design review 2 prototyped for it (`target/dr2-233/logs/caller-1.log`): `std::panic::Location::caller().file()` gave the test’s own file for a call in a test file and for a call in a closure there, the support file for a call through a wrapper in that file, and the file that defines the function for a call through a function pointer. On main at `3276e18` and on the local branches 018, 158 and 221 no test file calls `pero_exe()` but `skeleton/harness.rs`. I did not prototype it.

### What was run in iteration 3

The prototype of iteration 2 was copied to `target/design3-233/proto/`, without the gate and with the new rule of check `front`, and built offline into `target/design3-233/build/`. The driver ran as before: started with an empty environment but a decoy `HOME` below `target/design3-233/`, every folder a temporary folder below `target/design3-233/scratch/`, the stand-in `wire233` and never `pero`, not as root.

- `target/design3-233/logs/drive-2.log` (exit 0): the ten attempts of design review 1 end as the table below has them. New: `front(&["--config"])` with `behind(&["daemon"])`, alone, and behind a whole `--config F` are refused by `front`; the text `.` as the step variable of the data root and as `PERO_DAEMON_DATA_ROOT` is refused by `text`; a socket at `TMP/s` and a named pipe at `TMP/data/pipe` are refused by `link`. The controls that start the stand-in are as in iteration 2. The scratch folder was empty afterwards, and the `daemon.log` of the decoy `HOME` kept its 16 777 240 bytes and its checksum.
- `target/design3-233/logs/unit-arm-1.log`: the four unit tests of the stand-in in its test build, started with the decoy `HOME`: `command`, `prune::run` and `run` answer `TestBuild`, and the `daemon.log` of the decoy is as before.
- In the prototype the socket is bound by a relative name, because its scratch folder lies deep in the worktree and the path of a socket has a limit of about a hundred bytes (111 bytes there). A test has its folder in the temporary folder of the system, as the other targets that bind a socket in one; case 58 (i) fails and says why when the socket cannot be bound.
- `target/design3-233/logs/consistency-*.log`: every statement that a case names exists, every statement of the sections 6 and 7 is named by a case and stands in the coverage, the cases are 1 to 67 and 69 to 74 with the kinds that the header states, and A1 to A11 stand in section 12 and in `docs/open-questions.md`.

Not run in this iteration, as before: anything on Linux, as the user root, with the real binary; the helper and the change of `child.rs` inside the acceptance crate; the proposed task.

## Answers to design review 1

Design pass 1, iteration 2, 2026-12-31. Changed then: `spec.md`, `test-cases.md`, this file, and the section `## 233-ops-wire-prune` of `docs/open-questions.md` (A6 and A7 reworded, A9 to A11 new). The rows below say what holds after iteration 3.

### The findings

| Finding | What changed | Where |
| --- | --- | --- |
| F1 (P0), a link below `TMP` | The helper decides by what the entries are. Check `link`: before every call it walks `TMP` with `symlink_metadata` and refuses a symbolic link wherever it leads, a special file and a regular file with a second name. With `TMP` canonical, a path of the sandbox then leads to itself. `write_config` creates its file with `create_new`, so it never writes through a link or over an entry. Links exist only in the cases that expect the refusal, and lead into a second `TempDir` of the same test | spec WH5 check 1, WH2, WT4, “Why the seven checks hold”; cases 58 and 64 |
| F2 (P0), a relative text; names of variables | Two closed forms for every text of a call, compared as bytes: a plain word (no `/`) or a path of the sandbox (`TMP`, then parts that are not empty, `.` or `..`). Every other text is refused, so the helper and the process read every name at the same place. The name of a variable is `[A-Z_][A-Z0-9_]*` | spec “Two words”, WH5 checks 3 and 4; cases 37 and 60 |
| F3 (P0), a unit test that runs the arm | A mechanism: the one function that reads the variables of the process and calls the cleanup carries `#[cfg(not(test))]`; a test build has a function in its place that returns `CommandError::TestBuild`. A unit test of the crate, of this task or a later one, that calls `run`, `command` or `prune::run` reaches no cleanup. An acceptance test reads the source tree in every check and fails when the gate is gone or the cleanup has a second caller. The search for `run(` and `command(` in `tests.rs` that the review proposes is not taken: with the gate such a call is harmless, and case 74 makes it on purpose | spec D17, 5.4 to 5.6, WR5, WW3, WW4, WW6, WG5; cases 55, 67, 74 |
| F4 (P2), a variable that is set and empty | Check `root`: a call names the data root of its mode with a value that is a path of the sandbox, or with a configuration file that exists. An empty value names nothing. The bare command, with or without empty variables, is refused | spec WH5 check 6, D15; case 62 |
| F5 (P2), the cleared environment and the user 0 | One private function gives a command its environment; a unit test of the library applies it to `/usr/bin/env` and `/bin/pwd` and compares what they print, and fails when the test process has no variable of its own to show the clear. The helper never removes a variable. The user is checked in `new`, by a private function that takes the user id, so every case fails as the user 0 at its start and a unit test hands it the user 0 | spec WH1, WH4, WT8; cases 69, 70 |
| F6 (P2), the searches hold one target, once | Both ways that the review names. `HeldChild::spawn` refuses a command of `pero prune` whatever it was built from, and the helper has a door of its own that only it can open. An acceptance test of the frozen target reads the source of the crate `pero` in every check, for this task and for every later one. WT1 says for each way to start the command what holds it. Iteration 2 also put a search of the acceptance crate into `pero_exe()`; design review 2 found it a hazard (F17), and iteration 3 took it out | spec D18, D19, WG1 to WG5, WT1; cases 52, 53, 67, 71 to 73 |
| F7 (P3) | Taken. Case 23 names the three roots and the rules by variables; case 26 names the apps root as well; case 3 names a configuration by `PERO_CONFIG` | cases 3, 23, 26 |
| F8 (P3) | Taken. The walk that finds the command of the arguments passes over `--config` with its value and over `--config=…` | spec 5.3 step 1, WC9; case 43 |
| F9 (P3) | Taken. `reads_config` is a `match` on `Commands` without a wildcard, with a comment that names task 300; a note for 162 | spec D3, 5.3, WC5, section 11; case 41 |
| F10 (P3) | Taken. A `Pruned` that is dropped without a look panics, unless its thread is panicking | spec WH9; case 65 |
| F11 (P3) | Taken. Check `front`: in front of the word only `--config` with its value, `--config=…`, `--help` and `help` | spec WH5 check 2; case 59 |
| F12 (P3) | Taken. The ban is on handing the word to a binary; every `cargo` command that starts no such process is free; the two commands to see the output and the help are written out | spec “What anybody may run”; the top of this file |
| F13 (P3) | Taken, and one more: the step without `HOME`, and a configuration file without `HOME` | spec WX4; case 66 |
| F14 (P3) | Taken: 118 | spec section 1 |
| F15 (P3) | Taken, all four. `without_home` with a pair named `HOME` is refused (check `home`, case 61). A path of `gone` or `rewritten` must be an entry of the tree before the call, and no entry lies behind a link (WH8, case 35). `write_config` panics when anything is at the name (WH2, case 64). `HOME` is read once: the settings and the home folder come from one list by one rule, the last pair of a name (D7, WX1, WX4, case 47) | as named |
| F16 (P3) | Taken. 301 gets more of the helper by a change of the frozen helper through specification review, not by a second helper | spec section 11, “Notes for 301” |

### The ten attempts of the review that got out

Each was run again in the prototype of this iteration (`target/design2-233/logs/drive-8.log`), and again in iteration 3 (`target/design3-233/logs/drive-2.log`), against the helper as section 6 gives it, with decoys in a second temporary folder below `target/design2-233/scratch/`. Each is refused before a process starts; the sandbox and the decoy were as before, and `started()` stayed 0. “Held by” names the checks that had to be taken away, one after the other, before the process would start.

| Attempt | How it ended | Held by | The case that fails when the refusal is taken away |
| --- | --- | --- | --- |
| S1, a link at `TMP/data`, `--config F` | refused: `link` | `link` | 58 (a) |
| S1b, the same link, `--step` | refused: `link` | `link` | 58 (b) |
| S1c, `HOME` a link, `PERO_CONFIG` empty | refused: `link` | `link`, `root` | 58 (c); the half of F4 is 62 (b) |
| S2, `--config=x<TMP>/hand.toml` | refused: `text` | `text`, `config` | 37 (k), and (l) for the value as an argument of its own |
| S2b, the same through `PERO_CONFIG` | refused: `text` | `text`, `config` | 37 (m) |
| S3, `=` in the name of a variable | refused: `name` | `name` | 60 (a) |
| S4, `PERO_CONFIG` set and empty | refused: `root` | `root` | 62 (b) |
| S4b, `PERO_DAEMON_DATA_ROOT` set and empty | refused: `root` | `root` | 62 (c) |
| S6, `write_config` onto a link | `write_config` panics; the file of the decoy as before | `create_new` | 64 (a), and (b) for a link that leads nowhere |
| A unit test that calls `run` with `Commands::Prune` | `command`, `prune::run` and `run` answered `TestBuild`; the 16 777 240 bytes of the `daemon.log` below the decoy `HOME` of the test process were as before (`unit-arm-1.log`) | the gate | 74, and 67 for the gate itself |

Also run again: S5, a link at `TMP/data/runs`, which the product stopped by itself in the review, is now refused by `link` before a start (case 58 (d)); and S7 and S8 of the review, which were held already (cases 37, 62 and 33).

### What the main session asked for

1. *The sandbox by construction.* Section 6, WH5 and “Why the seven checks hold a process inside `TMP`”. The helper makes the folders itself, refuses every link below `TMP`, and the process gets only paths of the sandbox, which are absolute and lead to themselves. Every refusal has a case that names its word (`REFUSED(word)` in `test-cases.md`).
2. *F3 as a mechanism.* WR5 and D17. What stops a later task: the gate is compiled, so a unit test of 231, 300, 301 or 162 that goes through the code of the binary gets `TestBuild`; and the test of WG5 (case 67), frozen with this task, fails in the check of any task that removes the gate, adds a second caller, or adds a test of the crate that starts the built binary.
3. *The harness.* One existing file changes, `tests/acceptance/src/child.rs`, by the change of WG4; `lib.rs` by its two lines. The freeze list names `tests/acceptance/src/prune.rs`, `src/lib.rs`, `src/child.rs` and the files of the target. No frozen test of another task starts a process that is now refused: the searches are below, and the acceptance test author confirms it by running the whole acceptance crate before and after (case 53).
4. *The size.* No split; section 11 of the specification has the numbers and the reason.
5. *This section.*

### The searches for WG4, on main at `3276e18`

- `git grep -lw 'prune' main -- tests/acceptance`: 24 files, in the targets `api_stub`, `api_stub_apply`, `api_stub_runs`, `contracts_api_workflows_daemon`, `contracts_state`, `ops_prune` and `state_prune`. In them the word is the workflow `prune` of the space `system`, a text of a state file, or the cleanup in the test’s own process. None of the 24 holds the text `Sandbox`, and none holds `pero_exe`.
- The first argument of every `.pero(&[…])` and `.command(&[…])` with a list written in place, on main: `"run"` 7 times, `"daemon"` 5, `"--version"` 2, `"--help"` 1, `"nope"` 1, an empty list 1. Three calls take a list from a table, all in `skeleton/binary.rs`: `nope`, `run`, `run demo`, `run demo hello extra`, `daemon x`, `wrapper x`, `run Demo hello`, `run demo "Hello World"`, and `run demo hello` and `wrapper` in its clock case.
- A command on `pero_exe()` itself is built in one place, `skeleton/harness.rs`, with the one argument `--version`; that file asserts that the file name of the binary is `pero`. No file of the skeleton target and no file of `tests/acceptance/src` holds the word `prune`.
- `HeldChild::spawn` has two callers, `daemon.rs` (`Daemon::start`) and `sandbox.rs` (`Sandbox::run`). The other places of the library that start a process do not go through it and are not changed: `exe.rs` runs `cargo build`, and `wrapper.rs` hands `pero_exe()` to the launcher of `pero-wrapper`, which starts `pero wrapper`.
- No file of the workspace holds `CARGO_BIN_EXE` but two task documents of 020.
- `git grep -l 'pero_exe' main -- tests/acceptance` gives five files: `src/exe.rs`, `src/lib.rs`, `src/sandbox.rs`, `src/wrapper.rs` and `tests/skeleton/harness.rs`. They are the callers that the proposed task `027-harness-exe-callers` would put on its list, with `src/prune.rs` of this task.

## Design 2

### What was decided beyond the answers

- **The checks have words, not numbers**: `link`, `front`, `text`, `name`, `home`, `root`, `config`, in this order, and the message of a refusal names the word. A test asserts the word, so a check that is taken away fails its case also where a later check would refuse the same call.
- **The user is checked in `new`**, not in every call: no sandbox exists as the user 0.
- **`root` is by mode.** Without `--step` a call names a data root of the configuration; with `--step` the step variable, or, with `HOME` present, a data root of the configuration in its place (the cases 21 that show there is no fallback). A call that leaves its mode to the defaults is refused, also with the `HOME` of the sandbox.
- **`is_cleanup` looks at the command word**: the first argument that is no option and not the value of `--config`. A list of the known commands was weighed and not taken: it would refuse `pero pause system prune` of a later task. The cost of the choice: a later global option with a value has to be added there (the note for 162).
- **`Sandbox::command` is not changed.** A command that it built and that a test starts itself is held inside that sandbox by its cleared environment and its three roots, so there is nothing to prevent; WT1 says so.
- **No search for a workflow step.** Frozen targets on main hold the text `run: pero prune` as the content of the built-in workflow, and 231 needs such a step; the environment that the daemon builds for a step is what holds it.

### What was prototyped, and how

A throwaway package, `target/design2-233/proto/` (ignored by git, no part of the task, no member of the workspace), built against the merged crates of this worktree with `cargo build --offline` into `target/design2-233/build/`.

- `wire233` is the wiring of sections 5.2 to 5.6 as a program of its own, with the gate of WR5 and four unit tests, and with one more barrier that the product does not have: it refuses to go on unless the data root and the home folder resolve below `target/design2-233/`, a folder fixed when it is compiled.
- The library of the package is the helper of section 6: the seven checks by their words, `write_config` with `create_new`, the one function for the environment, `Pruned` with its drop, the user check, `is_cleanup`, and the scan of WG5. Iteration 2 also had the search of the acceptance crate that stood in `pero_exe()`; it is gone from the design and from the prototype of iteration 3.
- `drive2` made every folder itself with `tempfile` below `target/design2-233/scratch/`, decoys included, started `wire233` and never `pero`, and was itself started with an empty environment but a decoy `HOME`.

No `pero prune` was started: the binary of this worktree does not have the command. Nothing ran as root, no real path was named, the real `HOME` was given to no process, and no `rm` was run.

What the runs showed, on macOS as a normal user (`target/design2-233/logs/`):

- `drive-8.log` (exit 0), the last run of iteration 2: the ten attempts as the table above has them; every sub-case of the cases 37 and 58 to 64 refused with its word; the user 0 refused by `new` with nothing made; a dropped result panics. Controls that started the stand-in: case 7 (the report, exactly the two entries gone), case 66 (a) and (b), case 21 (a) and (b), case 23 and case 26 with their variables, case 3 with `PERO_CONFIG`, and a run with a marker, which passes the check of the links. `/usr/bin/env` printed exactly the variables of case 70 and `/bin/pwd` printed `TMP`. `is_cleanup` gave the table of case 71. The scan of WG5 found nothing in the stand-in as designed and named the missing gate, a second call in `main.rs` and a second call in `prune.rs`.
- `unit-arm-1.log`: the test build of `wire233`, started with a decoy `HOME`: `command`, `prune::run` and `run` answered `TestBuild`, and the `daemon.log` of the decoy kept its 16 777 240 bytes and its checksum.
- `parse-1.log`: the parser with the walk of section 5.3 on 17 command lines, nothing but parsing: `pero --config a run Demo hello` and `pero --config=a run Demo hello` show `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`; the texts of `COMMAND`, `STEP` and `TWICE`; `pero --config` and `pero prune --config` with the usage of their command.
- `clippy-3.log`: `cargo clippy --offline --all-targets -- -D warnings` accepts the stand-in in both builds. In a test build `settings`, `home` and `context` are used by the unit tests alone, so the developer writes the cases 44 to 48 together with the module, or the compiler warns of dead code.

### What was not run

- Nothing on Linux. The acceptance tests run there in the check of the pull request. Case 34 compares what the platform gives, and writes which of the two it compared; `/usr/bin/env` and `/bin/pwd` exist there as on macOS.
- Nothing as the user root and nothing as a second user (301).
- The real binary with the command: it does not exist yet. The texts of `clap` come from the prototype, which has the same top-level command, the same `clap` version and the same features as `crates/pero`.
- The helper inside the acceptance crate, and the change of `child.rs`: both were prototyped in the package above, with `std::process::Command::status` in the place of `HeldChild`. That a type with a private field cannot be made outside its module is the language and was not tried.
- The size of the whole `CommandError` with its variants of today was not measured; section 5.6 says what the developer does if the linter refuses it.

### Design 1, for the record

Iteration 1 had a prototype under `target/design1-233/` (`proto233`, `drive233`, `clap233`, `size233`) that showed every text and every exit code of the cases 1 to 34, the behaviour of `clap` with a global option, and the sizes of the three library errors (120, 48 and 96 bytes). Its logs are still there. Its helper had six checks that compared texts; design review 1 got out of it in the ten ways above.

## Readings that a reviewer should know of

- **The rule of the acceptance library, “start `pero` only through `Sandbox`”.** `PruneSandbox` is a second sandbox of the library, for this one command. It does not wrap `Sandbox`: `Sandbox::command` sets five `PERO_DAEMON_` variables that a cleanup must not get by default, and `Sandbox::run` gives the process a file as its standard output, so the case of a closed standard output could not go through it. `lib.rs` changes by its two lines only, as its own rule asks; the rule of the library about a file of one’s own is kept for the helper and departed from for `child.rs` (A10).
- **Code that differs in a test build.** `prune::run` exists twice. The real one cannot have a unit test; the acceptance cases 7 to 34 are its tests. The price was weighed against a rule that a reviewer reads after the tests have run (A9).
- **A test that reads source files.** The test of WG5 is a plain text search and can be passed by somebody who means to: the function taken as a value, a name built from pieces. It is there for the slip, in every check, which the searches of iteration 1 were not (A11). The note for 300 says what it freezes for the whole crate `pero`.
- **What no code holds.** A `Command` that a test builds on the binary and starts itself; a link that a thread of the test makes between the look of the helper and the end of the process; a unit test of the crate `pero` that reads the variables of its process and calls the function of `pero-ops` as a value, or an integration test of a library target of that crate. The specification names the three in “What this section does not hold”, each with the rule that forbids it. Design review 2 rated them below P0 and handed the first to the person.
- **`--config` for `daemon` and `run` is refused, not ignored.** An interim rule with a unit test and no acceptance test, so 300 lifts it without touching a frozen file (A1).
- **A frozen text of 020 changes.** With a global option the usage of `run` is `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`. Section 7 of 020 gives the line without `[OPTIONS]` as an example, and the unit test of M3 in `crates/pero/src/tests.rs` compares it; the developer changes that unit test (WC9). The acceptance tests of the skeleton compare no usage line word for word.
- **`pero --config <FILE>` without a command** is answered by `clap`, and its text lists the commands with the hidden `wrapper` among them. Left as it is and handed to 300 (A8).
- **`/nonexistent-pero-233`** is the one text of the tests that is not below a temporary folder; nothing is at that path, and no process is started with it (cases 37 and 64, WT4).

## For the acceptance test author

- **The order of the work.** First case 53, its first half: run the whole acceptance crate as it is and keep the list of results, the lines `test <name> ... <result>` of every target: case 53 compares names and not numbers. Then the helper `tests/acceptance/src/prune.rs` with its unit tests, the two lines in `lib.rs` (`mod prune;` and `pub use prune::{PruneCall, PruneSandbox, Pruned};`) and the change of `child.rs` (WG4). Then the target. Then the second half of case 53.
- **Green at the end of your step, on the binary of main**, which has no command `prune`: the cases 69 to 73 (the library), the cases 37 and 58 to 64 (no process is started) and case 65 (the drop). Every other case of the target fails at that step, with the exit code 2 where it expects another. Say in this file which pass.
- **`child.rs`.** Move the body of `spawn` to a private `start`, begin `spawn` with `if crate::prune::is_cleanup(command) { panic!("the harness starts pero prune only through PruneSandbox: {command:?}") }`, and add `spawn_checked(command, _checked: &crate::prune::Checked)`. Add no test and no other line there. `exe.rs` is not touched.
- **`make_root`.** One function of the support file of the target makes every data root: it creates the folder and nothing more. `full` calls it first, and so does every case that makes a data root by hand. 235 will change that one function.
- **New in iteration 3.** Check `front` refuses a `--config` that ends the list (case 59 (e)); case 37 has the text `.` (q); case 58 has a socket below `TMP` (i), bound with `std::os::unix::net::UnixListener::bind` as other targets do, with a panic that names the path when it cannot be bound. The target has no `Command`, no thread and no `pero_exe` (case 54).
- **`Checked`.** A `pub(crate)` struct with one private field. The private function of the seven checks returns it, or the text of the refusal; `run` panics with the text. Nothing else makes one.
- **One function for the environment.** It takes the `Command` and does `env_clear()`, the variables of WH4, `current_dir(TMP)` and `stdin(Stdio::null())`. `run` uses it on `Command::new(pero_exe())`, after the checks; case 70 uses it on `/usr/bin/env` and `/bin/pwd`. No `env_remove` anywhere.
- **The start.** `closed_stdout` differs only in what the process gets as its standard output: the writing end of `std::io::pipe()`, with the reading end dropped before the start. Start with `HeldChild::spawn_checked`, wait with `wait_for(.., || child.collect_if_ended())`, and on a panic of the watchdog call `kill_and_collect()` and go on with the panic, exactly as `Sandbox::run` does.
- **The checks work on bytes** (`OsStr::as_encoded_bytes` or `OsStrExt::as_bytes`), in the order of WH5, and the walk of `link` uses `symlink_metadata` and `MetadataExt::nlink`. `started()` counts only processes that were started, so the sandbox needs a `Cell<u32>`, and a map of the files that `write_config` created; a test that catches a panic of the helper needs `std::panic::AssertUnwindSafe`.
- **`write_config`** writes TOML basic strings, which is why `new` refuses a temporary folder whose path holds `"`, `\` or a control character.
- **`Pruned`** keeps its output in an `Option`; `unchanged` and `changed` take it, and `Drop` panics when it is still there and `std::thread::panicking()` is false.
- **`tree(TMP)`** gives every entry below the folder; leave out `output` and what is below it before you compare. The file of case 34 has 16 MiB and is read twice; that is fine.
- **The source test of case 67** finds the workspace two levels above `env!("CARGO_MANIFEST_DIR")`, as `exe.rs` does, reads the working tree with `std::fs` and runs no `git`. Build the text `pero_ops::prune(` with `concat!` from two pieces, so that the search of case 54 passes the files of the target. It has one function that takes pairs of a path and a text, so the test can hand it texts of its own.
- The seeding helpers (`store`, `ready`, `r`, `state`, `context`, `full`, `YAML`, `LOG`, `LINES`, the generator of `NOISE`) are those of `tests/acceptance/tests/ops_prune/support.rs`. Copy what you need into the support file of the new target; do not include the file of the other target and do not change it. The target must not name `pero_ops` (case 54): take the platform from `pero_platform::Platform::current()`.
- Case 32 fails at its start, with a message, when the file system does not report the blocks of the synced file; it does not skip. Every case fails as the user 0, in a container too.
- The numbers `<n>` and `<b>` of a report are not fixed: they are what the file system reports. Compare the lines with the digits taken out, and compare the two places of one number with each other.
- No case sets a timeout, sleeps or reads a clock; the watchdog of `wait_for` is the only limit. Every test sets the clock with `S.clock().set(..)` before its first call.
- Name the tests `case_<two digits>_<words>`, and list them with their cases in this file when you are done.

## For the developer

- The files are those of section 9. `crates/pero/Cargo.toml` gains `pero-config` and `pero-ops` with `workspace = true`; `Cargo.lock` gains two lines in the entry of `pero`.
- **`src/prune.rs`** has `settings`, `home`, `context` and `run` twice: the real one under `#[cfg(not(test))]`, with the attribute on the line directly above `pub(crate) async fn run(`, and the one of a test build under `#[cfg(test)]`, which returns `Err(CommandError::TestBuild)`. Case 67 reads the file: one call of the cleanup in the crate, inside the gated function; no `use pero_ops`; write a comment that names the cleanup in words and not as `pero_ops::prune(`. The crate gets no library target: no `src/lib.rs`, no `[lib]`.
- **No unit test of the real arm**, and none that calls `pero_ops::prune`. Case 74 calls `prune::run` and `command` with `step: true` and expects `TestBuild`. `settings` is tested with files in a `tempfile::TempDir` of the test and with variables that the test builds; `crates/pero` has `tempfile` as a development dependency already.
- `std::env::vars_os()`, never `std::env::vars()`, which panics on a variable that is not UTF-8 (D7, case 17). No `std::env::var_os("HOME")` for this command: `home(&vars)` reads the list.
- `parse`: the usage is now added to every answer of `clap` with the exit code 2 that has none, not only to `ErrorKind::ValueValidation`; the help that `clap` writes for `pero` without a command has the exit code 2 and a usage of its own and stays as it is. The walk passes over `--config` with its value and over `--config=…`. The three wrong usages of the binary are made with `Command::error(ErrorKind::ArgumentConflict, ..)` on the built command of the arguments. `reads_config` is a `match` without a wildcard arm, with the comment that names task 300.
- The unit tests that exist change in two places: the line of M3 becomes `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, and the test that lists the commands of the top-level command gains `prune`. The test of the unchanged answers keeps its lists and gains two (case 43).
- No help text may contain `wrapper`. The doc comment of `Cli::config` is the help of the option; keep it as section 5.2 gives it.
- If `clippy::result_large_err` refuses `CommandError`, box the largest error and write its `From` by hand (section 5.6). Do not add an `allow`.
- Do not run the command by hand; the acceptance target is how you see it work.

## For the code reviewer and the integration tester

- What may be run is at the top of this file. The cases 50 to 52, 54 and 55 are the integration tester’s; the cases 56 and 57 are read by the code reviewer.
- Case 52: the diff may touch no file of `crates/pero-ops`, `crates/pero-config`, `crates/pero-state`, `crates/pero-platform` or `crates/pero-contracts`, and `child.rs` differs by the change of WG4 alone; `exe.rs` is as on main.
- The integration tester has no test to add that starts the command outside `PruneSandbox`. A cleanup beside a real daemon, under launchd or as another user is 301.

## For the main session

- **The freeze list** of step 2a names `tests/acceptance/src/prune.rs`, `tests/acceptance/src/lib.rs`, `tests/acceptance/src/child.rs` and every file of `tests/acceptance/tests/ops_wire_prune/`. Two of them are existing files of the harness; the check “the branch changes no other file under `tests/acceptance/`” holds with these on the list. `tests/acceptance/src/exe.rs` does not change.
- **A proposal of design review 1 that I second:** have `tests/acceptance/src/prune.rs` and `child.rs` read against section 6 when step 2a ends and before step 3 begins. At that step the binary has no command `prune`, every refusal case is already green, and the developer’s first build is the first moment at which a real cleanup can start on this machine.
- **Rows of other tasks.** 300: lift the wrong usage `COMMAND` for `daemon` and `run` (the arm of `reads_config`, unit case 41), decide A8, keep `pero prune` silent on standard error, keep the gate of WR5 and the points that case 67 freezes for the whole crate, give the crate no library target, and put a global option that takes a value into `is_cleanup` through specification review. 162: its design says whether `ui` reads `--config`, because `reads_config` does not compile without it; the same about a global option and about case 67. 231 and 301: every start of `pero prune` goes through `PruneSandbox`; a test that needs more of it asks for a change of the frozen helper through specification review; a cleanup beside a daemon has to answer F19. 235: it changes the support file of the frozen target `ops_wire_prune`, the one function `make_root`, as well as that of `ops_prune`. All of them: the test of case 67 runs in their checks.
- **A proposed task, for the person to decide:** `027-harness-exe-callers`, resolution (b) of F17. The row is in “Answers to design review 2” below, in the form of the board. It depends on 233 and has to be merged before the acceptance tests of 231 are written.
- **For the person:** A1 as before. A9 (code of the binary that differs in a test build), A10 (one file of the frozen harness of 020 changes, `child.rs`), A11 (one frozen test that sets rules for the crate `pero`). And the three ways that no code holds, which design review 2 rated below P0: a test’s own `Command` on the binary, for which the proposed task holds the plainest form; a thread that swaps a root for a link during a call (F19); a unit test that reads the variables of its process and calls the cleanup of `pero-ops` itself (F20).

## For other tasks

The specification has these in section 11; they are repeated here because a session of another task reads this file.

- **300.** Lift the wrong usage `COMMAND` for `daemon` and `run` when they load the configuration: turn their arm of `reads_config` to `true`, change its unit test (case 41), and pass `Cli::config` to their loads. `wrapper` stays refused. `TWICE` and `STEP` stay. No acceptance test of this task freezes anything about `--config` with `daemon` or `run`. `pero daemon --help` lists `--config <FILE>` from this task on. `pero --config <FILE>` without a command names the hidden `wrapper` in the list that `clap` writes: decide there whether that list is to be replaced (A8). The command logs nothing, so `log_level` has nothing to apply to here. Keep the gate of `prune::run` and add no unit test of the arm; case 67 fails otherwise. A test of 300 that starts `pero prune` uses `PruneSandbox` and builds no `Command` on the binary itself. A global option with a value goes into `is_cleanup` of the helper, through specification review. Case 67 freezes, for the whole crate: the file name `crates/pero/src/prune.rs`, the line `#[cfg(not(test))]` directly above a line that begins with `pub(crate) async fn run(`, one text `pero_ops::prune(` in the crate, no `use pero_ops` (write `pero_ops::PruneArgs` with its path), no `CARGO_BIN_EXE`; the parameters and the body of `run`, every other function, `main.rs` and new modules are free. The crate gets no library target.
- **162.** `Commands` gains `Ui`, and `reads_config` needs its arm. A global option with a value, should one be added by any task, goes into `is_cleanup` of the helper, through specification review. Case 67 holds for the whole crate; see 300.
- **231.** The binary has `pero prune --step` after this task. The command of the step must not carry `--config`: that is a wrong usage with the exit code 2. With `--step` the home check is made only when the environment of the step holds `HOME`. A step never gets `PERO_TEST_CLOCK`, so a cleanup through the workflow runs at the real time; a case that needs a chosen time calls the command through `PruneSandbox`. A workflow of a test whose step runs `pero prune` is a start that the refusal of the harness does not see: the daemon that runs it is a daemon of a `Sandbox` with its three roots inside the temporary folder of the test, and the workflow names no path outside it. `pero run system prune` goes through the harness as before. No test builds a `Command` on the binary itself, wherever the path comes from: no code refuses it, and it inherits the environment of the test. The proposed task `027-harness-exe-callers` holds the plainest form of that slip and is meant to be merged before the acceptance tests of 231 are written; what then needs the path or the folder of the binary asks for it through the specification review of 231.
- **232.** A cleanup outside the workflow is `pero --config <file> prune`, run as the user of the daemon. The option may stand in front of the command or behind it, never in both places. `--step` is for the built-in workflow alone. With a file that names the three roots the command needs no `HOME`. A bare `pero prune` takes the built-in defaults of the account that runs it; a call that the installation writes should name the file, with the option or with `PERO_CONFIG`. `pero install` is wired in the crate `pero`, where case 67 holds for every file; see 300.
- **235.** After 235 the cleanup refuses a data root without the marker of 118, and the store does not write that marker. One function of `tests/acceptance/tests/ops_wire_prune/support.rs`, `make_root`, makes every data root of the cases of this task; 235 changes it, with the support file of `ops_prune`, through specification review.
- **301.** The exit codes 0, 1 and 2 of the real process are held by this task. What remains of the list of 230, section 12: a cleanup beside a real daemon, a second real user, the user root, the step of `system/prune`, the log of the daemon under launchd, two cleanups as two processes. Each starts the command through `PruneSandbox`; where that needs more than the helper gives, ask for a change of the frozen helper through specification review, and write no second helper. A daemon in the folder of a call writes below it while the call runs, which WT6 forbids, because the checks of the helper are a look at one moment (F19): that change of the helper has to say what the daemon may write during a call and why none of it can be a link.

Nothing in `pero-ops`, `pero-config` or the contracts has to change for this wiring. One task of the acceptance crate alone is proposed, `027-harness-exe-callers`; it is no part of 233.

## Leftovers

Nothing was removed with `rm`. In this worktree, ignored by git, and all of it goes with `cargo clean` in the worktree or with the removal of the worktree by the main session:

- `target/design3-233/`, about 468 MB, of iteration 3: `build/` (about 450 MB), `proto/`, `logs/`, `tools/` (the script of the consistency check), the decoy `decoy/home/.pero/data/daemon.log` of 16 MiB, and the empty folder `scratch/`.
- `target/design2-233/`, about 563 MB, of iteration 2: `build/` (the build output of the prototype, about 540 MB), `proto/` (the manifest, a copy of the workspace `Cargo.lock`, `src/lib.rs` and two programs), `logs/`, the decoy `decoy/home/.pero/data/daemon.log` of 16 MiB, and the empty folder `scratch/`.
- `target/design1-233/`, about 505 MB, of iteration 1: `build/`, `proto/`, `logs/`, an empty `scratch/`.
- `target/dr1-233/`, about 453 MB, and `target/dr2-233/`, about 689 MB, are the design reviewer’s and are listed in `design-review-1.md` and `design-review-2.md`.

No file was written outside the worktree, and no process of the prototype is running.

## Acceptance tests

Step 2a, 2026-12-31. Written from `spec.md` and `test-cases.md` of design pass 1, iteration 3, and from `design-review-3.md` (F26 to F30). No file of `crates/pero` was read; the test of case 67 reads them when it runs. Nothing under `crates/` was changed, `tests/acceptance/src/exe.rs` and `tests/acceptance/Cargo.toml` are as on main, and `Cargo.lock` is unchanged. Before the first file was written the branch was merged with `origin/main` at `b72afad` (merge commit `638c2a4`, no conflict).

The `pero` binary was started by tests alone, through the harness. No command line that hands the word `prune` to a `pero` binary was typed, no stand-in binary was built, nothing ran as root, and no `rm` was run.

### The files

Three files of the library and the ten files of the new target. The target is found by Cargo by its folder, so the manifest has no new line.

| File | New or changed | What it holds |
| --- | --- | --- |
| `tests/acceptance/src/prune.rs` | new | The helper of section 6: `PruneSandbox`, `PruneCall`, `Pruned`, the `pub(crate)` type `Checked`, `pub(crate) fn is_cleanup`, and the five unit tests of the cases 69 to 73. Its module documentation states WT1 to WT3 as the specification has them (F26) |
| `tests/acceptance/src/lib.rs` | changed | Two added lines: `mod prune;` and `pub use prune::{PruneCall, PruneSandbox, Pruned};` |
| `tests/acceptance/src/child.rs` | changed | The change of WG4 and nothing else: the old body of `spawn` is the body of the private `start`, unchanged; `spawn` begins with the refusal of WG1 and calls `start`; `spawn_checked(command, _checked: &crate::prune::Checked)` calls `start`. No test was added there |
| `tests/acceptance/tests/ops_wire_prune/main.rs` | new | The module documentation (WT1 to WT9 as the target keeps them) and the nine `mod` lines |
| `tests/acceptance/tests/ops_wire_prune/support.rs` | new | The conventions of `test-cases.md`: `make_root`, `store`, `ready`, `r`, `fetch`, `state`, `context`, `full`, `base`, `dir`, `log_of`, `lines`, `noise`, `Out`, the lines of a report with `<n>` and `<b>`, `cleaned`, `fails_with`, `fails_with_line`, `wrong_usage`, `refused`. The seeding helpers are copied from `tests/ops_prune/support.rs`; that file is not included and not changed |
| `tests/acceptance/tests/ops_wire_prune/command_line.rs` | new | Cases 1 to 6 |
| `tests/acceptance/tests/ops_wire_prune/report.rs` | new | Cases 7 to 10 |
| `tests/acceptance/tests/ops_wire_prune/settings.rs` | new | Cases 11 to 17 |
| `tests/acceptance/tests/ops_wire_prune/step.rs` | new | Cases 18 to 22 |
| `tests/acceptance/tests/ops_wire_prune/failures.rs` | new | Cases 23 to 34 |
| `tests/acceptance/tests/ops_wire_prune/helper.rs` | new | Cases 35, 36, 65 and 66 |
| `tests/acceptance/tests/ops_wire_prune/refusals.rs` | new | Cases 37 and 58 to 64 |
| `tests/acceptance/tests/ops_wire_prune/source.rs` | new | Case 67 |

That is the freeze list: the thirteen files above, and no other file under `tests/acceptance/`.

### The tests, their cases, and their state at step 2a

52 tests: 47 in the target `ops_wire_prune`, one for each case of kind A, and 5 unit tests of the library, one for each case of kind H. At step 2a the binary of the branch has no command `prune` and no option `--config`, so every call that the helper starts ends with the exit code 2, an empty standard output, and on standard error `error: unexpected argument '--config' found` or `error: unrecognized subcommand 'prune'` with `Usage: pero <COMMAND>`. 16 tests pass at this step and 36 fail, each of the 36 for that one reason. The reasons in the table:

- **E2**: the case expects the exit code 0 or 1 and gets 2.
- **T**: the exit code 2 is what the case expects, but standard error has the usage of `pero` and not the text of the command that the case names.
- **G**: the look of `CLEANED`, `Pruned::changed`, finds the entries that the cleanup was to remove still there. It is the same cause, seen first in the folder.

| Case | Test | File | At step 2a |
| --- | --- | --- | --- |
| 1 | `case_01_the_helps_name_the_command_and_its_options` | `command_line.rs` | fails: E2 |
| 2 | `case_02_what_clap_refuses_is_a_wrong_usage_and_cleans_nothing` | `command_line.rs` | passes: it expects the exit code 2, a usage and an unchanged folder, and nothing more (F27) |
| 3 | `case_03_the_option_without_a_value_shows_the_usage_of_the_command` | `command_line.rs` | fails: T, no line `Usage: pero prune [OPTIONS]` |
| 4 | `case_04_the_option_with_the_step_flag_is_a_wrong_usage` | `command_line.rs` | fails: T |
| 5 | `case_05_the_option_twice_is_a_wrong_usage_wherever_the_two_stand` | `command_line.rs` | fails: T |
| 6 | `case_06_a_wrong_usage_is_found_before_the_clock_is_created` | `command_line.rs` | passes, as case 2 does (F27) |
| 7 | `case_07_a_cleanup_reports_and_removes_and_a_second_one_finds_nothing` | `report.rs` | fails: G |
| 8 | `case_08_the_option_is_taken_in_front_of_the_command_and_behind_it` | `report.rs` | fails: G |
| 9 | `case_09_the_time_of_the_cleanup_is_the_time_of_the_test_clock` | `report.rs` | fails: E2 |
| 10 | `case_10_an_empty_data_root_without_rules_gives_the_shortest_report` | `report.rs` | fails: E2 |
| 11 | `case_11_the_option_wins_over_the_variable_that_names_a_file` | `settings.rs` | fails: G |
| 12 | `case_12_the_variable_names_the_file_and_a_setting_variable_overrides_it` | `settings.rs` | fails: G |
| 13 | `case_13_the_variables_alone_give_the_settings_when_no_file_is_named` | `settings.rs` | fails: G |
| 14 | `case_14_a_setting_variable_overrides_the_file` | `settings.rs` | fails: G |
| 15 | `case_15_a_file_that_is_named_by_its_name_alone_is_read_in_the_working_directory` | `settings.rs` | fails: G |
| 16 | `case_16_without_the_step_flag_the_variables_of_a_step_change_nothing` | `settings.rs` | fails: G |
| 17 | `case_17_a_variable_whose_value_is_not_utf_8_breaks_nothing` | `settings.rs` | fails: G |
| 18 | `case_18_a_step_takes_its_settings_from_its_variables` | `step.rs` | fails: G |
| 19 | `case_19_a_step_loads_no_configuration` | `step.rs` | fails: G |
| 20 | `case_20_a_step_without_rules_removes_nothing` | `step.rs` | fails: E2 |
| 21 | `case_21_a_step_without_its_data_root_does_not_fall_back_to_the_configuration` | `step.rs` | fails: E2 |
| 22 | `case_22_a_step_variable_that_is_refused_fails_the_step` | `step.rs` | fails: E2 |
| 23 | `case_23_a_named_file_that_is_missing_fails_the_command` | `failures.rs` | fails: E2 |
| 24 | `case_24_a_file_that_is_not_valid_fails_the_command` | `failures.rs` | fails: E2 |
| 25 | `case_25_a_variable_that_names_no_setting_fails_the_command` | `failures.rs` | fails: E2 |
| 26 | `case_26_a_root_that_is_left_to_its_default_fails_without_a_home_folder` | `failures.rs` | fails: E2 |
| 27 | `case_27_a_test_clock_file_that_is_missing_fails_the_command` | `failures.rs` | fails: E2 |
| 28 | `case_28_a_data_root_that_does_not_exist_is_refused_and_not_made` | `failures.rs` | fails: E2 |
| 29 | `case_29_a_data_root_that_is_a_file_is_refused` | `failures.rs` | fails: E2 |
| 30 | `case_30_a_data_root_at_or_above_the_home_folder_of_the_process_is_refused` | `failures.rs` | fails: E2 |
| 31 | `case_31_a_stop_keeps_the_lines_that_were_written_and_adds_one_on_standard_error` | `failures.rs` | fails: E2 |
| 32 | `case_32_a_size_rule_that_is_not_met_gives_the_whole_report_and_the_exit_code_1` | `failures.rs` | fails: E2. Its start, the synced file whose blocks the file system reports, holds on this machine |
| 33 | `case_33_a_standard_output_that_refuses_the_first_write_stops_the_cleanup` | `failures.rs` | fails: E2 |
| 34 | `case_34_the_log_of_the_daemon_is_trimmed_on_macos_and_left_alone_elsewhere` | `failures.rs` | fails: E2 |
| 35 | `case_35_a_look_fails_unless_the_folder_differs_exactly_as_it_says` | `helper.rs` | fails at (a): `unchanged()` returns where the case expects its panic, because the process removed nothing |
| 36 | `case_36_the_sandbox_is_a_folder_of_its_own_and_counts_what_it_starts` | `helper.rs` | fails: E2, at its one call. Everything it asserts of the sandbox and of `write_config` before that call holds |
| 37 | `case_37_a_text_that_is_no_plain_word_and_no_path_of_the_sandbox_is_refused` | `refusals.rs` | passes: no process is started. Parts (a) to (q) |
| 58 | `case_58_an_entry_below_the_sandbox_that_may_lead_out_is_refused` | `refusals.rs` | passes: no process is started. Parts (a) to (i); the second name of (e) and the socket of (i) could be made on this machine |
| 59 | `case_59_in_front_of_the_word_only_the_option_and_the_help_may_stand` | `refusals.rs` | passes: no process is started |
| 60 | `case_60_a_name_of_a_variable_that_is_no_plain_name_is_refused` | `refusals.rs` | passes: no process is started |
| 61 | `case_61_a_home_folder_that_is_no_path_of_the_sandbox_is_refused` | `refusals.rs` | passes: no process is started |
| 62 | `case_62_a_call_that_does_not_name_the_data_root_of_its_mode_is_refused` | `refusals.rs` | passes: no process is started |
| 63 | `case_63_a_configuration_file_that_the_helper_did_not_write_is_refused` | `refusals.rs` | passes: no process is started |
| 64 | `case_64_write_config_and_below_refuse_what_could_name_a_path_outside` | `refusals.rs` | passes: no process is started |
| 65 | `case_65_a_result_that_nobody_looked_at_fails_its_test` | `helper.rs` | passes: it starts `pero --config F --help prune` twice and expects the panic of the drop, an unchanged folder and `started()` 2; the case does not say what the call prints, so the output is not compared, and at this step it is the exit code 2 |
| 66 | `case_66_a_cleanup_needs_no_home_folder_when_its_roots_are_named` | `helper.rs` | fails: G |
| 67 | `case_67_the_crate_of_the_binary_calls_the_cleanup_once_behind_its_gate` | `source.rs` | fails: `crates/pero/src/prune.rs` does not exist. The part before that, the function of WG5 on texts that the test builds, holds |
| 69 | `prune::tests::case_69_new_refuses_the_user_root_and_makes_a_sandbox_for_another_user` | `src/prune.rs` | passes |
| 70 | `prune::tests::case_70_the_environment_of_a_call_is_cleared_and_set_and_its_folder_is_the_sandbox` | `src/prune.rs` | passes |
| 71 | `prune::tests::case_71_is_cleanup_looks_at_the_program_and_at_the_command_word` | `src/prune.rs` | passes |
| 72 | `prune::tests::case_72_spawn_refuses_a_command_of_the_cleanup_before_it_starts_anything` | `src/prune.rs` | passes |
| 73 | `prune::tests::case_73_the_harness_starts_the_cleanup_for_no_test` | `src/prune.rs` | passes |

Passing at step 2a: the cases 69 to 73 of the library, and of the target the cases 2, 6, 37 and 58 to 65. `scripts/check.sh` is red on this branch until the developer has built the command, because of the 36; it was not run at this step.

### Cases left out

None of kind A and none of kind H. The cases of kind U (38 to 49 and 74) are the developer’s, the cases 50 to 52, 54 and 55 are the integration tester’s, and the cases 56 and 57 are read by the code reviewer. Case 53 is below. The command of case 54 I ran once over the files of the target, staged: no line, in a comment neither.

### What was run

Each with a time limit, as an ordinary user, in the worktree, the output in `target/acc-233/`:

| Command | Log | Result |
| --- | --- | --- |
| `cargo test -p pero-acceptance --no-fail-fast`, before any file was changed | `before.log` | exit 0: 43 targets and the documentation tests, 2551 tests, all `ok` |
| `cargo test -p pero-acceptance --lib` | `lib-1.log` | 8 passed: the 3 of main and the cases 69 to 73 |
| `cargo fmt --all` | `fmt-1.log` | changed the new files alone |
| `cargo test -p pero-acceptance --test ops_wire_prune --no-fail-fast` | `target-1.log` | 11 passed, 36 failed, as the table has them |
| `cargo clippy --workspace --all-targets -- -D warnings` | `clippy-1.log` | exit 0, no warning |
| `cargo test -p pero-acceptance --no-fail-fast`, at the end | `after.log` | exit 101: 44 targets and the documentation tests, 2603 tests; the target `ops_wire_prune` alone has failures, its 36 |

Not run: anything on Linux, anything as the user root, `scripts/check.sh`, and the command itself, which does not exist yet. So no case of the target has been seen green against the product: every expected text of the cases 1 to 36 and 66 comes from `test-cases.md` and has met no binary. Where a test and the binary disagree after the developer’s first build, the test may be the one that is wrong; that goes through specification review, and the developer does not change the test.

### Case 53

The two runs were compared by the names of the tests, target by target (`target/acc-233/case53.py`, which reads the two logs and writes one text). Every one of the 2551 tests of the first run is in the second with the same result, `ok`; the difference is 0 lines. The second run has 52 tests more: the five of the cases 69 to 73 in the library target, which pass, and the 47 of the new target, of which the cases 2, 6, 37 and 58 to 65 pass. So no test of another task changed its result with the change of `child.rs` and `lib.rs`. As F27 says, the lines of the library target are not the same by the letter of the case: it gained five.

The two lists are at the end of this section, in “The two lists of case 53”, as one list with both results in front of every name. It is long, about 2600 lines, and nothing follows it in this file.

### How the helper keeps section 6, for the session that reads it

By the lines of `tests/acceptance/src/prune.rs`:

- WH1: `new` (line 336) asks for the user with `pero_platform::current_uid()` and hands it to the private `for_user` (342), which panics for the user 0 as its first statement and makes the temporary folder afterwards.
- WH2: `write_config` (453) checks the name, the data root and the lines before it creates anything, and opens the file with `OpenOptions::new().write(true).create_new(true)`. The sandbox keeps the path and the bytes in a map.
- WH3 and WG3: `run` (591) is the one place that builds a command on `pero_exe()`, after the checks, and starts it with `HeldChild::spawn_checked`. `started` counts after the start.
- WH4: `give_environment` (704) is the one function: `env_clear`, the variables of `variables` (674), `current_dir(TMP)`, `stdin(Stdio::null())`. The file has no `env_remove`.
- WH5: `checked` (757) makes the seven checks in their order, on bytes, and is the only code that makes a `Checked` (129), which has one private field and derives nothing. The walk of check `link` is `entry_that_may_lead_out` (217), with `symlink_metadata` and `MetadataExt::nlink`.
- WH6 and WH7: `run` takes the tree without `output` before and after, waits with `wait_for` inside `catch_unwind`, and on the panic of the watchdog calls `kill_and_collect` and goes on with the panic, as `Sandbox::run` does. It writes the call and what came back with `eprintln!`.
- WH8 and WH9: `unchanged` (992), `changed` (1009), and `Drop for Pruned` (1084).
- WG2: `is_cleanup` (139).

### For the designer

None of these changes an expected result of a case. They are readings that I had to take where the specification leaves a choice, and two places where a sentence does not hold by its letter.

- **`PruneSandbox::new` and the linter.** A public `new()` without arguments makes `clippy::new_without_default` fire, and the check has `-D warnings`. The specification gives the sandbox one constructor, so `new` carries `#[allow(clippy::new_without_default, reason = …)]` and the type has no `Default`.
- **F29, `--config` behind `--config`.** `is_cleanup`, check `front` and the list of the files that a call names (check `config`) each read their arguments in one walk from the left, in which an argument that is exactly `--config` takes the next argument as its value, whatever it is. So `front(&["--config", "--config"])` passes check `front`, and a third `--config` at the end is refused.
- **Check `config` walks the two lists apart**, the arguments in front of the word and those behind it. An argument `--config` that ends the list behind the word names no file.
- **Check `root`, `--step`.** A call is a call with `--step` when an argument behind the word is exactly `--step`, also when it stands directly behind a `--config` and would be its value for the parser. Such a call must then name the step variable, which is the stricter reading.
- **Check `root`, “exists”.** A configuration file that the call names exists when `symlink_metadata` of its path succeeds. What is there is judged by check `config`, which comes after it.
- **Check `config`, “nothing is at its path”.** Only the answer “not found” counts as nothing. Every other error of the look, a path below a regular file for one, refuses the call with `config`.
- **Check `link` looks at `TMP` itself** as well: it must be a folder.
- **Check `home`.** In the code `HOME` cannot be absent without `without_home`, because the helper sets it; the refusal for that is written and cannot be reached by a case.
- **WT4 and case 35.** WT4 and case 57 name the cases 37 and 64 for `/nonexistent-pero-233`. Case 35 (f) uses it as well, as a path of `rewritten` that `changed` must refuse, as `test-cases.md` writes it. Nothing is looked at there.
- **WT2 and case 65.** WT2 says that every case compares the whole output. Case 65 does not say what its second call prints, and case 53 wants it green at this step, where the binary answers with the exit code 2. So the test ends the call with `unchanged()` and compares no output; case 1 (a) compares the output of that command line.
- **Case 67 does more than the case asks**, in one point: before it reads the crate, the test runs the function of WG5 on a model that it builds, a gated file that breaks no rule, and on the five built lists and three more faults (the gated file missing, a line between the gate and `run`, the one call in the function of the test build). That part holds at step 2a. It asks nothing more of the developer.
- **Case 67, what a text search means.** The call counts wherever it stands, in a comment and in a text too, and the gated function ends at the first line that is exactly `}`.
- **Case 53, the lists in this file.** They make this file about 200 KB longer. They are also in `target/acc-233/before.log` and `after.log`, which the worktree keeps until it is removed.
- **`make_root`** creates the folder with its parents and nothing more. `full` of this target leaves out one assertion of the copy in `ops_prune`: that the marker of the run below `active/` is there or gone after `write_run_state`. A case of this task names no path below a data root itself, and that assertion is a test of the store.

### For the developer

- The 36 tests fail for one reason, the missing command. Do not change a file under `tests/acceptance/`; where a test seems wrong, write it to this file and say so, and it goes through specification review.
- The cases 2 and 6 pass already, on the answer of `clap` to a command it does not know. They must stay green with the command: the exit code 2, a standard error that contains `Usage`, an empty standard output, an unchanged folder.
- Every case compares the whole standard output and the whole standard error. The command writes nothing else to either: no log line, no warning.
- Case 67 reads every `.rs` file below `crates/pero`. It needs `crates/pero/src/prune.rs`; in it the line `#[cfg(not(test))]` directly above a line that begins with `pub(crate) async fn run(`, exactly once, with no attribute and no comment between the two; the text of the call exactly once in the whole crate, between those lines and the first line after them that is exactly `}`. A comment or a doc comment that writes the call out counts as a call, so name the cleanup in words. No file holds `use pero_ops` or `CARGO_BIN_EXE`, in a comment neither.
- To see a call and what came back: `cargo test -p pero-acceptance --test ops_wire_prune case_07 -- --nocapture`. A failing test prints them without the flag.
- The cases 32 and 34 write files of 16 MiB into their temporary folder; that is by design.
- Never start the command by hand; the top of this file says what may be run.

### Leftovers of step 2a

Nothing was removed with `rm`. In the worktree, ignored by git, and gone with `cargo clean` there or with the removal of the worktree:

- `target/acc-233/`, about 1 MB: `before.log`, `after.log`, `lib-1.log`, `fmt-1.log`, `fmt-2.log`, `target-1.log`, `clippy-1.log`, the script `case53.py`, and its outputs `case53-appendix.md` and `selfcheck.md`.
- The build output of the acceptance crate and of the workspace under `target/debug/`.

Nothing was written outside the worktree but the temporary folders of the tests, which their `TempDir` removed: after the last run the temporary folder of the system holds no folder of a `PruneSandbox`. No process of a test is running.

### The two lists of case 53

- The lists are in `tasks/233-ops-wire-prune/case-53-lists.md`, moved out of this file unchanged, so that a session that reads this file does not read 200 KB of test names. Where a sentence above says that they stand in this file, it means that file.
- The totals: 2551 tests in the first run, all `ok`; 2603 in the second; 0 differences by name among the 2551; the 52 added are the five of the cases 69 to 73 in the library target, which pass, and the 47 of the target `ops_wire_prune`, of which 11 pass and 36 fail.
- They were made from `target/acc-233/before.log` and `target/acc-233/after.log`, by `target/acc-233/case53.py`.

## Development 1

Step 3, iteration 1, on `02a58df`. No file under `tests/acceptance/` was touched, and nothing outside the crate `pero` but `Cargo.lock` and this file. The `pero` binary was never started by hand; the tests started it, through `PruneSandbox`.

### What was built, file by file

- `crates/pero/src/prune.rs` (new, 99 lines): the module of section 5.4. `settings`, `home` and `context` are given values and read nothing themselves. `run` stands twice: the real one, the call of section 5.5 word for word, with `#[cfg(not(test))]` on the line directly above `pub(crate) async fn run(`; and the twin of a test build under `#[cfg(test)]`, which is `Err(CommandError::TestBuild)` and nothing else. The doc comments stand above the attributes. The module documentation says what WW5 asks and names the cleanup in words.
- `crates/pero/src/main.rs`: `Cli::config`, the global option, with the doc comment of section 5.2; `Commands::Prune(pero_ops::PruneArgs)`; the variants `Config`, `StepVars`, `Cleanup` and, in a test build only, `TestBuild` of `CommandError`; `parse` in the four steps of section 5.3; the new private functions `command_of` (the walk of step 1, used for the added usage and for the three wrong usages), `refusal`, `is_config_with_value`, `config_count` and `reads_config`; `command` takes the option as its second argument, and `run` passes `cli.config`; the arm `Commands::Prune(args) => prune::run(args, config.as_deref(), clock.now()).await?`. The module documentation names the command `prune`.
- `crates/pero/src/tests.rs`: the unit cases below; the test of the commands of the top-level command gains `prune` (and its name says “its commands” and no longer “three”); the line of M3 is `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`; the test of the unchanged answers gains `pero prune extra` and `pero prune --frob`.
- `crates/pero/Cargo.toml`: `pero-config` and `pero-ops`, each `workspace = true`. `Cargo.lock`: two lines in the entry of `pero`, no `[[package]]`.

Where 300 finds the refusal of `--config` with `daemon`, `run` and `wrapper` (A1): the function `reads_config` in `main.rs`, a `match` without a wildcard arm, with the comment that names task 300 at the arms of `Daemon` and `Run`.

`clippy::result_large_err` did not refuse `CommandError`; nothing is boxed, and there is no `allow`.

### The order of the work (F31)

1. `crates/pero/src/prune.rs` was written first, with both `run` functions.
2. Then the manifest, and `main.rs` with the arm that calls `prune::run` only, and the unit tests, case 74 among them. The text of the call of the cleanup never stood in `main.rs` or `tests.rs`.
3. The first cargo command on that tree was `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone. Its output:

   ```text
   running 1 test
   test source::case_67_the_crate_of_the_binary_calls_the_cleanup_once_behind_its_gate ... ok

   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out; finished in 0.01s
   ```

4. Only then `cargo test -p pero`, `cargo fmt --all`, the target `ops_wire_prune`, the linter and `scripts/check.sh`. The target passed again after `cargo fmt --all`, case 67 included.

No unit test reads a variable of its process or calls a function of `pero-ops` that cleans; the crate has no library target.

### Departures from the specification

None. Two readings, for the reviewer:

- `parse` decides “the text has no line that begins with `Usage: `” on the rendered text of the answer, as step 1 of section 5.3 says, and no longer on the kind of the error.
- “`--config` given” in steps 3 and 4 is `cli.config.is_some()`, which for a command line that `clap` accepted is the same as a count of 1.

### The unit cases, all in `crates/pero/src/tests.rs`

| Case | Test |
| --- | --- |
| 38 | `prune_and_the_option_config_are_parsed_in_both_places` |
| 39 | `the_wrong_usages_that_the_parser_finds_show_a_usage` |
| 40 | `the_option_config_is_counted_and_refused_when_it_is_given_twice` |
| 41 | `the_option_config_is_refused_with_a_command_that_reads_no_configuration` |
| 42 | `the_option_config_is_refused_with_step_after_the_other_refusals` |
| 43 | `a_refused_name_shows_the_usage_of_run_and_the_helps_name_prune`, and the lists of `the_other_answers_of_the_parser_are_unchanged` |
| 44 | `without_step_the_settings_are_those_of_the_configuration` |
| 45 | `without_step_a_root_that_is_not_set_is_the_default_below_home_and_a_refusal_is_the_error` |
| 46 | `with_step_the_settings_are_those_of_the_step_variables_and_nothing_else` |
| 47 | `the_home_folder_is_the_last_pair_named_home_when_it_is_utf8_and_not_empty` |
| 48 | `the_context_holds_the_time_the_system_the_user_and_the_home_folder` |
| 49 | `the_errors_of_the_libraries_keep_their_texts` |
| 74 | `in_a_test_build_the_command_prune_refuses_and_reads_nothing` |

The third error of case 49 is made with `pero_config::Config::load(None, &Environment::default())`, an empty environment that the test builds: no file and no variable of the process is read.

### What was run, on macOS as a normal user

- `scripts/check.sh`: green, “all checks passed”. 72 lines `test result: ok. N passed`, the sum of N is 3 539, no `FAILED`. Of them the acceptance crate: 45 lines, 2 603 tests.
- `cargo test -p pero`: 33 passed.
- `cargo test -p pero-acceptance --test ops_wire_prune`, three times: 47 passed each time (with the 5 unit cases of the library, all 52 frozen tests pass).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean. Nothing else was run for Linux, and no test ran there.
- No run showed a path outside a temporary folder of a test: every test of the target passed, and each compares the whole output of its calls.

### Leftovers

Nothing was removed with `rm`. In the worktree, ignored by git, gone with `cargo clean` there or with the removal of the worktree: `target/dev1-233/` with the logs `case67-1.log`, `pero-1.log`, `fmt.log`, `owp-1.log`, `owp-2.log`, `owp-3.log`, `clippy-1.log`, `clippy-linux.log` and `check-1.log`, and the build output under `target/debug/` and `target/x86_64-unknown-linux-gnu/`. Nothing was written outside the worktree but the temporary folders of the tests, which their `TempDir` removed.

## Code review 1

Step 4, iteration 1, on `d1977bd`. The review is `code-review-1.md`: approved, three P3 findings. No file of the source tree was changed, and the `pero` binary was never started by hand.

### Leftovers of code review 1

Nothing was removed with `rm`. In the worktree, ignored by git, below `target/cr1-233/`:

- `logs/`: the logs of the check, of the Linux linter and of the runs with seeded faults.
- `ws/` (8.6 MB): a scratch copy of the workspace, equal to the worktree again.
- `build/` (1.5 GB): the build output of that copy. `cargo clean --manifest-path target/cr1-233/ws/Cargo.toml --target-dir …/target/cr1-233/build` was refused with `missing or invalid CACHEDIR.TAG file`, and nothing else was tried. The `pero` binary in it is built from the unchanged source.
- `home/` and `mutants/`: two empty folders.

They go with the removal of the worktree. Nothing was written outside the worktree but the temporary folders of the tests, which their `TempDir` removed, and `~/.pero` does not exist.

## Publish

Step publish, attempt 1, on `86a77a8`. No code and no test was changed, and the `pero` binary was never started by hand.

- `ls -d ~/.pero` at the start: no such file or directory.
- `git status --porcelain`: empty. `git fetch origin`, then `git merge origin/main --no-edit`: already up to date.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, on macOS: exit code 0, “all checks passed”. 72 lines `test result: ok.`, 3539 tests passed, 0 failed, 0 ignored. `ops_wire_prune`: 47 passed; case 34 compared the report of macOS, with the trimmed log.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `cargo build --workspace --locked`: clean.
- Freeze: `git diff --exit-code 02a58df HEAD -- tests/acceptance/` exits 0, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists exactly the 13 files of the task.

### Leftovers of the publish

Nothing was removed with `rm`. In the worktree, ignored by git, below `target/publish-233/`: the logs `case67.log`, `check.log`, `clippy-linux.log` and `build.log`, the body of the pull request, and whatever is saved from the GitHub run. They go with the removal of the worktree.
