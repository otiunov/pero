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

Made by `target/acc-233/case53.py` from `target/acc-233/before.log` (the branch after the merge of main, before any file was changed) and `target/acc-233/after.log` (the files of this step). For each target the lines `test <name> ... <result>` of the two runs, sorted by name, as one line for each test: the result of the first run, the result of the second, the name. A `-` stands where a run does not have the test.

The first run has 44 targets and 2551 tests, the second 45 targets and 2603 tests, the documentation tests counted as a target. Tests of the first run whose result differs in the second, or that the second run does not have: 0.

| Target | Tests before | ok before | Tests after | ok after | FAILED after |
| --- | --- | --- | --- | --- | --- |
| `lib` | 3 | 3 | 8 | 8 | 0 |
| `access` | 56 | 56 | 56 | 56 | 0 |
| `api_server` | 48 | 48 | 48 | 48 | 0 |
| `api_stub` | 59 | 59 | 59 | 59 | 0 |
| `api_stub_apply` | 38 | 38 | 38 | 38 | 0 |
| `api_stub_log` | 42 | 42 | 42 | 42 | 0 |
| `api_stub_runs` | 40 | 40 | 40 | 40 | 0 |
| `config_access` | 42 | 42 | 42 | 42 | 0 |
| `config_main` | 62 | 62 | 62 | 62 | 0 |
| `config_open` | 31 | 31 | 31 | 31 | 0 |
| `config_secrets` | 64 | 64 | 64 | 64 | 0 |
| `config_sources` | 60 | 60 | 60 | 60 | 0 |
| `config_spaces` | 72 | 72 | 72 | 72 | 0 |
| `contracts_api` | 85 | 85 | 85 | 85 | 0 |
| `contracts_api_workflows_daemon` | 64 | 64 | 64 | 64 | 0 |
| `contracts_foundation` | 92 | 92 | 92 | 92 | 0 |
| `contracts_state` | 50 | 50 | 50 | 50 | 0 |
| `contracts_step_log` | 57 | 57 | 57 | 57 | 0 |
| `contracts_step_log_state` | 20 | 20 | 20 | 20 | 0 |
| `contracts_workflow` | 74 | 74 | 74 | 74 | 0 |
| `dashboard_ui` | 49 | 49 | 49 | 49 | 0 |
| `ops_prune` | 93 | 93 | 93 | 93 | 0 |
| `ops_wire_prune` | 0 | 0 | 47 | 11 | 36 |
| `platform` | 64 | 64 | 64 | 64 | 0 |
| `platform_group_members` | 15 | 15 | 15 | 15 | 0 |
| `platform_open` | 30 | 30 | 30 | 30 | 0 |
| `preflight_layers` | 105 | 105 | 105 | 105 | 0 |
| `skeleton` | 43 | 43 | 43 | 43 | 0 |
| `state_history` | 62 | 62 | 62 | 62 | 0 |
| `state_logs` | 67 | 67 | 67 | 67 | 0 |
| `state_prune` | 73 | 73 | 73 | 73 | 0 |
| `state_runs` | 76 | 76 | 76 | 76 | 0 |
| `state_workflows` | 95 | 95 | 95 | 95 | 0 |
| `workflow_cron` | 195 | 195 | 195 | 195 | 0 |
| `workflow_parse` | 196 | 196 | 196 | 196 | 0 |
| `workflow_validate` | 161 | 161 | 161 | 161 | 0 |
| `wrapper_grace_group` | 5 | 5 | 5 | 5 | 0 |
| `wrapper_links` | 16 | 16 | 16 | 16 | 0 |
| `wrapper_links_pure` | 22 | 22 | 22 | 22 | 0 |
| `wrapper_log_cap` | 7 | 7 | 7 | 7 | 0 |
| `wrapper_log_cap_pure` | 22 | 22 | 22 | 22 | 0 |
| `wrapper_logs` | 25 | 25 | 25 | 25 | 0 |
| `wrapper_logs_pure` | 49 | 49 | 49 | 49 | 0 |
| `wrapper_run` | 22 | 22 | 22 | 22 | 0 |
| `doc-tests pero_acceptance` | 0 | 0 | 0 | 0 | 0 |

`lib`:

```text
ok ok daemon::tests::case_44_terminate_sends_nothing_for_a_daemon_that_wait_ready_collected
ok ok daemon::tests::case_45_drop_sends_nothing_for_a_daemon_that_wait_ready_collected
ok ok daemon::tests::case_46_drop_of_a_held_daemon_signals_its_group_and_ends_it
- ok prune::tests::case_69_new_refuses_the_user_root_and_makes_a_sandbox_for_another_user
- ok prune::tests::case_70_the_environment_of_a_call_is_cleared_and_set_and_its_folder_is_the_sandbox
- ok prune::tests::case_71_is_cleanup_looks_at_the_program_and_at_the_command_word
- ok prune::tests::case_72_spawn_refuses_a_command_of_the_cleanup_before_it_starts_anything
- ok prune::tests::case_73_the_harness_starts_the_cleanup_for_no_test
```

`access`:

```text
ok ok answers::case_50_every_refusal_has_its_error_kind_its_status_and_its_text
ok ok answers::case_51_the_cause_of_a_failed_lookup_is_in_the_chain_and_not_in_the_answer
ok ok answers::case_52_the_answer_does_not_tell_a_space_that_is_not_there_from_one_that_is_hidden
ok ok answers::case_54_a_daemon_without_any_configuration_of_access_serves_its_owners_only
ok ok check_all::case_40_without_a_space_the_scope_holds_the_spaces_with_at_least_the_level
ok ok check_all::case_41_a_caller_with_a_level_nowhere_is_not_refused
ok ok check_all::case_42_an_administrator_has_every_space_of_the_map
ok ok check_all::case_43_a_member_of_every_other_space_does_not_get_the_system_space
ok ok check_all::case_44_a_scope_holds_its_entries
ok ok check_space::case_31_the_scope_holds_the_level_of_the_caller_and_not_the_level_that_was_asked
ok ok check_space::case_32_of_several_grants_the_highest_counts
ok ok check_space::case_33_a_subject_matches_by_its_kind_and_names_are_compared_exactly
ok ok check_space::case_34_a_space_that_is_not_there_and_one_without_a_level_give_one_value
ok ok check_space::case_35_a_space_without_grants_is_for_administrators_only
ok ok check_space::case_36_an_administrator_has_that_level_in_every_space_of_the_map_and_in_no_other
ok ok check_space::case_37_with_no_mapping_at_all_an_owner_is_an_administrator_and_nobody_else_has_a_level
ok ok check_space::case_38_a_level_is_not_inherited_and_the_name_of_a_space_gives_nothing
ok ok check_space::case_39_a_level_below_the_one_that_is_needed_is_forbidden
ok ok command::case_45_a_caller_with_the_level_is_admitted_with_its_identity_and_its_scope
ok ok command::case_46_a_caller_without_an_identity_is_refused_before_the_check
ok ok command::case_47_the_check_gets_the_identity_the_space_of_the_request_and_the_level_of_the_command
ok ok command::case_48_the_refusals_of_the_check_become_the_refusals_of_the_command
ok ok command::case_49_a_request_without_a_space_is_admitted_with_the_spaces_of_the_caller
ok ok identity::case_04_an_identity_is_a_name_a_set_of_groups_and_the_owner_mark
ok ok identity::case_05_the_actor_of_an_identity_is_a_user_with_its_name
ok ok kept::case_13_an_answer_is_used_for_less_than_60_seconds_after_its_own_lookup
ok ok kept::case_14_an_answer_from_the_future_of_the_clock_is_not_used
ok ok kept::case_15_no_such_user_is_an_answer_and_is_kept_too
ok ok kept::case_16_a_failure_is_not_kept
ok ok kept::case_17_a_user_that_is_removed_is_known_for_less_than_60_seconds_more
ok ok kept::case_18_a_level_that_a_group_gave_ends_less_than_60_seconds_after_the_user_left_it
ok ok kept::case_19_the_age_of_an_answer_counts_from_the_start_of_its_lookup
ok ok kept::case_23_nothing_waits_on_the_clock_while_no_call_is_in_flight
ok ok kept::case_64_a_kept_answer_that_ran_out_never_stands_in_for_a_failed_lookup
ok ok kept::case_65_an_owner_whose_lookup_fails_is_let_in_without_the_answer_that_ran_out
ok ok mapping::case_27_a_map_holds_what_it_was_given
ok ok mapping::case_28_a_map_with_an_empty_name_or_an_administrator_grant_is_refused
ok ok mapping::case_29_whether_a_map_names_somebody_other_than_one_user
ok ok mapping::case_30_a_subject_is_a_user_or_a_group_by_name
ok ok real_system::case_24_the_user_of_the_test_and_the_user_id_0_are_owners_of_its_daemon
ok ok real_system::case_25_the_daemon_of_a_user_id_that_nobody_has
ok ok real_system::case_26_the_user_database_of_the_system_is_the_one_of_the_platform_module
ok ok surface::case_01_every_item_of_the_interface_is_at_the_crate_root_and_the_constants_have_their_values
ok ok surface::case_02_the_traits_of_the_types_and_the_signatures_of_the_methods
ok ok surface::case_03_both_interfaces_are_implemented_outside_the_crate_and_admit_does_not_wait
ok ok waiting::case_20_the_thread_of_the_runtime_is_free_while_a_lookup_waits
ok ok waiting::case_21_the_lookups_of_two_user_ids_run_at_the_same_time
ok ok waiting::case_22_a_call_that_is_dropped_while_its_lookup_runs_leaves_the_value_usable
ok ok who::case_06_a_user_has_its_name_and_groups_and_the_lookup_is_on_another_thread
ok ok who::case_07_the_user_of_the_daemon_and_the_user_id_0_are_owners
ok ok who::case_08_a_user_id_without_a_user_is_an_unknown_user
ok ok who::case_09_a_lookup_that_fails_is_returned_with_its_cause
ok ok who::case_10_a_lookup_that_panics_did_not_finish_and_the_value_works_afterwards
ok ok who::case_11_an_owner_without_a_user_is_let_in_under_its_user_id
ok ok who::case_12_an_owner_is_never_refused_whatever_the_lookup_does
ok ok who::case_55_outside_a_runtime_no_lookup_is_made_and_an_owner_is_let_in
```

`api_server`:

```text
ok ok commands::case_44_a_command_runs_to_its_end_without_its_client
ok ok commands::case_45_connections_do_not_wait_for_each_other_and_commands_are_not_put_in_an_order
ok ok commands::case_48_a_status_from_200_to_599_is_sent_unchanged_and_any_other_is_internal
ok ok commands::case_49_a_dispatch_that_panics_is_answered_internal_and_the_server_goes_on
ok ok commands::case_50_the_dispatch_gets_the_routed_command_the_caller_of_the_peer_and_the_whole_body
ok ok commands::case_52_the_server_does_not_limit_the_size_of_an_answer
ok ok commands::case_54_the_socket_file_has_the_mode_of_its_access
ok ok commands::case_56_a_connection_without_a_byte_is_nothing
ok ok commands::case_57_the_route_decides_before_the_body_does_and_the_body_is_read_first
ok ok daemon_limits::case_33_a_request_that_is_whole_29_seconds_after_its_connection_is_served
ok ok daemon_limits::case_34_a_connection_whose_request_is_not_whole_after_30_seconds_is_closed_without_an_answer
ok ok daemon_limits::case_35_a_connection_beyond_the_limit_waits_until_an_open_one_has_ended
ok ok daemon_limits::case_36_the_time_limit_closes_idle_connections_and_makes_room
ok ok protocol::case_20_every_command_reads_its_own_request_before_anything_else
ok ok protocol::case_21_workflow_schema_answers_with_the_schema_of_the_contracts
ok ok protocol::case_22_a_body_that_is_no_request_of_workflow_schema_is_answered_with_the_error_of_the_contracts
ok ok protocol::case_23_every_answer_has_the_headers_of_one_json_answer_on_a_connection_that_closes
ok ok protocol::case_24_a_connection_carries_one_request_and_a_second_one_is_not_answered
ok ok protocol::case_25_the_method_is_taken_byte_for_byte_and_the_path_is_looked_at_first
ok ok protocol::case_26_the_target_is_what_the_request_line_holds_up_to_a_fragment
ok ok protocol::case_27_a_chunked_body_is_read_from_its_chunks
ok ok protocol::case_28_a_body_that_is_cut_or_broken_is_no_request_and_gets_no_answer
ok ok protocol::case_29_a_client_that_closes_its_sending_side_after_a_whole_request_gets_the_answer
ok ok protocol::case_30_bytes_that_are_no_http_request_reach_no_command_and_leave_the_daemon_serving
ok ok protocol::case_31_a_head_within_the_limits_is_served_and_one_beyond_them_reaches_no_command
ok ok protocol::case_32_expect_100_continue_gets_the_interim_answer_before_the_body_is_sent
ok ok protocol::case_37_the_api_can_be_called_with_curl
ok ok socket_file::case_01_the_socket_file_of_the_daemon_is_a_socket_with_the_mode_0600
ok ok socket_file::case_02_a_socket_file_that_a_killed_daemon_left_is_removed_and_the_daemon_starts
ok ok socket_file::case_03_a_socket_file_that_nobody_listens_on_is_removed_and_the_daemon_starts
ok ok socket_file::case_04_a_socket_that_a_process_listens_on_is_refused_after_one_look_without_a_byte
ok ok socket_file::case_05_a_second_daemon_on_the_same_socket_is_refused_and_the_first_keeps_its_file
ok ok socket_file::case_06_a_regular_file_at_the_socket_path_is_refused_and_left_alone
ok ok socket_file::case_07_a_folder_at_the_socket_path_is_refused_and_left_alone
ok ok socket_file::case_08_a_link_at_the_socket_path_is_refused_whatever_it_points_to
ok ok socket_file::case_09_a_socket_path_that_ends_with_a_slash_is_refused_as_a_folder
ok ok socket_file::case_10_a_socket_path_in_a_folder_that_does_not_exist_fails_the_start_and_creates_no_folder
ok ok socket_file::case_11_a_socket_path_that_is_too_long_fails_the_start_and_creates_nothing
ok ok socket_file::case_12_connections_without_a_command_do_not_hold_the_stop_and_get_no_answer
ok ok stop::case_40_a_stop_answers_unavailable_and_waits_for_the_command_in_flight
ok ok stop::case_41_while_the_server_stops_the_route_answers_as_always
ok ok stop::case_42_a_stop_drops_a_command_that_is_still_running_after_the_drain_time
ok ok stop::case_43_a_connection_without_a_command_does_not_hold_the_stop
ok ok stop::case_55_a_stop_removes_only_the_socket_file_that_the_server_created
ok ok time_limits::case_46_a_request_has_30_seconds_from_the_moment_its_connection_is_accepted
ok ok time_limits::case_47_an_idle_server_and_a_running_command_hold_no_sleep
ok ok time_limits::case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time
ok ok time_limits::case_53_a_connection_beyond_the_limit_is_accepted_only_when_an_open_one_is_no_longer_open
```

`api_stub`:

```text
ok ok callers::case_15_a_user_id_that_the_seed_does_not_have_is_nobody
ok ok callers::case_16_the_request_is_read_before_the_caller_is_looked_at
ok ok callers::case_17_a_space_without_a_level_and_a_space_that_does_not_exist_answer_alike
ok ok callers::case_18_a_reader_may_not_pause_and_may_not_resume
ok ok callers::case_19_the_first_failing_check_answers
ok ok callers::case_20_an_administrator_has_every_space_without_a_grant
ok ok callers::case_21_a_caller_with_a_level_in_no_space_gets_what_a_daemon_without_spaces_gives
ok ok daemon::case_43_daemon_status_shows_the_spaces_of_the_caller_with_what_they_inherit
ok ok daemon::case_44_daemon_status_has_the_level_of_the_caller_and_hides_a_parent_without_one
ok ok daemon::case_45_a_space_takes_its_zone_and_its_pools_from_the_nearest_that_has_them
ok ok daemon::case_46_a_space_with_nothing_set_has_the_defaults
ok ok daemon::case_47_the_version_and_the_global_load_are_the_same_for_every_caller
ok ok daemon::case_48_daemon_status_is_a_success_with_exactly_the_spaces_of_the_caller
ok ok daemon::case_49_secret_names_answers_the_names_of_the_parent_and_of_the_space
ok ok daemon::case_50_secret_names_of_a_parent_of_its_children_and_of_a_space_alone
ok ok daemon::case_51_secret_names_is_a_success_or_a_hidden_space_for_every_caller
ok ok daemon::case_52_space_vars_answers_the_variables_where_the_nearer_one_wins
ok ok daemon::case_53_space_vars_of_the_daemon_of_a_parent_and_of_a_space
ok ok daemon::case_54_space_vars_is_a_success_or_a_hidden_space_for_every_caller
ok ok daemon::case_55_the_read_commands_of_the_daemon_change_nothing
ok ok pause::case_34_a_resume_records_the_time_of_the_clock_and_the_name_of_the_caller
ok ok pause::case_35_a_pause_of_a_paused_workflow_succeeds_and_records_nothing
ok ok pause::case_36_a_pause_records_a_state_also_when_the_default_of_the_space_already_pauses
ok ok pause::case_37_a_resume_records_a_state_also_when_the_default_of_the_space_already_runs
ok ok pause::case_38_a_pause_of_a_workflow_that_runs_on_its_schedule_switches_it_off
ok ok pause::case_39_a_command_that_asks_for_what_the_last_one_set_keeps_its_time_and_its_name
ok ok pause::case_40_a_workflow_without_a_schedule_to_pause_is_paused_and_resumed_all_the_same
ok ok pause::case_41_a_pause_and_a_resume_of_a_workflow_that_the_space_does_not_have_are_not_found
ok ok pause::case_42_a_resume_changes_nothing_but_the_paused_state_of_the_one_workflow
ok ok seed::case_01_a_new_seed_is_the_default_and_has_no_user_no_space_and_the_default_load
ok ok seed::case_02_a_later_call_with_the_same_key_takes_the_place_of_the_earlier_one
ok ok seed::case_03_the_order_of_the_calls_does_not_matter
ok ok seed::case_04_two_seeds_are_equal_exactly_when_they_hold_the_same_values
ok ok seed::case_05_the_readers_return_what_workflow_and_paused_set
ok ok seed::case_06_a_seed_that_names_a_space_without_defining_it_is_refused
ok ok seed::case_07_a_space_that_is_its_own_parent_and_a_parent_with_a_parent_are_refused
ok ok seed::case_08_administrators_and_grants_that_the_access_map_refuses_are_refused
ok ok seed::case_09_a_workflow_whose_file_does_not_read_or_does_not_fit_its_record_is_refused
ok ok seed::case_10_the_checks_of_a_seed_come_in_their_order
ok ok seed::case_11_a_seed_with_what_this_task_does_not_check_is_accepted
ok ok seed::case_12_a_paused_state_without_a_record_is_kept_and_is_no_workflow
ok ok socket::case_56_the_stub_is_served_by_the_real_server
ok ok socket::case_57_a_resume_on_the_socket_is_read_back_while_the_server_runs
ok ok socket::case_58_the_peer_of_a_connection_is_nobody_for_a_seed_without_users
ok ok socket::case_59_the_peer_of_a_connection_has_the_level_that_the_seed_gives_its_name
ok ok value::case_13_the_stub_is_a_shared_value_whose_snapshot_is_its_state
ok ok value::case_14_every_served_command_is_complete_at_the_first_poll
ok ok workflows::case_22_workflow_list_without_a_space_lists_every_space_of_the_caller
ok ok workflows::case_23_workflow_list_without_a_space_holds_nothing_of_another_space
ok ok workflows::case_24_workflow_list_with_a_space_lists_that_space
ok ok workflows::case_25_a_space_without_workflows_is_an_empty_list_and_never_not_found
ok ok workflows::case_26_the_list_is_ordered_by_space_and_then_by_name
ok ok workflows::case_27_workflow_list_is_a_success_or_a_hidden_space_for_every_caller
ok ok workflows::case_28_workflow_show_answers_the_record_the_definition_and_the_text
ok ok workflows::case_29_workflow_show_of_an_applied_and_of_a_built_in_workflow
ok ok workflows::case_30_the_text_is_kept_byte_for_byte_and_the_workflow_is_the_one_of_the_space
ok ok workflows::case_31_workflow_show_of_a_workflow_that_the_space_does_not_have_is_not_found
ok ok workflows::case_32_workflow_show_answers_alike_for_every_state_of_a_workflow
ok ok workflows::case_33_workflow_schema_is_the_same_answer_for_every_caller_and_every_seed
```

`api_stub_apply`:

```text
ok ok apply::case_16_an_apply_creates_a_workflow_that_the_commands_of_154_then_answer_for
ok ok apply::case_17_an_apply_of_other_bytes_replaces_the_accepted_version
ok ok apply::case_18_an_apply_of_the_accepted_bytes_keeps_the_version_and_takes_the_source_root
ok ok apply::case_19_an_apply_of_the_accepted_bytes_changes_nothing_but_the_source_root
ok ok apply::case_20_an_apply_in_a_folder_managed_space_is_a_conflict_that_names_the_space
ok ok apply::case_21_a_text_that_fails_layer_1_is_invalid_whatever_the_base_version_is
ok ok apply::case_22_a_text_that_fails_layer_2_is_refused_with_the_report_of_the_check
ok ok apply::case_23_a_base_version_that_is_not_the_accepted_one_is_a_conflict
ok ok apply::case_24_a_base_version_guards_a_change_and_an_earlier_text_is_a_new_version
ok ok apply::case_25_the_workflow_of_an_apply_is_the_one_of_its_space_with_the_name_of_the_file
ok ok apply::case_26_a_built_in_workflow_is_replaced_like_any_other
ok ok apply::case_27_a_workflow_that_is_replaced_keeps_its_paused_state
ok ok callers::case_01_the_caller_the_space_and_the_level_come_before_the_command
ok ok callers::case_02_a_body_that_is_no_request_is_refused_whoever_calls
ok ok check::case_03_a_text_that_does_not_read_has_the_report_of_layer_1
ok ok check::case_04_a_text_with_faults_has_every_finding_of_layer_1_in_its_order
ok ok check::case_05_the_cron_and_zone_faults_of_102_are_findings_of_layer_1
ok ok check::case_06_a_file_that_passes_has_three_layers_and_a_folder_for_every_command
ok ok check::case_07_the_report_does_not_depend_on_the_caller_or_on_an_accepted_workflow
ok ok check::case_08_commands_are_the_steps_in_the_order_of_the_file_and_then_the_five_lists
ok ok check::case_09_a_directory_under_the_source_without_a_source_root_is_a_finding_of_its_command
ok ok check::case_10_findings_without_a_step_come_first_and_then_those_of_the_commands
ok ok check::case_11_layer_2_accepts_the_names_that_the_commands_of_154_show
ok ok check::case_12_the_check_works_alike_in_a_folder_managed_space
ok ok check::case_13_a_probe_that_fails_is_one_finding_of_its_step_and_refuses_no_apply
ok ok check::case_14_every_probe_is_looked_at_and_a_later_code_takes_the_place_of_an_earlier_one
ok ok check::case_15_no_probe_is_looked_at_when_an_earlier_layer_has_a_finding
ok ok delete::case_28_a_delete_removes_the_record_and_the_text_and_nothing_else
ok ok delete::case_29_a_deleted_workflow_does_not_exist_for_any_command
ok ok delete::case_30_a_delete_in_a_folder_managed_space_is_a_conflict_that_names_the_space
ok ok delete::case_31_a_delete_of_a_workflow_that_the_space_does_not_have_is_not_found
ok ok delete::case_32_a_delete_leaves_every_other_workflow_and_the_codes_of_the_seed
ok ok delete::case_33_a_workflow_whose_file_the_space_would_refuse_is_deleted_like_any_other
ok ok delete::case_34_a_built_in_workflow_is_deleted_like_any_other
ok ok delete::case_35_an_apply_after_a_delete_creates_the_workflow_again
ok ok socket::case_37_the_three_commands_are_served_by_the_real_server
ok ok socket::case_38_the_errors_of_the_three_commands_on_the_socket_change_nothing
ok ok value::case_36_a_stub_made_from_a_snapshot_answers_as_the_stub_does
```

`api_stub_log`:

```text
ok ok answer::case_08_the_tail_holds_the_entries_with_their_positions_and_the_end
ok ok answer::case_09_a_tail_takes_entries_from_the_end_within_the_limits
ok ok answer::case_10_a_forward_read_starts_at_a_position_of_the_log_and_at_no_other
ok ok answer::case_11_a_forward_read_ends_at_the_entry_that_a_limit_refuses
ok ok answer::case_12_the_note_stands_at_the_position_of_the_first_dropped_entry
ok ok answer::case_13_the_positions_are_those_of_the_file_with_the_same_entries
ok ok answer::case_14_the_note_at_an_end_of_a_log
ok ok answer::case_15_the_largest_log_keeps_its_positions_as_whole_numbers
ok ok answer::case_16_the_text_of_an_entry_is_returned_byte_for_byte
ok ok attempts::case_29_the_attempt_is_the_one_that_the_request_names_or_the_latest
ok ok attempts::case_30_a_new_attempt_beside_a_follower_of_the_first
ok ok attempts::case_31_a_step_without_a_state_or_without_the_attempt_is_not_found
ok ok attempts::case_32_the_command_of_a_hook_has_a_log_like_a_step
ok ok attempts::case_33_an_address_without_a_run_is_not_found
ok ok attempts::case_34_a_log_with_no_entry_and_a_missing_log
ok ok builders::case_01_the_three_functions_add_the_entries_in_the_order_of_the_calls
ok ok builders::case_02_without_log_leaves_nothing_where_the_log_would_be
ok ok builders::case_03_equality_takes_the_log_in
ok ok callers::case_35_a_request_with_two_faults_is_answered_for_the_first
ok ok callers::case_36_the_caller_and_the_space_are_decided_by_the_access_map
ok ok callers::case_37_a_body_that_is_no_request_is_refused_before_the_caller_is_looked_at
ok ok codes::case_38_the_command_answers_alike_whatever_the_run_and_its_workflow_are
ok ok codes::case_39_the_command_is_read_only_and_a_log_changes_no_other_answer
ok ok codes::case_40_no_message_holds_the_search_text_or_the_text_of_an_entry
ok ok cut::case_22_a_cut_answer_can_hold_no_entry_and_ask_to_read_on
ok ok cut::case_23_a_cut_answer_can_hold_entries_and_a_next_that_is_not_right_after_them
ok ok cut::case_24_nothing_may_follow_a_cut_and_a_log_of_the_size_of_the_window_is_not_cut
ok ok cut::case_25_a_read_without_a_search_and_a_tail_are_never_cut
ok ok follow::case_26_a_follower_gets_every_line_once_while_the_middle_is_dropped_twice
ok ok follow::case_27_a_walk_gives_every_entry_once_and_in_order
ok ok follow::case_28_a_line_stays_cut_short_until_its_stream_goes_on
ok ok limits::case_20_a_long_line_comes_in_entries_that_continue_each_other
ok ok limits::case_21_an_answer_keeps_the_limits_of_the_contract
ok ok search::case_17_a_search_finds_the_lines_whose_text_holds_the_bytes
ok ok search::case_18_a_search_text_of_one_space_is_a_search_like_any_other
ok ok search::case_19_the_note_is_offered_whenever_a_search_comes_to_it
ok ok seed::case_04_a_log_that_cannot_be_the_log_of_a_step_is_refused
ok ok seed::case_05_the_check_of_a_log_comes_last_and_goes_in_the_order_of_the_seed
ok ok seed::case_06_the_check_refuses_no_other_log
ok ok socket::case_41_the_command_answers_the_peer_of_the_connection_on_the_socket
ok ok socket::case_42_a_log_that_the_test_lets_grow_is_followed_on_the_socket
ok ok value::case_07_set_run_puts_a_log_in_place_and_the_snapshot_holds_it
```

`api_stub_runs`:

```text
ok ok builders::case_01_a_new_run_is_a_scheduled_run_with_the_documents_of_rs1
ok ok builders::case_02_the_setters_of_a_run_set_their_members_and_the_last_shape_decides
ok ok builders::case_03_parameters_and_variables_are_set_by_name_and_the_later_call_wins
ok ok builders::case_04_requests_stand_in_the_order_of_the_calls_and_steps_in_the_order_of_their_keys
ok ok builders::case_05_a_step_and_an_attempt_hold_what_their_setters_were_given
ok ok builders::case_06_two_builder_values_are_equal_exactly_when_they_were_given_the_same_values
ok ok callers::case_15_the_request_is_read_before_the_caller_and_the_space_before_the_run
ok ok callers::case_16_a_space_that_the_caller_does_not_see_is_not_found_and_any_level_passes
ok ok cut::case_23_as_many_unusable_addresses_as_the_slack_bring_no_cut
ok ok cut::case_24_a_cut_answer_can_hold_no_run_and_a_next
ok ok cut::case_25_the_next_of_a_cut_answer_need_not_be_its_last_run
ok ok cut::case_26_a_cut_answer_can_hold_fewer_runs_than_the_limit_or_look_full
ok ok cut::case_27_a_walk_can_end_with_an_answer_that_holds_no_run
ok ok cut::case_28_with_active_unusable_addresses_are_candidates_and_finished_runs_are_not
ok ok cut::case_29_a_walk_gives_every_run_of_the_request_once_in_the_list_order
ok ok list::case_17_without_a_space_the_list_holds_the_runs_of_the_spaces_of_the_caller
ok ok list::case_18_the_scope_is_the_space_and_the_workflow_of_the_request
ok ok list::case_19_with_active_the_list_holds_only_the_runs_that_are_not_finished
ok ok list::case_20_after_is_compared_by_the_list_order_alone
ok ok list::case_21_an_answer_holds_at_most_the_limit_which_is_50_without_one_and_never_above_500
ok ok list::case_22_a_seed_without_an_unusable_address_leads_to_full_answers_and_an_end
ok ok list::case_30_run_list_has_no_error_of_its_own_and_changes_nothing
ok ok scope::case_58_addresses_outside_the_scope_of_a_request_have_no_part_in_its_answer
ok ok seed::case_07_a_seed_holds_a_run_a_mark_or_nothing_at_an_address
ok ok seed::case_08_a_run_in_a_space_that_is_not_defined_is_refused_after_the_steps_of_154
ok ok seed::case_09_a_run_whose_copy_does_not_read_or_names_another_workflow_is_refused
ok ok seed::case_10_a_seed_with_what_the_two_steps_do_not_check_is_accepted
ok ok show::case_31_a_run_is_shown_from_its_documents_its_copy_and_its_step_states
ok ok show::case_32_every_run_is_shown_with_the_steps_of_its_own_copy
ok ok show::case_33_a_run_keeps_its_copy_after_an_apply_of_its_workflow
ok ok show::case_34_the_runs_of_a_deleted_workflow_stay_and_are_shown_and_listed
ok ok show::case_35_a_pause_and_a_resume_change_nothing_that_the_two_commands_answer
ok ok show::case_36_an_address_without_a_run_is_not_found_with_a_message_that_names_the_run_id
ok ok show::case_37_a_run_is_shown_in_each_of_the_six_statuses
ok ok socket::case_38_the_two_commands_answer_the_peer_of_the_connection_on_the_socket
ok ok socket::case_39_a_run_that_the_test_puts_in_place_is_answered_by_the_server
ok ok value::case_11_a_stub_made_from_a_snapshot_answers_as_the_stub_does
ok ok value::case_12_set_run_puts_a_run_in_the_place_of_what_the_state_holds_at_its_address
ok ok value::case_13_a_refused_call_of_set_run_changes_nothing
ok ok value::case_14_the_runs_of_a_seed_change_nothing_that_the_other_commands_answer
```

`config_access`:

```text
ok ok access::case_20_every_form_of_toml_gives_the_same_access
ok ok access::case_21_a_space_without_the_key_or_with_an_empty_one_names_nobody
ok ok access::case_22_the_same_text_as_a_user_and_as_a_group_names_two_subjects
ok ok access::case_23_a_name_is_taken_as_it_is_written
ok ok access::case_24_access_is_the_own_value_of_a_space_and_is_never_inherited
ok ok access::case_25_a_space_file_with_the_key_and_nothing_else_makes_its_space
ok ok access::case_26_two_spaces_are_equal_only_when_their_access_is_equal
ok ok access::case_27_a_value_of_the_wrong_type_is_refused_by_the_reader
ok ok access::case_28_an_unknown_key_of_the_table_is_refused_at_the_key
ok ok access::case_29_a_subject_twice_in_one_table_is_refused_at_the_line_of_the_second
ok ok access::case_30_administrators_and_the_other_spellings_are_no_keys_of_a_space_file
ok ok access::case_31_the_level_administrator_is_refused_with_an_error_of_its_own
ok ok access::case_32_every_other_text_is_no_level
ok ok access::case_33_an_empty_name_and_a_name_with_a_control_character_are_refused_at_the_key
ok ok access::case_34_the_order_of_the_checks_in_a_space_file
ok ok access::case_35_the_chains_of_the_errors_of_a_space_file
ok ok access::case_36_a_fault_of_access_fails_the_load_of_the_spaces_and_no_load_of_the_main_file
ok ok administrators::case_04_a_main_file_without_the_key_or_with_an_empty_one_names_nobody
ok ok administrators::case_05_every_form_of_toml_gives_the_same_administrators
ok ok administrators::case_06_one_of_the_two_keys_may_stand_alone
ok ok administrators::case_07_a_name_is_taken_as_it_is_written
ok ok administrators::case_08_the_same_text_as_a_user_and_as_a_group_names_two_subjects
ok ok administrators::case_09_a_path_line_in_front_of_the_main_file_changes_the_path_and_nothing_else
ok ok administrators::case_10_two_configs_are_equal_only_when_their_administrators_are_equal
ok ok administrators::case_11_a_value_of_the_wrong_type_is_refused_by_the_reader
ok ok administrators::case_12_an_unknown_key_of_the_table_is_refused_at_the_key
ok ok administrators::case_13_a_key_or_a_table_that_comes_twice_is_refused_at_the_line_of_the_second
ok ok administrators::case_14_access_and_the_other_spellings_are_no_keys_of_the_main_file
ok ok administrators::case_15_an_empty_name_and_a_name_with_a_control_character_are_refused_at_the_element
ok ok administrators::case_16_a_name_twice_in_one_list_is_refused_at_the_later_element
ok ok administrators::case_17_the_order_of_the_checks_in_the_main_file
ok ok administrators::case_18_no_variable_sets_the_key_and_the_table_of_settings_has_no_row_for_it
ok ok administrators::case_19_the_chains_of_the_errors_of_the_main_file
ok ok general::case_40_large_tables_long_names_and_broken_documents_do_not_panic
ok ok general::case_41_every_row_of_the_table_of_settings_is_read
ok ok mapping::case_37_the_example_of_the_specification_builds_the_sample_map_of_140
ok ok mapping::case_38_what_a_load_returns_always_builds_a_map
ok ok mapping::case_39_a_configuration_that_names_nobody_and_one_that_names_somebody
ok ok surface::case_01_the_crate_root_exports_the_subject_and_the_methods_have_their_signatures
ok ok surface::case_02_a_subject_has_a_name_an_order_and_the_text_of_the_derive
ok ok surface::case_03_the_three_new_errors_have_the_texts_of_the_specification_and_no_source
ok ok system::case_42_the_names_of_the_system_come_back_byte_for_byte
```

`config_main`:

```text
ok ok client::case_44_a_client_reads_the_socket_and_the_log_level_from_the_same_sources
ok ok client::case_45_the_socket_of_a_client_needs_the_home_folder_only_as_the_last_default
ok ok client::case_46_a_client_reports_every_fault_that_the_daemon_reports_before_the_defaults
ok ok client::case_47_where_the_daemon_succeeds_a_client_succeeds_with_the_same_values
ok ok defaults::case_05_with_only_a_home_folder_every_setting_has_its_default
ok ok defaults::case_06_the_home_folder_is_taken_without_the_slashes_at_its_end
ok ok defaults::case_07_without_a_usable_home_folder_the_roots_have_no_default
ok ok defaults::case_08_the_first_root_without_a_default_is_reported_and_a_home_not_needed_is_ignored
ok ok defaults::case_09_the_default_socket_is_in_the_data_root_without_the_slashes_at_its_end
ok ok defaults::case_10_the_five_variables_of_a_sandbox_are_enough_for_the_daemon_and_for_a_client
ok ok file_faults::case_21_an_unknown_key_is_reported_with_its_place_and_its_name
ok ok file_faults::case_22_the_keys_of_later_waves_and_keys_in_another_spelling_are_unknown
ok ok file_faults::case_23_a_value_of_the_wrong_toml_type_is_reported_at_the_value
ok ok file_faults::case_24_a_text_that_is_not_a_toml_document_is_reported_with_its_line
ok ok file_faults::case_25_the_message_of_a_fault_holds_no_control_character
ok ok file_faults::case_26_an_integer_that_does_not_fit_64_bits_is_refused
ok ok file_values::case_27_a_path_in_the_main_file_is_checked_and_reported_with_its_place
ok ok file_values::case_28_a_path_and_a_text_are_taken_exactly_as_they_are_written
ok ok file_values::case_29_the_path_of_steps_is_any_text_without_a_control_character
ok ok file_values::case_30_a_count_in_the_main_file_is_an_integer_from_1_that_fits_32_bits
ok ok file_values::case_31_a_time_in_the_main_file_is_a_duration_that_is_not_zero
ok ok file_values::case_32_a_level_in_the_main_file_is_one_of_the_five_texts
ok ok general::case_48_nothing_is_kept_between_two_loads
ok ok general::case_49_a_load_creates_nothing_and_does_not_look_at_the_roots
ok ok general::case_50_the_size_in_bytes_is_the_number_of_mebibytes_times_1048576
ok ok general::case_51_a_log_level_has_one_text_and_the_levels_are_ordered
ok ok general::case_52_the_chain_of_every_error_of_a_load_is_one_line
ok ok general::case_53_no_text_of_a_main_file_makes_a_load_panic
ok ok general::case_54_a_line_with_the_path_of_steps_is_a_valid_file_alone_and_in_front_of_another
ok ok general::case_55_the_source_of_the_crate_reads_nothing_of_the_process_and_has_no_code_by_system
ok ok iteration2::case_68_a_socket_that_overlaps_a_root_other_than_by_lying_in_the_data_root_is_refused
ok ok iteration2::case_69_the_roots_are_compared_before_the_socket_and_a_client_compares_neither
ok ok iteration2::case_70_a_parent_component_is_refused_in_a_root_in_the_socket_and_in_the_home_folder
ok ok iteration2::case_71_a_main_file_that_is_no_regular_file_is_refused_and_a_link_is_followed
ok ok iteration2::case_72_a_named_pipe_is_refused_without_being_opened
ok ok iteration2::case_73_a_main_file_may_have_1048576_bytes_and_not_one_more
ok ok iteration2::case_74_a_control_character_in_a_path_or_a_name_is_replaced_in_the_message_only
ok ok main_file::case_11_a_main_file_with_every_setting_gives_every_value
ok ok main_file::case_12_a_main_file_that_sets_nothing_is_valid
ok ok main_file::case_13_a_setting_that_the_main_file_leaves_out_has_its_default
ok ok main_file::case_14_a_variable_overrides_the_main_file_for_its_setting_only
ok ok main_file::case_15_a_variable_with_an_empty_value_overrides_nothing
ok ok order::case_39_a_load_reports_the_first_failure_in_the_order_of_the_steps
ok ok roots::case_40_a_data_root_that_overlaps_another_root_is_refused
ok ok roots::case_41_roots_and_sockets_that_do_not_overlap_are_accepted
ok ok roots::case_42_a_parent_component_is_refused_and_no_link_is_followed
ok ok roots::case_43_a_client_does_not_compare_the_roots
ok ok surface::case_01_the_crate_root_exports_the_interface_and_the_constants_have_their_values
ok ok surface::case_02_the_types_have_the_traits_and_the_loads_the_signatures_of_the_specification
ok ok surface::case_03_every_error_prints_the_text_of_the_specification
ok ok surface::case_04_the_table_starts_with_the_ten_settings_and_every_row_names_its_variable
ok ok variables::case_33_a_variable_with_the_prefix_that_names_no_setting_is_an_error
ok ok variables::case_34_a_variable_that_is_not_set_or_has_another_prefix_is_never_an_error
ok ok variables::case_35_a_path_and_a_text_in_a_variable_are_checked_by_the_rule_of_the_main_file
ok ok variables::case_36_a_count_in_a_variable_is_digits_only_from_1_that_fit_32_bits
ok ok variables::case_37_a_time_and_a_level_in_a_variable_are_checked_by_the_rule_of_the_main_file
ok ok variables::case_38_an_environment_keeps_what_the_configuration_reads_and_the_last_pair_of_a_name
ok ok which_file::case_16_the_option_names_the_main_file_and_the_variable_only_without_it
ok ok which_file::case_17_no_file_at_a_usual_place_in_the_home_folder_is_read
ok ok which_file::case_18_a_relative_path_is_opened_as_it_is_given_and_returned_unchanged
ok ok which_file::case_19_a_main_file_that_is_missing_or_a_folder_or_not_utf8_is_an_error
ok ok which_file::case_20_a_path_of_the_main_file_that_is_not_utf8_is_an_error_that_names_its_origin
```

`config_open`:

```text
ok ok owner::case_01_foreign_owner_has_the_fields_and_the_text_of_the_specification
ok ok owner::case_02_a_file_of_another_owner_is_refused_although_the_user_can_read_it
ok ok owner::case_03_the_owner_is_that_of_what_a_link_leads_to
ok ok owner::case_04_a_secrets_file_that_its_owner_may_not_read_is_a_read_error
ok ok refusals::case_16_a_link_of_the_user_in_a_sticky_folder_that_everybody_may_write_is_followed
ok ok refusals::case_17_a_link_that_may_not_be_read_is_refused_with_an_error_that_names_it
ok ok refusals::case_18_a_closed_folder_named_with_a_slash_at_its_end_may_not_be_searched
ok ok secrets::case_05_a_secrets_file_behind_links_is_read_as_the_one_file_behind_them
ok ok secrets::case_06_what_the_links_lead_to_decides_the_refusal
ok ok secrets::case_07_forty_links_are_read_and_forty_one_are_refused_on_both_systems
ok ok secrets::case_08_a_secrets_file_that_is_a_named_pipe_is_refused_and_not_opened
ok ok secrets::case_09_a_secrets_link_that_is_moved_is_followed_to_where_it_leads_now
ok ok swapped::case_20_a_secrets_path_that_crosses_the_replaced_link_twice_names_no_third_file
ok ok swapped::case_21_a_workflow_path_that_crosses_the_replaced_link_twice_names_no_third_file
ok ok swapped::case_22_a_secrets_file_and_a_link_in_turn_are_read_as_one_of_the_two
ok ok swapped::case_23_a_workflow_file_and_a_link_in_turn_are_read_as_one_of_the_two
ok ok swapped::case_30_a_secrets_link_that_is_replaced_gives_the_bytes_and_the_mode_of_one_file
ok ok swapped::case_31_a_link_above_a_secrets_file_that_is_replaced_never_leads_to_the_decoy
ok ok swapped::case_32_a_secrets_folder_that_is_moved_away_at_once_is_never_missing
ok ok swapped::case_33_a_secrets_name_that_is_two_files_in_turn_gives_the_bytes_and_the_mode_of_one
ok ok swapped::case_34_a_secrets_name_that_is_a_file_and_a_named_pipe_in_turn_never_holds_the_call
ok ok swapped::case_35_a_workflow_link_that_is_replaced_gives_one_of_the_two_files
ok ok swapped::case_36_a_link_above_a_workflow_file_that_is_replaced_never_leads_to_the_decoy
ok ok swapped::case_37_a_workflow_folder_that_is_moved_away_at_once_is_never_missing
ok ok swapped::case_38_a_workflow_name_that_is_a_file_and_a_named_pipe_in_turn_never_holds_the_call
ok ok workflow::case_10_a_workflow_file_behind_links_is_read_and_nothing_of_the_walk_shows
ok ok workflow::case_11_a_kept_workflow_file_walks_its_text_anew_at_every_call
ok ok workflow::case_12_a_workflow_file_that_became_a_link_is_read_by_what_the_link_leads_to
ok ok workflow::case_13_the_dots_in_the_text_of_a_path_are_walked
ok ok workflow::case_14_no_owner_and_no_mode_of_a_workflow_file_is_checked
ok ok workflow::case_15_a_workflow_file_that_became_a_named_pipe_is_refused_and_not_opened
```

`config_secrets`:

```text
ok ok key::case_09_the_key_is_kept_as_written_and_the_load_does_not_look_at_the_file
ok ok key::case_10_two_spaces_that_differ_only_in_the_secrets_file_are_not_equal
ok ok key::case_11_a_value_that_is_no_path_is_refused_at_the_place_of_the_value
ok ok key::case_12_a_value_of_another_toml_type_is_a_fault_of_the_file_at_the_value
ok ok key::case_13_the_main_file_and_the_environment_name_no_secrets_file
ok ok key::case_14_no_other_spelling_is_a_key_of_a_space_file
ok ok key::case_15_a_secrets_file_may_not_overlap_the_data_root
ok ok key::case_16_a_secrets_file_may_not_overlap_the_socket
ok ok key::case_17_a_secrets_file_lies_outside_the_spaces_root
ok ok key::case_18_a_secrets_file_lies_outside_the_folder_of_its_space
ok ok key::case_19_the_apps_roots_and_the_folders_of_other_spaces_are_not_compared
ok ok key::case_20_the_faults_of_a_space_file_are_reported_in_the_order_of_the_specification
ok ok leaks::case_62_no_error_no_debug_text_and_no_log_record_holds_a_value_or_a_text_of_a_line
ok ok leaks::case_63_the_chain_of_every_error_is_one_line_in_lower_case_without_a_full_stop
ok ok leaks::case_64_no_bytes_of_a_secrets_file_make_a_call_panic
ok ok provider::case_51_a_space_offers_the_names_of_its_own_file_and_of_the_file_of_its_parent
ok ok provider::case_52_fetch_gives_the_asked_names_with_the_own_value_first
ok ok provider::case_53_a_name_that_no_file_of_the_space_defines_fails_the_whole_call
ok ok provider::case_54_the_file_of_the_parent_is_read_only_when_it_is_needed
ok ok provider::case_55_the_own_file_is_read_whole_and_first_and_its_fault_reaches_nobody_else
ok ok provider::case_56_a_file_is_read_at_every_use_and_the_provider_changes_nothing
ok ok provider::case_57_a_provider_reads_nothing_when_it_is_built_and_equals_one_of_the_same_spaces
ok ok provider::case_58_the_secrets_of_a_default_notification_are_fetched_in_the_space_of_the_workflow
ok ok provider::case_59_two_spaces_may_name_one_secrets_file
ok ok provider::case_60_every_name_that_names_answers_can_be_fetched
ok ok provider::case_61_the_examples_of_the_specification
ok ok reading::case_21_a_secrets_file_that_is_named_and_missing_is_an_error_of_every_call_that_needs_it
ok ok reading::case_22_a_folder_is_not_a_secrets_file
ok ok reading::case_23_a_device_and_a_socket_are_not_secrets_files
ok ok reading::case_24_a_named_pipe_is_refused_without_being_opened
ok ok reading::case_25_a_link_is_followed_and_the_error_names_the_path_of_the_space_file
ok ok reading::case_26_a_path_through_a_regular_file_cannot_be_read
ok ok reading::case_27_a_file_that_only_its_owner_may_reach_is_read
ok ok reading::case_28_a_file_that_the_group_or_others_may_reach_is_refused
ok ok reading::case_29_a_file_that_its_owner_may_not_read_cannot_be_read
ok ok reading::case_30_the_kind_is_looked_at_before_the_mode_and_the_mode_before_the_content
ok ok reading::case_31_a_file_of_more_than_1048576_bytes_is_refused_whatever_its_bytes_are
ok ok reading::case_32_bytes_that_are_not_utf8_are_refused_with_the_line_of_the_first_of_them
ok ok surface::case_01_the_crate_root_exports_the_items_and_the_bound_of_a_value_is_32768
ok ok surface::case_02_the_types_have_the_traits_and_the_functions_the_signatures_of_the_specification
ok ok surface::case_03_the_trait_is_implemented_outside_the_crate_and_used_through_generics
ok ok surface::case_04_a_value_keeps_its_text_and_its_debug_form_never_shows_it
ok ok surface::case_05_a_value_cannot_be_printed_copied_compared_written_or_turned_into_a_text
ok ok surface::case_06_every_error_of_the_provider_prints_the_text_of_the_specification
ok ok surface::case_07_every_fault_of_a_line_prints_the_text_of_the_specification
ok ok surface::case_08_the_three_new_faults_of_a_value_print_the_text_of_the_specification
ok ok text::case_33_blank_lines_and_comments_define_nothing
ok ok text::case_34_the_ends_of_lines_and_the_byte_order_mark_do_not_change_what_a_file_defines
ok ok text::case_35_a_mark_or_a_carriage_return_in_another_place_is_a_character_of_the_line
ok ok text::case_36_a_bare_value_is_taken_as_it_is_written
ok ok text::case_37_a_value_in_single_quotes_is_the_text_between_them
ok ok text::case_38_a_value_in_double_quotes_has_two_escapes
ok ok text::case_39_export_is_passed_over_and_a_name_is_a_secret_name
ok ok text::case_40_a_line_without_an_equals_sign_is_refused
ok ok text::case_41_a_text_in_front_of_the_equals_sign_that_is_no_secret_name_is_refused
ok ok text::case_42_a_space_or_a_tab_in_a_bare_value_is_refused
ok ok text::case_43_a_quote_that_nothing_closes_is_refused
ok ok text::case_44_a_text_after_the_closing_quote_is_refused
ok ok text::case_45_an_escape_other_than_the_two_is_refused
ok ok text::case_46_a_control_character_in_a_value_is_refused
ok ok text::case_47_an_empty_value_is_refused
ok ok text::case_48_a_value_has_at_most_32768_bytes_counted_as_what_it_stands_for
ok ok text::case_49_a_name_that_is_defined_twice_is_refused_before_its_value_is_looked_at
ok ok text::case_50_the_first_fault_in_reading_order_is_the_one_reported
```

`config_sources`:

```text
ok ok files::case_22_which_entries_of_a_pero_folder_are_workflow_files
ok ok files::case_23_a_folder_and_a_named_pipe_with_the_name_of_a_workflow_file_are_faults
ok ok files::case_24_a_workflow_file_that_is_a_link
ok ok files::case_25_a_name_with_a_control_character_is_a_fault
ok ok files::case_26_a_name_that_is_not_utf8_is_a_fault
ok ok files::case_27_the_names_are_those_of_the_listing
ok ok files::case_28_the_scan_opens_no_file_and_the_read_reports_a_file_that_cannot_be_opened
ok ok folder::case_07_a_folder_that_is_no_absolute_path_is_refused
ok ok folder::case_08_a_folder_that_is_not_there_is_missing_with_the_text_as_given
ok ok folder::case_09_a_file_and_a_link_to_a_file_are_not_a_folder
ok ok folder::case_10_a_question_that_fails_in_another_way_is_a_read_error
ok ok folder::case_11_a_space_folder_that_is_a_link_keeps_its_text_in_every_path
ok ok folder::case_12_the_slashes_at_the_end_of_the_folder_do_not_reach_the_paths
ok ok limit::case_29_ten_thousand_entries_are_scanned_and_one_more_is_too_many
ok ok limit::case_30_the_count_runs_over_the_space_folder_and_every_pero_folder
ok ok reading::case_39_the_bytes_come_unchanged_when_they_are_at_most_the_bound
ok ok reading::case_40_one_byte_over_the_bound_is_too_large
ok ok reading::case_41_the_read_gives_what_is_at_the_path_now_and_not_what_the_scan_saw
ok ok reading::case_42_a_file_that_became_a_named_pipe_is_refused_without_being_opened
ok ok result::case_31_hides_is_true_at_and_below_the_path_of_a_fault
ok ok result::case_32_same_as_compares_sources_files_stamps_and_faults
ok ok result::case_33_nothing_on_the_disk_is_created_removed_or_changed
ok ok sources::case_13_a_space_folder_with_a_pero_folder_is_the_one_source
ok ok sources::case_14_an_empty_space_folder_is_an_empty_result_and_an_empty_pero_folder_is_a_source
ok ok sources::case_15_the_direct_subfolders_with_a_pero_folder_are_the_sources
ok ok sources::case_16_a_file_named_pero_in_the_space_folder_does_not_make_it_a_source
ok ok sources::case_17_sources_and_files_come_in_the_byte_order_of_their_paths
ok ok sources::case_18_links_are_followed_and_the_paths_go_through_them
ok ok sources::case_19_a_link_that_cannot_be_followed_is_a_fault_of_its_entry
ok ok sources::case_20_a_space_folder_that_cannot_be_searched_or_listed
ok ok sources::case_21_a_source_that_cannot_be_read_is_a_fault_beside_the_sound_ones
ok ok stamps::case_34_a_file_that_did_not_change_has_an_equal_stamp_and_a_read_does_not_change_it
ok ok stamps::case_35_another_modification_date_is_another_stamp
ok ok stamps::case_36_another_size_is_another_stamp
ok ok stamps::case_37_a_replacement_by_rename_is_another_stamp
ok ok stamps::case_38_a_date_in_the_future_or_before_1970_is_a_value_like_any_other
ok ok surface::case_01_the_crate_root_exports_the_items_and_the_two_constants
ok ok surface::case_02_the_types_have_the_traits_and_the_functions_the_signatures_of_the_specification
ok ok surface::case_03_the_messages_of_scan_error
ok ok surface::case_04_the_messages_of_scan_entry_error_and_its_path
ok ok surface::case_05_the_messages_of_workflow_file_error
ok ok surface::case_06_the_messages_of_workdir_error
ok ok volumes::case_58_space_folders_that_hold_one_another_are_scanned_as_they_are
ok ok volumes::case_59_the_system_decides_what_a_text_names
ok ok volumes::case_60_the_example_of_the_specification
ok ok workdir::case_43_the_empty_text_and_a_control_character_are_refused_first
ok ok workdir::case_44_an_absolute_path_is_refused
ok ok workdir::case_45_a_parent_component_is_refused
ok ok workdir::case_46_nothing_else_in_the_text_has_a_meaning
ok ok workdir::case_47_the_apps_roots_are_searched_in_the_order_of_the_list
ok ok workdir::case_48_empty_parts_and_dots_are_left_out_of_the_path
ok ok workdir::case_49_a_command_that_names_no_working_directory_runs_in_the_first_apps_root
ok ok workdir::case_50_something_that_is_there_and_is_no_folder_ends_the_search
ok ok workdir::case_51_a_working_directory_relative_to_the_source
ok ok workdir::case_52_without_a_source_root_a_path_relative_to_the_source_names_no_folder
ok ok workdir::case_53_a_root_of_the_lookup_that_is_no_absolute_path_is_refused
ok ok workdir::case_54_no_apps_root_and_roots_with_slashes_at_their_end
ok ok workdir::case_55_links_are_followed_and_the_path_goes_through_them
ok ok workdir::case_56_no_text_makes_the_lookup_panic
ok ok workdir::case_57_a_folder_is_found_when_the_user_may_enter_it
```

`config_spaces`:

```text
ok ok file_text::case_32_a_text_that_is_no_toml_document_or_has_an_unknown_key_is_refused
ok ok file_text::case_33_a_value_of_the_wrong_toml_type_is_reported_at_the_value
ok ok file_text::case_34_a_space_file_that_sets_nothing_gives_the_space_the_values_of_a_space_without_a_file
ok ok file_values::case_35_a_mode_is_exactly_folder_or_api
ok ok file_values::case_36_a_parent_is_a_space_name_other_than_system_and_the_name_of_the_space_itself
ok ok file_values::case_37_the_folder_of_a_space_is_a_path_and_is_kept_as_it_is_written
ok ok file_values::case_38_the_apps_root_of_a_space_is_a_path_and_is_searched_before_the_main_one
ok ok file_values::case_39_the_zone_of_a_space_is_checked_by_its_text_and_must_exist
ok ok file_values::case_40_the_zone_of_the_daemon_must_exist_and_is_asked_before_anything_is_listed
ok ok file_values::case_41_the_three_tables_of_a_space_file_are_checked_as_those_of_the_main_file
ok ok file_values::case_42_the_values_of_one_space_file_are_checked_in_the_order_of_the_specification
ok ok file_values::case_43_the_space_files_are_read_in_the_byte_order_of_their_names
ok ok files_folder::case_23_without_a_main_file_there_is_no_space_file_and_a_folder_is_a_space_with_the_defaults
ok ok files_folder::case_24_the_folder_of_the_space_files_need_not_exist_and_may_be_empty
ok ok files_folder::case_25_the_folder_is_found_from_the_text_of_the_path_of_the_main_file
ok ok files_folder::case_27_a_folder_of_the_space_files_that_is_a_file_cannot_be_listed
ok ok files_folder::case_28_an_entry_that_is_no_space_file_is_passed_over_whatever_it_is
ok ok files_folder::case_29_the_name_of_a_space_file_is_a_space_name
ok ok files_folder::case_30_a_space_file_for_the_built_in_space_is_refused_without_being_opened
ok ok files_folder::case_31_a_space_file_is_a_regular_file_of_bounded_size_in_utf8_and_a_link_is_followed
ok ok files_folder::case_79_a_pipe_a_socket_and_a_device_are_refused_or_passed_over_without_being_opened
ok ok general::case_70_nothing_is_kept_between_two_loads_and_nothing_is_created
ok ok general::case_71_the_chain_of_every_error_and_the_text_of_an_ignored_folder_are_one_line
ok ok general::case_72_no_text_of_a_space_file_makes_a_load_panic
ok ok main_file::case_05_without_the_five_settings_every_one_has_its_default
ok ok main_file::case_06_a_main_file_with_the_five_settings_gives_their_values
ok ok main_file::case_07_the_three_tables_may_be_written_in_every_form_of_toml
ok ok main_file::case_08_the_two_variables_override_the_main_file_and_an_empty_one_overrides_nothing
ok ok main_file::case_09_a_switch_in_a_variable_is_exactly_true_or_false
ok ok main_file::case_10_a_switch_in_the_main_file_is_a_toml_boolean
ok ok main_file::case_11_a_zone_is_refused_by_its_text_in_the_main_file_and_in_the_variable
ok ok main_file::case_12_the_two_loads_of_130_do_not_ask_whether_a_zone_exists
ok ok main_file::case_13_a_variable_is_a_variable_name_and_a_text_without_a_control_character
ok ok main_file::case_14_a_pool_is_a_pool_name_and_a_count_written_as_an_integer
ok ok main_file::case_15_a_default_notification_is_checked_value_by_value_and_read_strictly
ok ok main_file::case_16_the_values_of_a_command_are_taken_as_they_are_written
ok ok main_file::case_17_the_new_settings_are_checked_after_the_log_level_in_the_order_of_the_table
ok ok main_file::case_18_the_tables_and_the_keys_of_a_space_file_have_no_variable
ok ok main_file::case_19_the_keys_that_only_a_space_file_has_are_unknown_in_the_main_file
ok ok main_file::case_20_a_client_accepts_the_five_settings_and_reports_their_faults_as_the_daemon_does
ok ok main_file::case_21_two_configs_are_equal_exactly_when_the_five_settings_are_equal_too
ok ok main_file::case_22_a_line_with_the_path_of_steps_in_front_of_the_tables_changes_no_other_setting
ok ok parents::case_58_a_parent_is_a_space_with_a_folder_or_with_a_file
ok ok parents::case_59_a_parent_that_names_no_space_is_refused_at_its_place_in_the_file_of_the_child
ok ok parents::case_60_a_parent_cannot_have_a_parent_and_the_children_are_checked_by_name
ok ok parents::case_61_the_values_of_every_file_are_checked_before_the_parents
ok ok paths::case_44_a_space_that_is_managed_through_the_api_has_no_folder_and_may_have_an_apps_root
ok ok paths::case_45_the_folder_and_the_apps_root_of_a_space_may_not_overlap_the_data_root
ok ok paths::case_46_the_socket_may_not_be_the_folder_or_the_apps_root_of_a_space_hold_it_or_lie_in_it
ok ok paths::case_47_the_paths_of_a_space_file_are_compared_with_nothing_else
ok ok spaces_root::case_48_a_folder_of_the_spaces_root_is_a_space_and_other_entries_are_passed_over
ok ok spaces_root::case_49_a_folder_that_cannot_be_a_space_is_ignored_and_listed_with_its_reason
ok ok spaces_root::case_50_a_folder_named_system_makes_no_space
ok ok spaces_root::case_51_a_link_is_followed_and_one_that_leads_nowhere_is_ignored
ok ok spaces_root::case_52_a_space_with_a_file_and_a_folder_is_one_space
ok ok spaces_root::case_53_a_folder_with_the_name_of_an_api_managed_space_is_ignored
ok ok spaces_root::case_54_a_folder_with_the_name_of_a_space_that_names_another_folder_is_ignored
ok ok spaces_root::case_55_the_path_of_a_folder_is_the_spaces_root_without_the_slashes_at_its_end
ok ok spaces_root::case_56_a_spaces_root_that_does_not_exist_gives_no_folder_and_is_no_error
ok ok spaces_root::case_57_a_spaces_root_that_is_a_file_cannot_be_listed
ok ok surface::case_01_the_crate_root_exports_the_spaces_and_the_constants_have_their_values
ok ok surface::case_02_the_types_have_the_traits_and_the_methods_the_signatures_of_the_specification
ok ok surface::case_03_every_new_error_and_every_ignored_folder_prints_the_text_of_the_specification
ok ok surface::case_04_the_table_goes_on_with_the_time_zone_and_the_schedule_default
ok ok values::case_62_the_example_of_the_specification_gives_every_space_its_values
ok ok values::case_63_the_time_zone_is_the_own_one_then_that_of_the_parent_then_that_of_the_daemon
ok ok values::case_64_the_schedule_default_is_the_own_one_or_that_of_the_daemon_and_never_of_the_parent
ok ok values::case_65_the_variables_are_those_of_the_daemon_then_of_the_parent_then_of_the_space
ok ok values::case_66_a_pool_has_an_owner_and_the_nearer_of_two_pools_with_one_name_is_seen
ok ok values::case_67_a_space_file_replaces_the_default_notifications_for_each_event_that_it_names
ok ok values::case_68_the_apps_root_the_folder_and_the_mode_of_a_parent_are_not_inherited
ok ok values::case_69_the_spaces_stand_in_the_byte_order_of_their_names_and_are_found_by_name
```

`contracts_api`:

```text
ok ok answers::case_31_an_error_is_written_with_the_status_of_its_code
ok ok answers::case_32_an_answer_is_written_as_a_success_or_as_its_error
ok ok answers::case_33_an_answer_that_cannot_be_written_is_an_internal_error
ok ok answers::case_34_a_success_is_read_as_the_answer_of_the_command
ok ok answers::case_35_any_other_status_is_read_as_an_error_body
ok ok answers::case_36_what_is_written_reads_back
ok ok answers::case_37_a_response_error_writes_its_message_and_names_its_source
ok ok backend::case_40_a_type_that_handles_the_seven_run_commands_is_a_run_backend
ok ok backend::case_41_a_backend_need_not_be_send_or_sync
ok ok backend::case_42_a_backend_for_one_command_is_served_without_the_others
ok ok backend::case_43_a_whole_request_is_routed_read_handled_and_answered
ok ok caller::case_38_the_three_levels_have_their_texts_and_their_order
ok ok caller::case_39_two_local_callers_are_equal_when_their_user_id_is
ok ok commands::case_08_the_seven_requests_are_the_commands_of_the_table
ok ok commands::case_09_a_request_names_its_space
ok ok commands::case_10_the_entry_of_a_command_holds_its_constants_and_its_schemas
ok ok commands::case_11_the_table_starts_with_the_seven_run_commands
ok ok commands::case_12_every_entry_of_the_table_has_a_name_of_its_own_and_is_found_by_it
ok ok commands::case_13_a_text_that_is_not_a_name_finds_no_command
ok ok commands::case_14_a_request_without_rules_of_its_own_is_valid
ok ok decode::case_20_a_body_of_more_than_the_limit_is_too_large
ok ok decode::case_21_a_body_of_exactly_the_limit_is_read
ok ok decode::case_22_an_empty_body_is_read_as_an_empty_object
ok ok decode::case_23_a_body_that_is_not_an_object_is_a_bad_request
ok ok decode::case_24_what_serde_json_refuses_is_a_bad_request_with_its_text
ok ok decode::case_25_a_value_that_its_type_refuses_is_named_with_the_text_of_the_typed_error
ok ok decode::case_26_the_error_of_validate_is_returned_unchanged
ok ok decode::case_27_the_checks_are_made_in_order_and_the_first_failure_is_returned
ok ok decode::case_28_reading_accepts_what_is_valid_and_not_canonical
ok ok decode::case_29_no_message_of_decode_request_has_more_than_512_characters
ok ok decode::case_30_decode_request_never_panics_on_a_damaged_body
ok ok errors::case_15_the_eleven_codes_have_their_texts_and_their_statuses
ok ok errors::case_16_reading_a_code_accepts_exactly_the_eleven_texts
ok ok errors::case_17_a_new_error_keeps_at_most_512_characters_of_its_message
ok ok errors::case_18_an_error_body_is_written_and_read_strictly
ok ok errors::case_19_the_error_types_are_plain_data
ok ok general::case_83_the_types_have_the_traits_of_the_specification
ok ok general::case_84_no_function_panics_whatever_it_is_given
ok ok log::case_68_the_bytes_of_an_entry_are_those_that_encode_appends
ok ok log::case_69_the_bytes_of_an_entry_that_encode_refuses_follow_the_same_formula
ok ok log::case_70_a_budget_starts_empty_with_the_limits_of_the_request
ok ok log::case_71_a_budget_takes_no_more_entries_than_its_limit
ok ok log::case_72_an_entry_that_fills_the_bytes_exactly_is_taken
ok ok log::case_73_the_first_entry_is_taken_even_when_it_is_larger_than_the_bytes
ok ok log::case_74_after_a_refusal_a_budget_takes_nothing_more
ok ok log::case_75_a_log_item_is_a_position_and_an_entry
ok ok log::case_76_the_largest_answer_stays_within_six_times_its_bytes
ok ok log::case_77_every_answer_stays_within_the_bound_of_its_budget
ok ok protocol::case_03_the_path_of_a_command_is_the_prefix_and_the_name
ok ok protocol::case_04_post_to_the_path_of_a_command_finds_the_command
ok ok protocol::case_05_a_target_that_is_not_the_path_of_a_command_is_an_unknown_command
ok ok protocol::case_06_the_message_of_an_unknown_command_holds_the_start_of_the_target
ok ok protocol::case_07_another_method_than_post_is_not_allowed
ok ok requests::case_57_the_requests_are_written_and_read_as_the_examples
ok ok requests::case_58_null_is_left_out_for_an_option_and_refused_for_params
ok ok requests::case_59_params_holds_scalars_by_parameter_name
ok ok requests::case_60_the_limits_are_whole_numbers_from_1_and_the_attempt_from_0
ok ok requests::case_61_a_list_request_with_a_workflow_needs_a_space
ok ok requests::case_62_decode_request_returns_the_error_of_the_list_request
ok ok requests::case_63_the_effective_limit_and_active_only
ok ok requests::case_64_a_log_request_with_a_position_needs_an_attempt_and_a_search_is_not_empty
ok ok requests::case_65_a_log_request_names_a_step_key_and_a_rerun_request_a_step_id
ok ok requests::case_66_a_request_rejects_a_member_that_its_table_does_not_list
ok ok requests::case_67_a_request_without_a_required_member_is_refused
ok ok schemas::case_78_the_schema_of_a_request_is_a_closed_object_with_descriptions
ok ok schemas::case_79_the_schemas_carry_the_bounds_and_the_members_that_need_another
ok ok schemas::case_80_the_schema_of_a_request_accepts_the_examples_and_refuses_what_the_reader_refuses
ok ok schemas::case_81_the_schema_is_wider_than_the_reader_in_the_cases_of_k5
ok ok schemas::case_82_the_schemas_of_the_answers_are_closed_objects_and_accept_the_examples
ok ok skeleton::case_01_the_module_exports_its_names_and_its_constants
ok ok views::case_44_run_addresses_order_newest_first
ok ok views::case_45_a_summary_takes_its_members_from_the_state_and_the_context
ok ok views::case_46_cancel_requested_follows_the_requests_and_the_context_is_not_compared
ok ok views::case_47_the_address_of_a_summary_names_its_run
ok ok views::case_48_a_detail_holds_the_run_and_its_steps_in_the_order_of_the_workflow
ok ok views::case_49_a_step_without_a_state_is_waiting
ok ok views::case_50_the_other_states_follow_the_steps_in_the_order_of_their_keys
ok ok views::case_51_of_two_states_with_one_key_the_later_one_is_used
ok ok views::case_52_the_run_id_of_a_step_state_is_not_looked_at
ok ok views::case_53_the_views_and_the_answers_are_written_as_the_examples
ok ok views::case_54_the_views_and_the_answers_are_read_strictly
ok ok views::case_55_the_start_of_a_process_is_any_text_and_is_kept_as_it_is
ok ok views::case_56_an_empty_list_set_or_map_of_an_answer_is_written
ok ok workspace::case_90_serde_json_is_built_with_float_roundtrip_in_the_whole_workspace
ok ok workspace::case_91_claude_md_records_the_feature
```

`contracts_api_workflows_daemon`:

```text
ok ok answers::case_127_a_workflow_list_is_ordered_by_space_and_then_by_name
ok ok answers::case_128_a_workflow_list_holds_the_summaries_as_they_were_given
ok ok answers::case_129_the_outcome_of_an_apply_follows_from_the_two_version_numbers
ok ok answers::case_130_the_answers_of_apply_and_delete_are_written_as_shown
ok ok answers::case_131_the_answer_of_the_workflow_schema_holds_the_schema_as_it_is_written
ok ok answers::case_132_what_is_not_a_schema_answer_is_rejected
ok ok backend::case_109_a_type_that_handles_the_nineteen_commands_is_a_backend_of_each_group
ok ok backend::case_110_a_backend_of_one_group_is_that_group_and_need_not_be_send_or_sync
ok ok backend::case_111_a_request_of_each_group_is_read_handled_and_answered
ok ok backend::case_112_the_answer_of_one_command_does_not_read_as_the_answer_of_another
ok ok check::case_121_the_three_layers_have_their_texts_and_their_order
ok ok check::case_122_a_finding_is_shown_with_its_step_and_without_its_layer
ok ok check::case_123_a_report_has_passed_exactly_when_it_has_no_finding
ok ok check::case_124_a_refusal_names_the_first_finding_and_how_many_there_are
ok ok check::case_125_a_refusal_is_cut_to_the_longest_message
ok ok check::case_126_the_reports_of_ex19_are_written_as_shown
ok ok commands::case_103_the_twelve_requests_are_the_commands_of_the_table
ok ok commands::case_104_a_request_names_its_space_or_none
ok ok commands::case_105_the_table_holds_the_twelve_commands_after_the_seven
ok ok commands::case_106_the_read_only_commands_are_nine_readers_and_the_other_ten_need_a_member
ok ok commands::case_107_a_name_finds_its_command_and_another_text_finds_none
ok ok commands::case_108_a_request_without_rules_of_its_own_is_valid
ok ok daemon::case_133_the_modes_and_the_outcomes_of_a_reload_have_their_texts
ok ok daemon::case_134_the_status_holds_its_spaces_in_the_order_of_their_names
ok ok daemon::case_135_the_version_is_read_from_a_body_without_the_rest
ok ok daemon::case_136_a_body_that_names_no_version_gives_none
ok ok daemon::case_137_a_reload_answer_is_ordered_by_space_and_then_by_file
ok ok daemon::case_138_the_daemon_answers_of_the_examples_are_written_as_shown
ok ok forms::case_139_a_required_member_must_be_there
ok ok forms::case_140_an_optional_member_may_be_null_or_absent_and_is_not_written
ok ok forms::case_141_an_unknown_member_is_rejected
ok ok forms::case_142_a_value_that_its_type_refuses_is_rejected
ok ok forms::case_143_a_list_a_set_or_a_map_of_an_answer_is_never_missing_or_null
ok ok forms::case_144_a_workflow_keeps_its_own_forms_inside_an_answer
ok ok forms::case_145_reading_orders_nothing_and_derives_nothing
ok ok forms::case_146_a_set_and_a_map_are_written_in_the_order_of_the_names
ok ok general::case_159_no_function_panics_whatever_it_is_given
ok ok general::case_160_the_types_have_the_traits_of_the_specification
ok ok long_lists::case_170_a_long_workflow_list_keeps_the_order_of_equal_keys
ok ok long_lists::case_171_a_long_list_of_spaces_keeps_the_order_of_equal_names
ok ok long_lists::case_172_a_long_reload_answer_keeps_the_order_of_equal_files
ok ok long_lists::case_173_two_entries_of_one_file_keep_the_order_they_were_given_in
ok ok long_lists::cases_170_to_172_the_long_order_is_the_one_of_the_test_cases
ok ok requests::case_147_the_requests_of_ex17_are_written_as_shown_and_read_back
ok ok requests::case_148_an_optional_member_may_be_null_and_the_file_is_any_text
ok ok requests::case_149_a_source_root_starts_with_a_slash
ok ok requests::case_150_a_base_version_is_a_whole_number_of_32_bits
ok ok requests::case_151_a_member_that_the_request_does_not_have_is_rejected
ok ok requests::case_152_a_request_with_a_workflow_file_is_limited_like_any_other
ok ok requests::case_153_a_required_member_of_a_request_must_be_there
ok ok schemas::case_154_the_schema_of_a_request_is_a_closed_object_with_descriptions
ok ok schemas::case_155_the_schemas_carry_the_pattern_of_a_root_and_the_bounds_of_a_version
ok ok schemas::case_156_the_schema_of_a_request_accepts_the_examples_and_refuses_what_the_reader_refuses
ok ok schemas::case_157_a_body_that_decodes_is_valid_and_one_case_is_wider
ok ok schemas::case_158_the_schemas_of_the_answers_are_closed_objects_and_accept_the_examples
ok ok skeleton::case_101_the_module_exports_its_names_and_the_members_of_its_types
ok ok views::case_113_an_accepted_version_is_the_record_without_its_address
ok ok views::case_114_the_status_of_a_schedule_for_the_24_combinations
ok ok views::case_115_the_statuses_of_ex14_are_written_as_shown
ok ok views::case_116_a_summary_takes_each_member_from_one_document_and_compares_nothing
ok ok views::case_117_a_detail_keeps_the_text_as_it_is
ok ok views::case_118_the_summaries_of_ex15_are_written_as_shown
ok ok views::case_119_the_details_of_ex16_are_written_as_shown
ok ok views::case_120_the_inputs_agree_with_each_other
```

`contracts_foundation`:

```text
ok ok clock::case_59_time_moves_only_when_the_test_moves_it
ok ok clock::case_60_clones_share_one_time_and_one_set_of_sleeps
ok ok clock::case_61_a_sleep_is_woken_and_completes_when_the_time_reaches_its_deadline
ok ok clock::case_62_a_sleep_with_a_deadline_that_is_not_later_than_now_completes_at_once
ok ok clock::case_63_sleep_fixes_its_deadline_when_it_is_called
ok ok clock::case_64_pending_sleeps_count_from_creation_until_the_deadline_or_the_drop
ok ok clock::case_65_a_completed_sleep_does_not_count_again_when_the_time_goes_back
ok ok clock::case_66_a_sleep_that_did_not_complete_is_pending_again_when_the_time_goes_back
ok ok clock::case_67_wait_for_pending_completes_once_enough_sleeps_are_pending
ok ok clock::case_68_an_arc_of_a_clock_is_a_clock
ok ok clock::case_69_the_manual_clock_is_send_and_sync_and_its_sleeps_are_send
ok ok content_hash::case_30_of_is_the_sha_256_digest_of_the_bytes
ok ok content_hash::case_31_equal_bytes_give_equal_hashes
ok ok content_hash::case_32_parsing_accepts_only_the_canonical_form
ok ok content_hash::case_33_json_writes_and_reads_one_checked_string
ok ok duration::case_47_parsing_reads_a_whole_number_and_one_unit
ok ok duration::case_48_parsing_rejects_every_other_shape
ok ok duration::case_49_parsing_rejects_more_seconds_than_fit
ok ok duration::case_50_display_uses_the_largest_unit_that_divides_the_length
ok ok duration::case_51_constants_order_and_the_standard_duration
ok ok duration::case_52_json_and_yaml_read_and_write_one_checked_string
ok ok duration::case_53_the_schema_is_a_string_with_the_duration_pattern
ok ok format_version::case_03_new_rejects_zero_and_accepts_one_to_the_largest_number
ok ok format_version::case_04_check_supported_accepts_up_to_the_newest_version
ok ok format_version::case_05_versions_order_by_number_and_print_as_decimal
ok ok format_version::case_06_json_writes_and_reads_an_integer
ok ok format_version::case_07_json_rejects_everything_but_an_integer_from_one
ok ok format_version::case_08_yaml_reads_a_plain_scalar_and_rejects_zero
ok ok format_version::case_09_the_schema_is_an_integer_from_one
ok ok interval::case_54_new_accepts_a_start_that_is_not_after_the_end
ok ok interval::case_55_the_start_belongs_to_the_interval_and_the_end_does_not
ok ok interval::case_56_json_writes_start_and_end_as_timestamps
ok ok interval::case_57_json_reads_exactly_start_and_end
ok ok interval::case_58_the_schema_is_an_object_with_two_required_timestamps
ok ok names::case_14_check_name_uses_the_kind_of_name_it_is_given
ok ok names::case_19_the_message_names_the_value_the_character_and_the_rule
ok ok names::space_name::case_10_accepts_valid_names_and_keeps_the_text
ok ok names::space_name::case_11_rejects_the_empty_name
ok ok names::space_name::case_12_counts_the_length_in_characters_and_checks_it_first
ok ok names::space_name::case_13_reports_the_first_character_that_breaks_the_rule
ok ok names::space_name::case_15_gives_its_text_back_and_orders_as_text
ok ok names::space_name::case_16_json_writes_and_reads_one_checked_string
ok ok names::space_name::case_17_works_as_a_map_key_in_json_and_yaml
ok ok names::space_name::case_18_the_schema_is_a_string_with_the_name_pattern
ok ok names::step_id::case_10_accepts_valid_names_and_keeps_the_text
ok ok names::step_id::case_11_rejects_the_empty_name
ok ok names::step_id::case_12_counts_the_length_in_characters_and_checks_it_first
ok ok names::step_id::case_13_reports_the_first_character_that_breaks_the_rule
ok ok names::step_id::case_15_gives_its_text_back_and_orders_as_text
ok ok names::step_id::case_16_json_writes_and_reads_one_checked_string
ok ok names::step_id::case_17_works_as_a_map_key_in_json_and_yaml
ok ok names::step_id::case_18_the_schema_is_a_string_with_the_name_pattern
ok ok names::workflow_name::case_10_accepts_valid_names_and_keeps_the_text
ok ok names::workflow_name::case_11_rejects_the_empty_name
ok ok names::workflow_name::case_12_counts_the_length_in_characters_and_checks_it_first
ok ok names::workflow_name::case_13_reports_the_first_character_that_breaks_the_rule
ok ok names::workflow_name::case_15_gives_its_text_back_and_orders_as_text
ok ok names::workflow_name::case_16_json_writes_and_reads_one_checked_string
ok ok names::workflow_name::case_17_works_as_a_map_key_in_json_and_yaml
ok ok names::workflow_name::case_18_the_schema_is_a_string_with_the_name_pattern
ok ok no_panic::case_73_parsing_hostile_text_returns_an_error_and_does_not_panic
ok ok no_panic::case_74_arithmetic_and_conversions_at_the_limits_return
ok ok run_id::case_20_new_writes_the_start_time_without_colons_and_the_suffix
ok ok run_id::case_21_the_suffix_is_the_entropy_in_base_36
ok ok run_id::case_22_new_cuts_the_start_time_to_the_second
ok ok run_id::case_23_new_works_at_both_ends_of_the_range
ok ok run_id::case_24_parsing_gives_the_start_the_suffix_and_the_text_back
ok ok run_id::case_25_parsing_rejects_every_other_shape
ok ok run_id::case_26_parsing_rejects_a_start_time_that_does_not_exist_or_is_out_of_range
ok ok run_id::case_27_run_ids_sort_by_start_time_and_then_by_suffix
ok ok run_id::case_28_json_reads_and_writes_one_checked_string_also_as_a_map_key
ok ok run_id::case_29_text_with_characters_of_several_bytes_is_rejected_without_a_panic
ok ok skeleton::case_01_the_crate_root_exports_the_base_types_and_the_modules
ok ok timestamp::case_34_parsing_reads_both_shapes_as_milliseconds_since_1970
ok ok timestamp::case_35_display_always_writes_three_digits_of_milliseconds
ok ok timestamp::case_36_from_unix_millis_accepts_only_the_range
ok ok timestamp::case_37_parsing_rejects_every_other_shape
ok ok timestamp::case_38_parsing_rejects_a_date_or_a_time_of_day_that_does_not_exist
ok ok timestamp::case_39_29_february_exists_only_in_leap_years
ok ok timestamp::case_40_parsing_rejects_a_time_out_of_range_after_the_date_check
ok ok timestamp::case_41_adding_and_subtracting_a_duration_stays_in_the_range
ok ok timestamp::case_42_millis_since_and_truncated_to_seconds
ok ok timestamp::case_43_converts_to_and_from_a_jiff_timestamp
ok ok timestamp::case_44_timestamps_order_by_time_and_debug_shows_the_text
ok ok timestamp::case_45_json_writes_the_canonical_text_and_reads_both_shapes
ok ok timestamp::case_46_the_schema_is_a_date_time_string_with_the_pattern
ok ok workspace::case_75_the_root_manifest_lists_the_shared_dependencies
ok ok workspace::case_76_the_root_manifest_holds_the_workspace_lints
ok ok workspace::case_77_clippy_toml_exempts_tests_and_forbids_time_outside_the_clock
ok ok workspace::case_78_claude_md_has_the_technical_decisions_inside_the_code_rules
ok ok workspace::case_80_no_manifest_turns_on_the_multi_thread_runtime
ok ok workspace::case_81_only_the_platform_crate_may_name_unsafe_code_and_target_os
```

`contracts_state`:

```text
ok ok general::case_50_reading_hostile_bytes_returns_an_error_and_does_not_panic
ok ok general::case_51_the_types_have_the_traits_of_the_specification
ok ok reading::case_11_from_json_gives_the_value_of_the_example
ok ok reading::case_12_a_newer_format_is_reported_before_the_content_is_read
ok ok reading::case_13_bytes_that_are_not_a_document_with_a_format_version_are_invalid
ok ok reading::case_14_the_checks_run_in_the_order_of_the_specification
ok ok reading::case_15_reading_accepts_what_is_valid_and_not_canonical
ok ok schemas::case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1
ok ok schemas::case_45_the_schema_of_a_struct_inside_a_document_is_a_closed_object
ok ok schemas::case_46_the_schema_of_a_step_key_is_a_string_with_the_pattern_and_is_inlined
ok ok schemas::case_47_the_schema_of_a_plain_enum_names_exactly_its_texts
ok ok schemas::case_48_the_schema_of_an_enum_with_a_tag_has_one_closed_object_per_variant
ok ok schemas::case_49_every_type_of_the_module_has_a_schema
ok ok skeleton::case_01_the_state_module_exports_the_names_of_the_specification
ok ok skeleton::case_02_the_nine_documents_have_their_kind_and_format_version_1
ok ok step_key::case_34_a_text_without_a_dot_is_a_step
ok ok step_key::case_35_a_list_a_dot_and_a_position_is_an_entry
ok ok step_key::case_36_a_text_without_a_dot_that_is_no_step_id_gives_the_name_error
ok ok step_key::case_37_a_text_with_a_dot_that_is_no_entry_is_malformed
ok ok step_key::case_38_the_errors_print_as_the_specification_says
ok ok step_key::case_39_a_key_converts_from_a_step_id_and_parses_back_from_its_text
ok ok step_key::case_40_steps_order_before_entries_and_entries_by_list_and_position
ok ok step_key::case_41_json_writes_and_reads_one_checked_string
ok ok step_key::case_42_a_key_works_as_a_map_key_in_the_order_of_the_keys
ok ok step_key::case_43_parsing_hostile_text_returns_an_error_and_does_not_panic
ok ok strictness::case_16_an_unknown_member_of_the_document_is_rejected
ok ok strictness::case_17_an_unknown_member_inside_the_document_is_rejected
ok ok strictness::case_18_a_missing_required_member_is_rejected
ok ok strictness::case_19_an_optional_member_reads_as_no_value_when_missing_and_when_null
ok ok strictness::case_20_a_list_or_a_map_must_be_there_also_when_empty
ok ok strictness::case_21_a_value_of_the_wrong_json_type_is_rejected
ok ok strictness::case_22_numbers_are_read_within_the_range_of_their_type
ok ok strictness::case_23_a_value_that_its_base_type_rejects_is_reported_with_the_text_of_that_error
ok ok strictness::case_24_a_member_of_a_struct_that_occurs_twice_is_rejected
ok ok strictness::case_26_a_parameter_value_is_any_json_value_and_is_kept_as_it_is
ok ok strictness::case_27_deep_nesting_and_numbers_out_of_range_give_an_error_and_no_overflow
ok ok strictness::case_28_the_types_check_no_rule_across_members
ok ok values::case_29_a_plain_enum_is_written_as_its_text
ok ok values::case_30_a_plain_enum_reads_from_exactly_its_texts
ok ok values::case_31_a_run_is_finished_with_success_failed_and_cancelled
ok ok values::case_32_an_enum_with_a_tag_is_written_as_an_object_with_kind_first
ok ok values::case_33_an_enum_with_a_tag_reads_exactly_the_members_of_its_variant
ok ok values::case_57_the_start_of_a_process_is_any_text_and_is_kept_as_it_is
ok ok writing::case_04_to_json_gives_exactly_the_bytes_of_the_example
ok ok writing::case_05_the_written_text_has_the_layout
ok ok writing::case_06_serde_json_writes_the_members_in_the_declared_order
ok ok writing::case_07_maps_and_sets_are_written_in_key_order_whatever_the_insertion_order
ok ok writing::case_08_equal_values_give_equal_bytes
ok ok writing::case_09_to_json_refuses_a_value_with_another_format_version
ok ok writing::case_10_a_written_document_reads_back_equal
```

`contracts_step_log`:

```text
ok ok decode::case_18_decode_reads_lines_of_both_streams_and_notes
ok ok decode::case_19_an_entry_and_its_line_give_each_other_back
ok ok decode::case_20_the_text_of_a_line_is_kept_as_it_is
ok ok decode::case_21_a_line_longer_than_the_longest_entry_is_rejected
ok ok decode::case_22_a_line_feed_in_the_line_is_rejected_with_its_place
ok ok decode::case_23_bytes_that_are_not_utf8_are_rejected_with_the_valid_length
ok ok decode::case_24_a_wrong_prefix_is_rejected_with_its_first_29_characters
ok ok decode::case_25_decode_checks_in_the_order_of_the_specification
ok ok decode::case_26_decode_reads_a_note_with_its_two_numbers
ok ok decode::case_27_a_malformed_note_is_rejected_with_its_first_64_characters
ok ok decode::case_28_a_decode_error_prints_its_text
ok ok encode::case_09_encode_line_writes_the_line_and_one_line_feed
ok ok encode::case_10_a_continued_entry_has_a_plus_sign_after_the_marker
ok ok encode::case_11_writing_appends_and_a_header_with_three_lines_is_the_file_e1
ok ok encode::case_12_every_text_without_a_line_feed_is_written_as_it_is
ok ok encode::case_13_a_long_text_and_a_line_feed_are_refused_and_nothing_is_written
ok ok encode::case_14_the_time_is_always_written_with_milliseconds
ok ok encode::case_15_an_entry_is_encoded_as_its_line_and_a_note_with_its_two_numbers
ok ok encode::case_16_a_note_for_nothing_is_refused_and_nothing_is_written
ok ok encode::case_17_an_encode_error_prints_its_text
ok ok files::case_40_a_file_is_its_header_followed_by_its_entries
ok ok files::case_41_reading_e1_from_a_position_and_past_a_half_written_entry
ok ok files::case_42_reading_e2_and_e3_from_every_kind_of_position
ok ok files::case_43_reading_e4_and_files_that_end_or_begin_with_the_note
ok ok files::case_44_dropping_the_middle_changes_no_position
ok ok files::case_67_a_follower_gets_every_line_once_and_a_note_when_lines_are_missing
ok ok files::case_68_a_position_of_an_earlier_version_is_good_in_every_later_one
ok ok general::case_55_no_function_panics_whatever_it_is_given
ok ok general::case_56_the_types_have_the_traits_of_the_specification
ok ok header::case_29_encode_writes_the_header_line
ok ok header::case_30_decode_reads_the_header_and_its_length
ok ok header::case_31_a_newer_format_is_unsupported_whatever_follows_the_version
ok ok header::case_32_everything_that_is_not_a_header_is_malformed
ok ok header::case_33_a_malformed_header_is_reported_with_its_first_line_cut_to_36_bytes
ok ok header::case_34_a_header_error_prints_its_text_and_names_its_source
ok ok json::case_45_an_entry_is_written_with_kind_first_and_reads_back
ok ok json::case_46_reading_accepts_any_order_white_space_and_a_time_without_fraction
ok ok json::case_47_reading_rejects_what_is_missing_unknown_or_of_the_wrong_type
ok ok json::case_48_json_applies_none_of_the_checks_of_encode
ok ok json::case_49_a_line_and_a_note_on_their_own_have_no_kind
ok ok map::case_35_without_a_note_the_header_length_is_the_whole_difference
ok ok map::case_36_with_a_note_the_dropped_middle_maps_to_the_note
ok ok map::case_37_the_length_of_the_note_follows_from_its_two_numbers_only
ok ok map::case_38_sums_saturate_and_differences_stop_at_zero
ok ok map::case_39_the_two_functions_undo_each_other_and_never_decrease
ok ok position::case_05_a_position_holds_its_number_orders_by_it_and_prints_it
ok ok position::case_06_from_str_accepts_what_display_writes
ok ok position::case_07_from_str_rejects_every_other_text
ok ok position::case_08_json_writes_and_reads_a_string_of_digits
ok ok schemas::case_50_the_schema_of_a_position_is_a_string_with_a_pattern_written_in_place
ok ok schemas::case_51_the_schema_of_a_stream_allows_exactly_the_two_texts
ok ok schemas::case_52_the_schema_of_an_entry_is_one_of_a_line_and_a_note
ok ok schemas::case_53_the_schemas_of_a_line_and_of_a_note_are_closed_objects
ok ok schemas::case_54_the_types_with_a_json_form_have_a_schema
ok ok skeleton::case_01_the_module_exports_its_names_and_its_constants
ok ok stream::case_03_a_stream_has_one_text_everywhere
ok ok stream::case_04_json_reads_only_the_two_texts
```

`contracts_step_log_state`:

```text
ok ok reading::case_10_a_step_result_without_the_member_reads_as_before
ok ok reading::case_11_null_reads_as_no_member
ok ok reading::case_12_the_member_reads_wherever_it_stands
ok ok reading::case_13_another_value_of_the_member_is_invalid
ok ok reading::case_14_the_member_twice_is_invalid
ok ok reading::case_15_the_format_is_checked_before_the_member
ok ok reading::case_16_a_member_with_a_near_name_is_invalid
ok ok reading::case_17_reading_returns_for_cut_and_for_deep_input
ok ok schemas::case_18_the_schema_of_the_step_result_has_the_property
ok ok schemas::case_19_the_schema_accepts_and_refuses_what_the_reader_does
ok ok schemas::case_20_the_schema_of_the_cause_names_exactly_its_text
ok ok skeleton::case_01_the_state_module_has_the_enum_and_the_step_result_has_the_member
ok ok skeleton::case_02_the_step_result_keeps_its_kind_and_format_version_1
ok ok skeleton::case_03_the_types_have_the_traits_and_as_str_is_const
ok ok values::case_04_write_failed_is_written_and_read_as_its_text
ok ok values::case_05_the_cause_reads_from_exactly_its_text
ok ok writing::case_06_a_step_result_without_the_member_is_written_as_before
ok ok writing::case_07_a_step_result_with_the_member_is_written_with_it_last
ok ok writing::case_08_writing_with_the_member_keeps_the_rules_of_the_state_files
ok ok writing::case_09_a_step_result_of_another_format_is_not_written
```

`contracts_workflow`:

```text
ok ok json_form::case_63_a_workflow_is_written_in_field_order_without_what_is_absent_or_empty
ok ok json_form::case_64_the_json_form_reads_back_to_an_equal_workflow
ok ok json_form::case_65_an_enum_value_is_written_and_read_in_lower_case
ok ok later::case_59_the_table_holds_the_ten_later_wave_fields_in_order
ok ok later::case_60_no_first_version_field_and_no_other_spelling_is_in_the_table
ok ok later::case_61_a_later_wave_field_at_its_place_fails_the_types_and_the_schema
ok ok later::case_62_the_steps_of_the_draft_that_use_later_wave_fields_fail
ok ok names::case_04_a_pool_name_follows_the_base_name_rule_and_keeps_its_text
ok ok names::case_05_a_pool_name_fails_with_a_name_error_that_says_pool_name
ok ok names::case_06_a_parameter_name_accepts_lower_case_digits_and_underscores
ok ok names::case_07_a_parameter_name_checks_empty_then_length_in_characters
ok ok names::case_08_a_parameter_name_reports_the_first_character_that_breaks_the_rule
ok ok names::case_09_the_messages_of_a_parameter_name_error
ok ok names::case_10_variable_and_secret_names_accept_upper_case_digits_and_underscores
ok ok names::case_11_variable_and_secret_names_check_empty_then_length_and_say_what_they_are
ok ok names::case_12_variable_and_secret_names_report_the_first_character_that_breaks_the_rule
ok ok names::case_13_the_messages_of_a_variable_or_secret_name_error
ok ok names::case_14_a_name_gives_its_text_back_and_orders_as_text
ok ok names::case_15_json_writes_and_reads_one_checked_string
ok ok names::case_16_a_name_works_as_a_map_key_in_json_and_yaml
ok ok names::case_17_the_schema_of_a_name_is_a_string_with_its_pattern
ok ok no_panic::case_75_hostile_text_returns_from_every_function_and_never_reads_as_a_workflow
ok ok params::case_18_a_parameter_type_is_written_in_four_ways_and_no_other
ok ok params::case_19_a_value_is_written_as_a_json_scalar_and_reads_back_equal
ok ok params::case_20_values_are_equal_when_kind_and_content_are
ok ok params::case_21_json_rejects_null_lists_and_maps_as_a_value
ok ok params::case_22_yaml_plain_scalars_read_as_booleans_numbers_and_text
ok ok params::case_23_yaml_quoted_scalars_always_read_as_text
ok ok params::case_24_yaml_rejects_null_lists_maps_and_numbers_out_of_range
ok ok params::case_25_a_floating_point_number_must_be_finite
ok ok params::case_26_a_value_reads_from_every_kind_of_number_a_reader_delivers
ok ok params::case_27_check_value_accepts_a_value_of_the_kind_of_the_type
ok ok params::case_28_check_value_rejects_a_value_of_another_kind
ok ok params::case_29_check_value_rejects_text_that_is_not_one_of_the_choices
ok ok params::case_30_the_messages_of_a_parameter_value_error
ok ok params::case_31_the_schema_of_a_value_is_a_string_a_number_or_a_boolean
ok ok params::case_32_a_parameter_reads_its_four_fields_and_any_scalar_as_its_default
ok ok reading::case_33_the_smallest_document_reads_with_every_other_field_absent
ok ok reading::case_34_the_example_reads_and_every_field_holds_what_the_file_says
ok ok reading::case_35_an_unknown_field_fails_in_each_of_the_ten_file_types
ok ok reading::case_36_a_missing_required_field_fails_and_is_named
ok ok reading::case_37_null_means_absent_for_an_optional_scalar_or_block
ok ok reading::case_38_an_empty_list_or_map_reads_as_empty_and_null_or_a_scalar_in_its_place_fails
ok ok reading::case_39_only_format_1_reads
ok ok reading::case_40_max_runs_attempts_and_backoff_read_a_whole_number_from_1
ok ok reading::case_41_an_enum_field_reads_its_values_in_lower_case_only
ok ok reading::case_42_a_duration_field_reads_the_text_form_of_a_duration
ok ok reading::case_43_a_name_that_breaks_its_rule_fails_with_the_text_of_the_typed_error
ok ok reading::case_44_a_value_of_the_wrong_shape_fails
ok ok reading::case_45_a_document_whose_root_is_not_a_mapping_fails
ok ok reading::case_46_json_reads_a_workflow_with_the_differences_of_json
ok ok reading::case_47_reading_leaves_the_checks_of_other_tasks_undone
ok ok scalars::case_48_a_text_field_holds_a_plain_scalar_exactly_as_written
ok ok scalars::case_49_every_text_field_takes_a_number_or_a_boolean_as_its_text
ok ok scalars::case_50_null_is_not_text_and_a_quoted_null_is
ok ok scalars::case_51_a_block_scalar_is_text_with_the_line_breaks_of_yaml
ok ok scalars::case_52_a_boolean_field_reads_true_and_false_and_no_text
ok ok schema::case_66_the_schema_is_what_schemars_generates_for_a_workflow
ok ok schema::case_67_the_root_describes_an_object_with_the_thirteen_fields
ok ok schema::case_68_the_bounds_the_definitions_and_the_enum_values
ok ok schema::case_69_every_file_type_is_closed_and_every_property_is_described
ok ok schema::case_70_the_root_and_every_definition_are_described
ok ok schema::case_71_every_reference_is_local_and_the_only_url_names_the_draft
ok ok schema::case_72_every_valid_document_reads_and_passes_the_schema_as_does_its_json_form
ok ok schema::case_73_every_invalid_document_fails_to_read_and_fails_the_schema
ok ok schema::case_74_the_known_differences_between_the_types_and_the_schema
ok ok settings::case_53_the_smallest_workflow_has_the_built_in_defaults
ok ok settings::case_54_the_example_resolves_each_setting_from_the_step_then_the_defaults
ok ok settings::case_55_step_settings_resolve_field_by_field_and_a_set_value_wins
ok ok settings::case_56_the_settings_of_the_workflow_fall_back_to_the_built_in_defaults
ok ok settings::case_57_a_hook_timeout_is_its_own_then_the_default_then_none
ok ok settings::case_58_step_settings_work_for_a_step_that_is_not_in_the_workflow
ok ok skeleton::case_01_every_item_is_reached_through_the_workflow_module
ok ok skeleton::case_03_every_type_is_a_value_that_threads_may_share
```

`dashboard_ui`:

```text
ok ok added::case_48_a_websocket_handshake_is_a_request_like_every_other
ok ok added::case_49_a_status_of_the_daemon_that_is_not_from_200_to_599_is_not_sent
ok ok forward::case_25_only_the_read_only_commands_reach_the_daemon
ok ok forward::case_26_the_route_decides_first_and_sees_the_target_without_the_key
ok ok forward::case_27_the_daemon_receives_the_target_and_the_body_and_nothing_else_of_the_request
ok ok forward::case_28_a_body_up_to_the_limit_is_forwarded_whole_and_a_longer_one_is_not
ok ok forward::case_29_an_answer_of_the_daemon_passes_with_its_status_and_its_body
ok ok forward::case_30_the_dashboard_answers_as_the_socket_does_and_changes_nothing
ok ok forward::case_31_a_large_answer_of_the_daemon_passes_whole
ok ok forward::case_32_without_a_daemon_a_command_is_unavailable_and_the_rest_works
ok ok forward::case_33_a_daemon_that_closes_without_an_answer_is_unavailable
ok ok forward::case_34_connections_do_not_wait_for_each_other
ok ok forward::case_35_a_client_that_goes_frees_its_connection_and_drops_its_forward
ok ok gate_host_origin::case_12_the_host_is_the_loopback_address_or_localhost_with_any_port
ok ok gate_host_origin::case_13_every_other_host_is_refused
ok ok gate_host_origin::case_14_a_request_without_one_host_or_without_a_target_in_origin_form_is_refused
ok ok gate_host_origin::case_15_no_origin_and_the_origin_of_the_host_pass
ok ok gate_host_origin::case_16_every_other_origin_is_refused
ok ok gate_host_origin::case_17_the_first_check_that_fails_answers
ok ok gate_host_origin::case_18_a_preflight_request_is_a_request_like_every_other
ok ok gate_key::case_10_of_eight_requests_of_the_link_at_once_exactly_one_is_redirected
ok ok gate_key::case_11_a_request_that_host_or_origin_refuses_does_not_spend_the_link
ok ok gate_key::case_6_every_address_without_a_valid_key_gets_one_and_the_same_refusal
ok ok gate_key::case_7_a_refusal_comes_after_the_body_was_read
ok ok gate_key::case_8_the_link_is_answered_once_with_the_redirect_to_the_session
ok ok gate_key::case_9_only_a_whole_get_spends_the_link
ok ok no_request::case_36_bytes_that_are_no_request_get_no_page_and_do_not_end_the_server
ok ok no_request::case_37_a_connection_carries_one_request
ok ok pages::case_19_the_table_of_the_pages_is_what_the_folder_of_the_pages_holds
ok ok pages::case_20_every_address_of_the_first_page_is_relative_and_served
ok ok pages::case_21_every_embedded_file_is_served_under_its_exact_path
ok ok pages::case_22_a_path_that_is_no_embedded_file_is_no_page
ok ok pages::case_23_a_page_is_read_with_get_only
ok ok pages::case_24_every_kind_of_answer_has_the_fixed_headers
ok ok start::case_1_the_one_line_of_output_is_the_link_and_the_port_serves
ok ok start::case_2_a_named_port_is_the_port_of_the_link_and_serves
ok ok start::case_3_a_port_that_is_held_gives_the_bind_error_and_no_output
ok ok start::case_4_the_keys_are_the_hexadecimal_digits_of_the_two_halves_of_the_entropy
ok ok start::case_5_the_constants_and_the_default_limits
ok ok stop_and_log::case_44_after_the_stop_the_port_is_gone
ok ok stop_and_log::case_45_a_stop_waits_for_nothing
ok ok stop_and_log::case_46_no_connection_to_the_socket_at_the_start_or_for_what_ui_answers_itself
ok ok stop_and_log::case_47_the_log_holds_the_records_of_the_table_and_nothing_of_a_request
ok ok time_limits::case_38_an_idle_server_and_an_ended_connection_hold_no_sleep
ok ok time_limits::case_39_a_request_has_30_seconds_from_the_moment_its_connection_is_accepted
ok ok time_limits::case_40_a_forward_holds_no_sleep_and_has_no_time_limit
ok ok time_limits::case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time
ok ok time_limits::case_42_a_connection_beyond_the_limit_is_accepted_only_when_an_open_one_has_ended
ok ok time_limits::case_43_a_limit_of_no_connection_is_taken_as_one
```

`ops_prune`:

```text
ok ok age::case_26_the_time_rules_remove_an_old_run_and_the_logs_of_a_younger_one
ok ok age::case_27_a_run_falls_under_a_rule_when_its_end_is_exactly_the_rule_before_now
ok ok age::case_28_the_walk_ends_at_the_first_run_whose_id_is_too_young
ok ok age::case_29_a_rule_counts_from_the_end_of_a_run_and_not_from_its_start
ok ok age::case_30_the_start_time_stands_for_the_end_of_a_finished_run_that_has_none
ok ok age::case_31_a_run_state_with_an_old_time_never_makes_a_run_go_earlier_than_its_id_allows
ok ok age::case_32_keep_logs_never_touches_a_run_folder_without_a_usable_run_state
ok ok age::case_33_keep_runs_removes_a_run_folder_without_a_usable_run_state
ok ok age::case_34_keep_logs_that_is_longer_than_keep_runs_is_no_error_and_never_acts
ok ok age::case_35_every_standing_is_met_by_the_time_rules_as_the_specification_says
ok ok age::case_36_nothing_of_a_run_with_a_marker_is_removed_by_any_rule
ok ok age::case_37_a_young_folder_without_a_run_state_stays_whatever_the_rule
ok ok age::case_38_the_walk_asks_for_the_next_page_after_a_thousand_runs
ok ok age::case_39_the_walk_goes_over_every_workflow_and_leaves_their_folders
ok ok age::case_40_a_second_cleanup_finds_nothing_to_do_and_no_trace_of_the_first
ok ok age::case_41_with_no_rule_set_no_run_folder_and_no_log_is_removed
ok ok age::case_42_every_cleanup_begins_with_the_sweep_whatever_the_rules
ok ok age::case_43_a_run_that_is_created_while_the_cleanup_works_is_reached_by_no_rule
ok ok daemon_log::case_112_a_kept_part_that_overlaps_the_place_it_is_copied_to_is_copied_whole
ok ok daemon_log::case_113_a_log_that_cannot_be_opened_is_one_failure_and_the_cleanup_goes_on
ok ok daemon_log::case_61_on_linux_nothing_at_the_path_of_the_log_is_looked_at
ok ok daemon_log::case_62_nothing_at_the_path_of_the_log_is_absent_and_nothing_is_created
ok ok daemon_log::case_63_a_a_log_of_exactly_the_bound_is_not_trimmed
ok ok daemon_log::case_63_b_an_empty_log_is_not_trimmed
ok ok daemon_log::case_64_a_log_above_its_bound_is_cut_to_its_last_whole_lines_in_place
ok ok daemon_log::case_65_a_log_without_a_line_feed_is_cut_at_the_bound
ok ok daemon_log::case_66_a_line_feed_that_is_the_last_byte_begins_no_kept_part
ok ok daemon_log::case_67_keep_bytes_above_max_bytes_is_taken_as_max_bytes
ok ok daemon_log::case_68_a_a_link_at_the_path_of_the_log_is_never_opened
ok ok daemon_log::case_68_b_a_folder_at_the_path_of_the_log_is_refused
ok ok daemon_log::case_68_c_a_log_with_a_second_name_is_refused
ok ok daemon_log::case_69_a_a_log_of_exactly_16_mib_is_within_the_default_bound
ok ok daemon_log::case_69_b_a_log_one_line_above_16_mib_is_cut_to_its_last_4_mib_of_whole_lines
ok ok daemon_log::case_70_the_trim_comes_before_the_sweep_and_the_rules_and_counts_as_freed
ok ok daemon_log::case_71_only_the_file_with_the_name_of_the_log_at_the_top_of_the_data_root_is_the_log
ok ok daemon_log::case_72_a_trim_that_keeps_nothing_leaves_the_file_with_no_bytes
ok ok interface::case_01_every_name_of_section_5_is_exported_with_its_form_its_value_and_its_text
ok ok interface::case_02_a_outside_a_runtime_the_future_is_ready_at_its_first_poll
ok ok interface::case_02_b_on_a_runtime_the_result_is_the_same
ok ok interface::case_03_the_path_of_the_log_of_the_daemon_and_the_default_bounds
ok ok output::case_52_a_run_that_cannot_be_removed_is_one_failure_and_the_walk_goes_on
ok ok output::case_53_a_regular_file_at_runs_stops_the_cleanup_at_the_sweep
ok ok output::case_54_a_link_at_runs_stops_the_cleanup_and_is_not_gone_through
ok ok output::case_55_a_regular_file_at_active_stops_the_cleanup
ok ok output::case_56_what_is_not_of_the_layout_is_counted_named_and_left
ok ok output::case_57_the_first_line_is_written_before_anything_is_touched
ok ok output::case_58_a_control_character_in_a_path_is_written_as_the_replacement_character
ok ok output::case_59_the_report_names_twenty_runs_and_counts_all
ok ok output::case_60_a_link_at_the_steps_of_a_run_blocks_its_logs_and_is_not_gone_through
ok ok root::case_106_a_second_spelling_of_the_home_folder_is_the_home_folder
ok ok root::case_107_a_second_spelling_of_a_folder_above_the_home_folder_is_refused
ok ok root::case_108_a_a_home_folder_below_the_data_root_under_its_own_names_is_refused
ok ok root::case_108_b_the_home_folder_below_the_data_root_is_found_before_the_owner_is_asked
ok ok root::case_108_c_without_the_link_the_data_root_beside_the_home_folder_is_cleaned
ok ok root::case_109_a_data_root_behind_a_regular_file_cannot_be_looked_at
ok ok root::case_110_a_home_folder_that_cannot_be_looked_at_refuses_the_cleanup
ok ok root::case_14_a_text_that_is_no_absolute_path_without_dots_and_control_characters_is_refused
ok ok root::case_15_the_root_of_the_file_system_is_refused_by_its_text_before_the_home_folder
ok ok root::case_16_a_link_to_the_root_of_the_file_system_is_refused_by_what_it_is
ok ok root::case_17_a_nothing_at_the_data_root_is_missing_and_nothing_is_created
ok ok root::case_17_b_a_link_that_leads_nowhere_is_missing
ok ok root::case_18_a_a_regular_file_at_the_data_root_is_not_a_folder
ok ok root::case_18_b_a_link_to_a_regular_file_is_not_a_folder
ok ok root::case_19_a_data_root_that_is_the_home_folder_or_above_it_as_a_text_is_refused
ok ok root::case_20_a_a_link_to_the_home_folder_is_the_home_folder
ok ok root::case_20_b_a_home_folder_that_is_given_as_a_link_to_the_data_root_is_found
ok ok root::case_20_c_a_link_to_a_folder_above_the_home_folder_is_refused
ok ok root::case_20_d_the_home_folder_is_found_before_the_owner_is_asked
ok ok root::case_21_a_data_root_below_the_home_folder_passes_and_so_does_no_home_folder
ok ok root::case_22_a_user_that_does_not_own_the_data_root_is_refused_and_nothing_is_touched
ok ok root::case_23_a_a_data_root_that_is_a_link_to_a_folder_is_cleaned_where_the_link_leads
ok ok root::case_23_b_a_data_root_behind_a_link_is_cleaned_where_the_link_leads
ok ok root::case_24_the_text_of_the_data_root_is_taken_as_it_is_given
ok ok root::case_25_the_order_of_the_checks
ok ok settings::case_04_from_config_gives_the_data_root_and_the_three_rules_of_the_configuration
ok ok settings::case_05_from_step_reads_the_four_variables_and_passes_every_other_pair_over
ok ok settings::case_06_the_data_root_must_be_set
ok ok settings::case_07_a_value_that_is_not_utf_8_and_an_empty_value_are_faults
ok ok settings::case_08_a_time_rule_is_a_duration_that_is_not_zero
ok ok settings::case_09_the_size_rule_is_a_whole_number_of_mebibytes_from_1_to_4294967295
ok ok settings::case_10_a_name_with_the_prefix_that_is_none_of_the_four_is_unknown
ok ok settings::case_11_of_several_faults_the_first_in_the_order_is_reported
ok ok settings::case_12_step_vars_gives_the_pairs_that_from_step_reads_back
ok ok settings::case_13_a_rule_of_zero_is_refused_before_anything_is_looked_at
ok ok size::case_111_a_size_pass_that_meets_a_run_that_is_gone_leaves_the_rule_to_the_other_cleanup
ok ok size::case_44_the_size_rule_removes_the_oldest_runs_until_the_estimate_is_within_the_rule
ok ok size::case_45_a_size_within_the_rule_removes_nothing
ok ok size::case_46_one_byte_above_the_rule_removes_one_run
ok ok size::case_47_a_rule_that_cannot_be_met_removes_every_finished_run_and_is_a_failure
ok ok size::case_48_the_size_is_taken_after_the_time_rules_have_worked
ok ok size::case_49_a_run_that_both_passes_keep_is_counted_by_both_and_noted_once
ok ok size::case_50_the_size_rule_removes_a_run_folder_without_a_usable_run_state
ok ok size::case_51_the_oldest_run_goes_first_whatever_its_space_and_its_workflow
```

`ops_wire_prune`:

```text
- FAILED command_line::case_01_the_helps_name_the_command_and_its_options
- ok command_line::case_02_what_clap_refuses_is_a_wrong_usage_and_cleans_nothing
- FAILED command_line::case_03_the_option_without_a_value_shows_the_usage_of_the_command
- FAILED command_line::case_04_the_option_with_the_step_flag_is_a_wrong_usage
- FAILED command_line::case_05_the_option_twice_is_a_wrong_usage_wherever_the_two_stand
- ok command_line::case_06_a_wrong_usage_is_found_before_the_clock_is_created
- FAILED failures::case_23_a_named_file_that_is_missing_fails_the_command
- FAILED failures::case_24_a_file_that_is_not_valid_fails_the_command
- FAILED failures::case_25_a_variable_that_names_no_setting_fails_the_command
- FAILED failures::case_26_a_root_that_is_left_to_its_default_fails_without_a_home_folder
- FAILED failures::case_27_a_test_clock_file_that_is_missing_fails_the_command
- FAILED failures::case_28_a_data_root_that_does_not_exist_is_refused_and_not_made
- FAILED failures::case_29_a_data_root_that_is_a_file_is_refused
- FAILED failures::case_30_a_data_root_at_or_above_the_home_folder_of_the_process_is_refused
- FAILED failures::case_31_a_stop_keeps_the_lines_that_were_written_and_adds_one_on_standard_error
- FAILED failures::case_32_a_size_rule_that_is_not_met_gives_the_whole_report_and_the_exit_code_1
- FAILED failures::case_33_a_standard_output_that_refuses_the_first_write_stops_the_cleanup
- FAILED failures::case_34_the_log_of_the_daemon_is_trimmed_on_macos_and_left_alone_elsewhere
- FAILED helper::case_35_a_look_fails_unless_the_folder_differs_exactly_as_it_says
- FAILED helper::case_36_the_sandbox_is_a_folder_of_its_own_and_counts_what_it_starts
- ok helper::case_65_a_result_that_nobody_looked_at_fails_its_test
- FAILED helper::case_66_a_cleanup_needs_no_home_folder_when_its_roots_are_named
- ok refusals::case_37_a_text_that_is_no_plain_word_and_no_path_of_the_sandbox_is_refused
- ok refusals::case_58_an_entry_below_the_sandbox_that_may_lead_out_is_refused
- ok refusals::case_59_in_front_of_the_word_only_the_option_and_the_help_may_stand
- ok refusals::case_60_a_name_of_a_variable_that_is_no_plain_name_is_refused
- ok refusals::case_61_a_home_folder_that_is_no_path_of_the_sandbox_is_refused
- ok refusals::case_62_a_call_that_does_not_name_the_data_root_of_its_mode_is_refused
- ok refusals::case_63_a_configuration_file_that_the_helper_did_not_write_is_refused
- ok refusals::case_64_write_config_and_below_refuse_what_could_name_a_path_outside
- FAILED report::case_07_a_cleanup_reports_and_removes_and_a_second_one_finds_nothing
- FAILED report::case_08_the_option_is_taken_in_front_of_the_command_and_behind_it
- FAILED report::case_09_the_time_of_the_cleanup_is_the_time_of_the_test_clock
- FAILED report::case_10_an_empty_data_root_without_rules_gives_the_shortest_report
- FAILED settings::case_11_the_option_wins_over_the_variable_that_names_a_file
- FAILED settings::case_12_the_variable_names_the_file_and_a_setting_variable_overrides_it
- FAILED settings::case_13_the_variables_alone_give_the_settings_when_no_file_is_named
- FAILED settings::case_14_a_setting_variable_overrides_the_file
- FAILED settings::case_15_a_file_that_is_named_by_its_name_alone_is_read_in_the_working_directory
- FAILED settings::case_16_without_the_step_flag_the_variables_of_a_step_change_nothing
- FAILED settings::case_17_a_variable_whose_value_is_not_utf_8_breaks_nothing
- FAILED source::case_67_the_crate_of_the_binary_calls_the_cleanup_once_behind_its_gate
- FAILED step::case_18_a_step_takes_its_settings_from_its_variables
- FAILED step::case_19_a_step_loads_no_configuration
- FAILED step::case_20_a_step_without_rules_removes_nothing
- FAILED step::case_21_a_step_without_its_data_root_does_not_fall_back_to_the_configuration
- FAILED step::case_22_a_step_variable_that_is_refused_fails_the_step
```

`platform`:

```text
ok ok atomic_write::case_61_the_file_holds_exactly_the_bytes_and_no_temporary_file_is_left
ok ok atomic_write::case_62_the_old_content_stays_in_every_other_name_of_the_old_file
ok ok atomic_write::case_63_a_temporary_file_of_an_interrupted_write_does_not_stand_in_the_way
ok ok atomic_write::case_64_a_symbolic_link_is_replaced_and_its_target_is_not_changed
ok ok atomic_write::case_65_the_written_file_has_the_permissions_of_a_new_file
ok ok atomic_write::case_66_a_path_without_a_file_name_is_refused_and_nothing_is_written
ok ok atomic_write::case_67_a_missing_folder_is_not_created
ok ok atomic_write::case_68_a_folder_that_holds_the_temporary_name_stays_with_what_is_in_it
ok ok atomic_write::case_69_a_folder_that_may_not_be_written_keeps_the_old_file
ok ok atomic_write::case_70_a_folder_at_the_path_fails_the_rename_and_stays_as_it_is
ok ok atomic_write::case_71_a_file_name_that_leaves_no_room_for_the_temporary_name_cannot_be_written
ok ok atomic_write::case_72_a_reader_never_sees_a_missing_file_or_a_part_of_one
ok ok atomic_write::case_84_a_writer_that_is_killed_leaves_a_whole_file
ok ok atomic_write::helper_write_one_file_over_and_over
ok ok clock_from_env::case_28_with_the_variable_set_the_clock_reads_the_file
ok ok clock_from_env::case_29_with_the_variable_set_a_bad_file_is_an_error_and_never_the_system_clock
ok ok clock_from_env::case_30_without_the_variable_the_clock_is_the_system_clock
ok ok clock_from_env::helper_print_the_clock_of_this_process
ok ok file_clock::case_18_now_is_what_the_file_says_at_every_call
ok ok file_clock::case_19_a_file_that_cannot_be_read_keeps_the_last_time
ok ok file_clock::case_20_clones_read_the_same_file_and_share_the_last_time
ok ok file_clock::case_21_open_fails_for_a_file_that_cannot_be_read_or_holds_no_timestamp
ok ok file_clock::case_22_a_sleep_that_is_due_completes_at_its_first_poll_without_a_runtime
ok ok file_clock::case_23_real_time_alone_completes_nothing_and_the_file_is_read_at_every_poll
ok ok file_clock::case_24_a_pending_sleep_is_woken_within_two_poll_intervals
ok ok file_clock::case_25_sleep_fixes_its_deadline_when_it_is_called
ok ok file_clock::case_26_a_task_that_sleeps_finishes_once_the_file_shows_the_deadline
ok ok file_clock::case_27_the_largest_duration_does_not_panic
ok ok process::case_32_a_process_id_is_a_number_from_one_to_the_largest_id
ok ok process::case_33_ids_print_as_decimal_order_as_numbers_and_know_the_own_process
ok ok process::case_34_the_text_of_a_process_start_is_kept_as_it_is
ok ok process::case_35_any_other_text_is_not_a_process_start
ok ok process::case_36_the_own_process_has_a_start_that_stays_the_same
ok ok process::case_37_the_text_is_what_the_system_records_for_the_process
ok ok process::case_38_a_child_is_alive_until_it_has_ended
ok ok process::case_39_an_id_that_no_process_has_is_not_running
ok ok process::case_40_a_process_that_has_ended_and_is_not_collected_is_not_running
ok ok process::case_41_a_process_that_may_not_be_inspected_is_not_alive
ok ok signal::case_46_a_signal_for_a_process_ends_it_with_that_signal
ok ok signal::case_47_a_signal_for_a_group_reaches_every_process_of_the_group
ok ok signal::case_48_a_signal_for_a_process_does_not_touch_the_other_members_of_its_group
ok ok signal::case_49_an_id_that_no_process_has_is_an_outcome_and_not_an_error
ok ok signal::case_50_process_1_and_its_group_are_never_signalled
ok ok signal::case_51_a_process_or_a_group_that_has_ended_and_is_not_collected_gives_no_error
ok ok signal::case_52_a_process_of_root_may_not_be_signalled_by_another_user
ok ok skeleton::case_01_the_crate_root_exports_every_item_of_section_5
ok ok skeleton::case_02_the_types_have_the_derives_and_the_bounds_of_section_5
ok ok skeleton::case_03_every_error_prints_the_text_of_section_5_and_keeps_its_source
ok ok system::case_05_the_platform_is_the_system_that_uname_names
ok ok system::case_59_the_host_name_is_what_uname_prints
ok ok system_clock::case_07_now_is_the_wall_clock_of_the_system
ok ok system_clock::case_08_a_sleep_that_is_due_completes_at_its_first_poll_without_a_runtime
ok ok system_clock::case_09_a_pending_sleep_is_woken_once_in_every_longest_timer_wait
ok ok system_clock::case_10_a_pending_timer_is_kept_and_the_waker_of_the_latest_poll_is_woken
ok ok system_clock::case_11_the_timer_is_set_for_the_time_that_is_left
ok ok system_clock::case_12_the_largest_duration_and_the_latest_deadline_do_not_panic
ok ok users::case_54_the_current_user_id_is_the_one_that_id_prints
ok ok users::case_55_the_current_user_has_the_name_and_the_groups_that_id_prints
ok ok users::case_56_root_has_the_name_and_the_groups_that_id_prints
ok ok users::case_57_a_user_id_that_no_user_has_gives_nothing
ok ok workspace::case_74_the_root_manifest_lists_the_crate_and_libc
ok ok workspace::case_75_the_crate_table_of_claude_md_has_the_row_of_the_crate
ok ok workspace::case_76_the_manifest_of_the_crate_is_the_one_of_section_4
ok ok workspace::case_77_the_source_of_the_crate_follows_the_rules_of_section_4
```

`platform_group_members`:

```text
ok ok chain::case_10_no_look_misses_a_member_of_a_chain_of_short_processes
ok ok groups::case_03_an_id_that_no_group_has_gives_no
ok ok groups::case_04_a_leader_that_runs_then_has_ended_and_is_held_then_is_collected
ok ok groups::case_05_the_ended_held_leader_with_a_member_that_runs_gives_yes
ok ok groups::case_06_a_running_process_whose_id_names_no_group_gives_no
ok ok groups::case_08_the_test_process_is_a_member_of_its_own_group
ok ok groups::case_09_a_group_of_seventy_in_which_all_but_one_have_ended_and_are_held
ok ok groups::case_12_a_process_that_joins_the_group_of_an_ended_held_leader_counts
ok ok groups::case_13_looks_from_four_threads_at_once_agree
ok ok interface::case_01_the_function_and_its_error_are_reached_from_the_crate_root
ok ok interface::case_02_the_texts_and_the_sources_of_the_five_errors
ok ok leaver::case_07_a_process_that_left_the_group_is_no_member
ok ok leaver::helper_of_case_07_starts_a_process_in_a_group_of_its_own
ok ok source::case_14_the_source_of_the_crate_names_one_call_that_signals
ok ok threads::case_11_a_program_whose_first_thread_has_ended_is_a_member
```

`platform_open`:

```text
ok ok interface::case_01_the_interface_is_reached_from_the_crate_root_with_its_signatures_and_bounds
ok ok interface::case_02_the_texts_of_the_kinds_and_of_the_two_errors
ok ok kinds::case_10_a_named_pipe_without_a_writer_does_not_hold_the_call
ok ok kinds::case_11_a_named_pipe_that_may_not_be_read_is_named_as_a_named_pipe
ok ok kinds::case_12_a_folder_is_a_folder_whether_it_may_be_read_or_not
ok ok kinds::case_13_dev_null_is_a_device
ok ok kinds::case_14_a_socket_is_a_socket
ok ok links::case_15_a_link_to_a_regular_file_is_followed_or_refused
ok ok links::case_16_links_to_what_is_not_a_regular_file
ok ok links::case_17_a_link_that_leads_nowhere
ok ok links::case_18_a_link_in_a_circle
ok ok links::case_19_links_in_the_folders_above_the_last_component_are_followed
ok ok refused::case_20_nothing_the_empty_path_and_a_path_with_a_nul_byte
ok ok refused::case_21_a_path_through_a_regular_file
ok ok refused::case_22_a_regular_file_that_the_user_may_not_read
ok ok refused::case_23_a_file_in_a_folder_that_the_user_may_not_enter
ok ok regular::case_03_a_regular_file_is_opened_with_its_mode_its_owner_its_size_and_its_bytes
ok ok regular::case_04_the_mode_is_the_twelve_permission_bits_of_the_file
ok ok regular::case_05_the_size_and_the_bytes_of_files_of_0_of_1_and_of_65537_bytes
ok ok regular::case_06_the_owner_is_the_owner_of_the_file_and_not_the_user_of_the_process
ok ok regular::case_07_the_values_and_the_bytes_stay_those_of_the_opened_file_when_the_path_changes
ok ok regular::case_08_the_values_are_of_the_open_and_a_read_gets_what_the_file_holds_then
ok ok regular::case_09_the_path_is_given_to_the_system_as_it_is
ok ok source::case_26_the_source_of_the_open_has_no_unsafe_no_choice_by_system_and_no_flag_number
ok ok swapped::case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file
ok ok swapped::case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call
ok ok swapped::case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link
ok ok swapped::case_44_two_files_themselves_under_one_name_give_one_file_and_no_error
ok ok swapped::case_58_the_third_answer_is_one_shape_and_is_allowed_on_linux_only
ok ok swapped::case_59_the_line_of_the_system_names_the_mount_that_holds_the_folder
```

`preflight_layers`:

```text
ok ok bare_words::case_43_a_later_entry_of_the_path
ok ok bare_words::case_44_a_file_without_an_execute_permission_does_not_end_the_search
ok ok bare_words::case_45_a_folder_and_links_in_the_path
ok ok bare_words::case_46_one_execute_permission_for_anybody_is_enough
ok ok bare_words::case_47_an_entry_that_cannot_be_searched_is_passed_over
ok ok bare_words::case_48_entries_that_name_nothing_a_file_or_end_with_a_slash
ok ok bare_words::case_49_a_word_that_is_only_in_the_working_directory
ok ok bare_words::case_50_entries_that_are_empty_or_not_absolute_are_the_working_directory
ok ok bare_words::case_51_a_relative_entry_is_relative_to_the_folder_of_the_command
ok ok bare_words::case_52_the_hint_is_for_the_folder_of_each_command
ok ok bare_words::case_53_the_place_of_a_relative_entry_depends_on_the_folder
ok ok bare_words::case_54_a_command_that_names_the_secret_path_gets_no_lookup_of_a_bare_word
ok ok commands::case_10_a_workflow_without_a_notify_block_extends
ok ok commands::case_11_replace_with_no_command_of_its_own
ok ok commands::case_12_in_an_extended_list_the_commands_of_the_workflow_come_first
ok ok commands::case_13_a_default_command_is_looked_at_like_a_command_of_the_workflow
ok ok commands::case_8_the_commands_of_an_extended_workflow_and_their_keys
ok ok commands::case_9_in_the_mode_replace_the_default_commands_are_no_commands
ok ok general::case_100_the_check_changes_nothing_on_the_disk
ok ok general::case_97_no_workflow_value_makes_the_check_panic
ok ok general::case_98_a_root_that_is_not_absolute_is_a_value_like_any_other
ok ok general::case_99_a_folder_that_ends_with_a_slash_gets_no_second_one
ok ok names::case_14_every_name_that_the_space_does_not_have
ok ok names::case_15_only_the_names_that_are_missing
ok ok names::case_16_secret_names_that_cannot_be_read_give_one_finding
ok ok names::case_17_the_error_is_not_reported_when_no_command_names_a_secret
ok ok names::case_18_the_message_is_the_chain_of_the_error
ok ok names::case_19_a_default_command_counts_unless_the_mode_is_replace
ok ok names::case_20_every_entry_of_secrets_gives_a_finding
ok ok names::case_21_no_value_of_a_variable_and_no_member_of_a_pool_changes_an_answer
ok ok order::case_113_a_message_that_ends_with_a_value_ends_as_the_value_ends
ok ok order::case_114_the_cut_removes_the_end_of_a_path_and_never_the_reason
ok ok order::case_115_a_format_character_that_reorders_text_is_replaced_in_a_path
ok ok order::case_116_a_cut_answer_keeps_every_command
ok ok order::case_81_the_order_of_the_findings_of_one_command
ok ok order::case_82_one_hundred_findings_are_not_cut
ok ok order::case_83_one_finding_more_is_cut_and_says_so_first
ok ok order::case_84_the_general_findings_stand_before_the_cut
ok ok order::case_85_more_general_findings_than_the_bound
ok ok order::case_86_a_message_is_cut_to_303_characters
ok ok order::case_87_no_control_character_reaches_a_message
ok ok order::case_88_every_answer_keeps_the_rules_of_a_message
ok ok order::case_89_the_same_check_gives_the_same_answer
ok ok passing::case_5_the_base_workflow_passes
ok ok passing::case_6_a_workflow_that_uses_everything_passes
ok ok passing::case_7_the_example_of_the_specification
ok ok probe::case_65_the_program_of_a_probe_is_checked_like_that_of_run
ok ok probe::case_66_the_first_word_of_a_probe
ok ok probe::case_67_nothing_of_a_workflow_is_ever_run
ok ok probe::case_68_what_depends_on_a_folder_that_is_not_there_is_not_looked_at
ok ok program_words::case_37_the_first_word_is_the_program
ok ok program_words::case_38_plain_words_that_are_no_shell_words
ok ok program_words::case_39_texts_whose_first_word_does_not_stand_alone
ok ok program_words::case_40_words_that_are_no_program_and_characters_that_are_not_plain
ok ok program_words::case_41_the_shell_words_are_never_looked_up
ok ok program_words::case_42_a_shell_word_is_the_whole_word_only
ok ok report::case_90_a_file_that_passes_both_layers
ok ok report::case_91_a_file_that_fails_layer_2
ok ok report::case_92_a_file_that_fails_layer_1_is_not_held_against_the_environment
ok ok report::case_93_bytes_that_do_not_read
ok ok report::case_94_layer_2_runs_only_when_layer_1_found_nothing
ok ok report::case_95_the_report_never_has_the_probe_layer
ok ok report::case_96_the_refusal_stays_under_the_bound_of_an_api_message
ok ok result_check::case_69_a_schema_that_is_a_regular_file
ok ok result_check::case_70_a_schema_that_is_not_there
ok ok result_check::case_71_a_schema_that_is_a_folder
ok ok result_check::case_72_a_schema_below_a_regular_file_cannot_be_looked_at
ok ok result_check::case_73_an_empty_path
ok ok result_check::case_74_an_absolute_path
ok ok result_check::case_75_a_parent_component_is_a_whole_part_of_the_path
ok ok result_check::case_76_a_control_character_is_judged_before_the_other_rules
ok ok result_check::case_77_the_path_is_quoted_and_cut_and_a_refused_schema_is_not_looked_for
ok ok result_check::case_78_the_mode_of_a_schema_and_the_result_file_are_not_looked_at
ok ok result_check::case_79_links_are_followed
ok ok result_check::case_80_a_named_pipe_is_not_a_regular_file_and_is_not_opened
ok ok slash_words::case_55_a_file_with_an_execute_permission_under_the_working_directory
ok ok slash_words::case_56_nothing_is_at_the_candidate
ok ok slash_words::case_57_a_file_without_an_execute_permission
ok ok slash_words::case_58_a_folder_is_not_a_regular_file
ok ok slash_words::case_59_a_path_below_a_regular_file_cannot_be_looked_at
ok ok slash_words::case_60_a_word_that_starts_with_a_slash_is_looked_at_as_it_is_written
ok ok slash_words::case_61_links_are_followed
ok ok slash_words::case_62_a_named_pipe_is_not_a_regular_file_and_is_not_opened
ok ok slash_words::case_63_without_a_working_directory_the_first_apps_root_that_exists
ok ok slash_words::case_64_a_folder_that_cannot_be_searched
ok ok surface::case_117_a_closure_on_another_thread_answers_as_a_call_in_place
ok ok surface::case_1_the_public_items_are_at_the_crate_root
ok ok surface::case_2_the_types_and_the_signatures_are_those_of_the_specification
ok ok surface::case_3_of_takes_the_environment_of_a_space_from_the_configuration
ok ok surface::case_4_passed_is_true_exactly_when_there_is_no_finding
ok ok workdirs::case_22_no_working_directory_is_the_first_apps_root_that_exists
ok ok workdirs::case_23_a_folder_of_the_first_apps_root
ok ok workdirs::case_24_a_folder_of_the_second_apps_root
ok ok workdirs::case_25_a_folder_of_no_apps_root
ok ok workdirs::case_26_a_folder_of_the_source
ok ok workdirs::case_27_a_folder_that_the_source_does_not_have
ok ok workdirs::case_28_a_dot_is_the_source_root
ok ok workdirs::case_29_an_absolute_path_is_refused
ok ok workdirs::case_30_what_resolve_workdir_refuses_is_a_finding
ok ok workdirs::case_31_a_folder_that_cannot_be_entered
ok ok workdirs::case_32_a_source_path_without_a_source_root
ok ok workdirs::case_33_no_apps_root
ok ok workdirs::case_34_no_apps_root_that_exists
ok ok workdirs::case_35_a_link_is_followed_and_not_resolved_in_the_text
ok ok workdirs::case_36_the_answer_is_the_answer_of_resolve_workdir
```

`skeleton`:

```text
ok ok binary::case_01_help_names_daemon_and_run_and_hides_the_wrapper
ok ok binary::case_02_version_prints_the_name_and_the_version_of_the_workspace
ok ok binary::case_03_no_command_is_a_wrong_usage
ok ok binary::case_04_wrong_commands_and_wrong_numbers_of_arguments_are_wrong_usages
ok ok binary::case_05_a_name_that_is_refused_is_a_wrong_usage_that_shows_the_value
ok ok binary::case_06_the_usage_is_checked_before_the_clock
ok ok binary::case_07_a_clock_that_cannot_be_created_fails_the_command_with_one_line
ok ok binary::case_08_a_daemon_whose_clock_cannot_be_created_exits_and_creates_nothing
ok ok binary::case_09_run_without_a_daemon_fails_with_one_line_that_names_the_socket
ok ok daemon::case_10_a_daemon_that_has_answered_has_done_its_start
ok ok daemon::case_11_the_termination_signal_stops_the_daemon_cleanly
ok ok daemon::case_29_an_error_of_the_daemon_fails_the_command_with_one_line
ok ok daemon::case_30_a_second_daemon_on_the_same_socket_fails_and_the_first_keeps_serving
ok ok daemon::case_31_runs_take_their_ids_and_their_times_from_the_clock
ok ok daemon::case_32_the_daemon_changes_nothing_in_the_spaces_root_and_in_the_apps_root
ok ok daemon::case_42_bytes_that_are_not_http_leave_the_daemon_serving
ok ok harness::case_33_dropping_a_daemon_ends_its_process_and_waits_for_it
ok ok harness::case_34_a_test_that_panics_leaves_no_daemon_running
ok ok harness::case_35_the_test_clock_is_a_file_that_is_replaced
ok ok harness::case_36_wait_for_returns_the_first_value_of_the_probe
ok ok harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment
ok ok harness::case_38_state_documents_are_found_by_their_content_and_a_tree_lists_every_entry
ok ok harness::case_39_the_executable_is_built_once_and_runs
ok ok harness::case_40_http_request_sends_one_request_and_reads_one_answer
ok ok harness::case_41_run_gives_the_code_and_keeps_the_two_outputs_apart
ok ok harness::case_43_an_answer_that_comes_before_the_request_is_read_is_still_one_whole_answer
ok ok protocol::case_20_run_start_is_answered_with_the_run_and_the_run_is_recorded_first
ok ok protocol::case_21_another_method_is_answered_405_with_the_allow_header
ok ok protocol::case_22_a_target_that_is_no_command_is_answered_404
ok ok protocol::case_23_a_body_that_is_no_request_is_answered_400_with_the_error_of_the_contracts
ok ok protocol::case_24_a_body_of_one_byte_more_than_the_limit_is_too_large_and_the_limit_itself_is_not
ok ok protocol::case_25_a_space_that_does_not_exist_is_answered_404
ok ok protocol::case_26_a_workflow_that_is_missing_or_not_valid_is_answered_404
ok ok protocol::case_27_a_parameter_that_the_workflow_does_not_have_is_answered_422
ok ok protocol::case_28_the_content_type_of_a_request_is_not_looked_at
ok ok run::case_12_run_prints_the_run_id_and_the_run_ends_in_success
ok ok run::case_13_the_context_of_the_run_says_what_it_was_started_with
ok ok run::case_14_the_step_ran_through_the_wrapper_and_left_its_state_and_its_result
ok ok run::case_15_a_step_gets_its_own_environment_and_nothing_of_the_daemon
ok ok run::case_16_a_step_is_not_in_the_process_group_of_the_daemon
ok ok run::case_17_the_parent_of_the_shell_of_a_step_is_the_wrapper
ok ok run::case_18_the_process_of_an_attempt_is_the_wrapper_process
ok ok run::case_19_a_step_that_exits_with_3_fails_its_run
```

`state_history`:

```text
ok ok active::case_24_active_only_lists_the_runs_of_the_scope_that_are_not_finished
ok ok active::case_25_active_only_over_spaces_is_paged_like_the_history
ok ok active::case_26_a_run_that_finished_leaves_the_active_list_and_stays_in_the_history
ok ok active::case_27_the_markers_are_listed_in_the_order_of_the_run_list
ok ok active::case_28_what_is_not_a_run_that_is_not_finished_is_reported_beside_the_page
ok ok active::case_29_a_page_reports_the_unlisted_of_its_range_and_every_page_the_same_foreign
ok ok active::case_30_the_history_mode_does_not_look_at_the_markers
ok ok active::case_31_a_marker_whose_run_is_not_reached_through_folders_is_unlisted
ok ok active::case_32_something_that_is_no_folder_at_active_fails_the_active_mode_alone
ok ok active::case_33_more_markers_without_a_run_than_the_slack_cut_the_page
ok ok cut::case_55_more_leftover_folders_than_the_slack_cut_the_page
ok ok cut::case_56_a_page_is_cut_exactly_when_the_candidates_do_not_fit_the_window
ok ok cut::case_57_a_cut_page_can_hold_as_many_runs_as_the_limit
ok ok cut::case_58_a_window_that_holds_every_candidate_is_the_end_and_not_a_cut
ok ok cut::case_59_as_many_leftovers_as_the_slack_do_not_cut_the_page
ok ok cut::case_60_a_walk_over_cut_pages_gives_every_run_and_every_unlisted_address_once
ok ok foreign::case_44_what_is_no_run_folder_in_the_folder_of_a_workflow_is_counted_and_never_opened
ok ok foreign::case_45_every_page_reports_the_same_foreign_entries
ok ok foreign::case_46_what_is_no_workflow_folder_in_the_folder_of_a_space_is_counted
ok ok foreign::case_47_a_link_or_a_file_at_the_folder_of_the_workflow_gives_no_runs
ok ok foreign::case_48_a_link_at_the_folder_of_a_space_gives_no_runs
ok ok foreign::case_49_something_that_is_no_folder_at_runs_fails_the_history_mode
ok ok foreign::case_50_a_data_root_that_is_a_plain_file_is_a_refusal_of_the_storage
ok ok foreign::case_51_the_data_root_itself_may_be_reached_through_a_link
ok ok foreign::case_52_a_name_that_starts_with_a_dot_is_passed_over_in_every_folder
ok ok interface::case_01_the_names_of_section_5_are_exported_with_their_members_and_variants
ok ok interface::case_02_a_shared_store_is_used_through_generics_on_the_local_runtime
ok ok interface::case_02_the_interface_is_used_through_generics
ok ok interface::case_03_a_data_root_that_does_not_exist_gives_the_empty_page_and_is_not_created
ok ok interface::case_04_a_listing_changes_nothing
ok ok interface::case_05_the_store_keeps_nothing_of_the_history
ok ok interface::case_06_a_listing_touches_only_the_folders_of_its_mode
ok ok interface::case_07_of_a_run_only_its_two_documents_are_read_and_no_marker_is_opened
ok ok messages::case_80_the_errors_have_the_messages_and_the_sources_of_section_5_3
ok ok paging::case_09_a_page_holds_the_newest_runs_and_names_the_last_one_as_next
ok ok paging::case_10_after_continues_behind_the_address_and_the_last_page_has_no_next
ok ok paging::case_11_next_is_present_exactly_when_a_run_follows_the_page
ok ok paging::case_12_the_limit_0_is_taken_as_1
ok ok paging::case_13_after_need_not_name_a_run
ok ok paging::case_14_after_is_compared_by_the_list_order_alone
ok ok paging::case_15_a_walk_gives_every_run_once_in_order_whatever_the_limit
ok ok paging::case_16_the_largest_page_holds_500_runs_whatever_the_limit_above_it
ok ok spaces::case_17_a_set_of_spaces_is_listed_in_the_order_of_the_run_list
ok ok spaces::case_18_a_walk_over_a_set_of_spaces_gives_every_run_once
ok ok spaces::case_19_the_scope_decides_whose_runs_are_listed
ok ok spaces::case_20_the_empty_set_of_spaces_gives_the_empty_page_whatever_is_at_the_data_root
ok ok spaces::case_21_the_runs_of_a_workflow_that_was_never_accepted_are_listed
ok ok summary::case_22_the_history_lists_a_run_of_every_status_with_its_summary
ok ok summary::case_23_the_summary_says_that_a_cancel_was_requested
ok ok thread::case_76_the_page_does_not_depend_on_whether_the_call_is_made_on_a_runtime
ok ok thread::case_77_a_future_that_is_dropped_changes_nothing_and_harms_no_later_call
ok ok thread::case_78_a_pass_that_did_not_finish_is_the_error_worker
ok ok unlisted::case_34_every_run_that_cannot_be_listed_is_reported_with_its_reason
ok ok unlisted::case_35_an_unlisted_run_does_not_count_toward_the_limit
ok ok unlisted::case_36_a_reason_has_the_message_of_section_5_3
ok ok unlisted::case_37_the_first_reason_found_is_the_one_reported
ok ok unlisted::case_38_a_page_reports_only_the_unlisted_runs_of_its_range
ok ok unlisted::case_39_next_promises_a_run_that_can_be_listed
ok ok unlisted::case_40_a_run_folder_without_a_run_state_is_reported_whatever_else_it_holds
ok ok writers::case_61_a_run_that_is_created_during_a_walk_is_not_in_its_later_pages
ok ok writers::case_62_a_run_that_is_removed_during_a_walk_is_not_in_its_later_pages
ok ok writers::case_65_the_marker_of_a_finished_run_is_passed_over_and_stays
```

`state_logs`:

```text
ok ok attempt::case_02_the_log_of_the_one_attempt_is_read_to_its_end
ok ok attempt::case_03_an_attempt_that_has_ended_is_said_to_have_ended
ok ok attempt::case_04_the_last_attempt_is_read_unless_the_request_names_one
ok ok attempt::case_05_an_attempt_that_the_step_does_not_have_is_refused_whatever_lies_at_its_path
ok ok attempt::case_06_a_step_without_attempts_has_no_log
ok ok attempt::case_07_a_command_without_a_state_is_refused_with_the_place_of_the_state
ok ok attempt::case_08_a_step_state_that_cannot_be_read_fails_the_call_as_it_fails_step_state
ok ok attempt::case_09_of_two_attempts_with_one_number_the_last_one_is_read
ok ok attempt::case_10_a_position_without_an_attempt_is_one_of_the_last_attempt
ok ok attempt::case_11_the_log_of_a_hook_is_read_by_its_key
ok ok attempt::case_12_the_space_of_the_request_decides_which_log_is_read
ok ok attempt::case_13_a_step_that_reuses_an_earlier_run_has_no_log_in_its_run
ok ok attempt::case_14_the_log_of_a_finished_run_is_read_without_its_marker
ok ok damaged::case_53_a_damaged_line_is_passed_over_counted_and_keeps_its_place
ok ok damaged::case_54_with_a_search_a_line_that_does_not_hold_the_text_is_not_counted
ok ok damaged::case_55_every_kind_of_damaged_line_and_an_entry_as_it_is_in_the_file
ok ok damaged::case_56_the_longest_entry_and_a_line_that_is_one_byte_too_long
ok ok damaged::case_57_a_log_of_damaged_lines_alone
ok ok file::case_15_a_log_that_is_not_there_yet_is_the_empty_log_while_the_attempt_runs
ok ok file::case_16_the_empty_log_has_the_one_position_0
ok ok file::case_17_the_log_of_an_attempt_that_has_ended_is_missed
ok ok file::case_18_the_file_under_which_the_wrapper_writes_a_log_is_never_looked_at
ok ok file::case_19_a_file_without_its_whole_header_is_the_empty_log
ok ok file::case_20_a_file_that_holds_its_header_alone_is_a_log_without_entries
ok ok file::case_21_a_header_and_a_fragment_are_a_log_without_entries
ok ok file::case_22_a_file_that_does_not_begin_with_the_header_is_no_log
ok ok file::case_23_a_log_of_a_newer_format_is_refused_with_the_version_that_was_found
ok ok file::case_24_a_note_that_is_not_where_the_header_names_it_fails_the_call
ok ok file::case_25_a_note_at_the_position_0_is_read_as_every_note
ok ok file::case_26_a_folder_or_a_link_at_the_place_of_the_log_is_no_file
ok ok file::case_26_d_a_named_pipe_at_the_place_of_the_log_is_refused_without_being_opened
ok ok file::case_27_a_link_at_a_folder_on_the_way_to_the_log_is_followed
ok ok forward::case_35_the_entries_from_a_position_on_up_to_the_limit_or_the_end
ok ok forward::case_36_the_limit_of_bytes_ends_an_answer_before_the_entry_that_does_not_fit
ok ok forward::case_37_a_position_that_is_no_position_of_the_log_is_refused
ok ok forward::case_38_a_position_in_a_log_with_a_note
ok ok forward::case_39_a_position_in_a_log_whose_note_grew
ok ok forward::case_40_a_walk_gives_every_entry_once_and_in_order
ok ok forward::case_41_a_log_is_followed_while_it_grows
ok ok forward::case_42_the_next_of_a_tail_is_a_position_to_follow_from
ok ok forward::case_43_a_position_taken_before_a_drop_of_the_middle_gives_the_note
ok ok forward::case_44_a_position_after_the_dropped_middle_gives_no_note
ok ok forward::case_45_a_follower_over_two_drops_of_the_middle
ok ok general::case_63_no_read_changes_anything_below_the_data_root
ok ok general::case_64_two_calls_with_equal_requests_give_equal_results
ok ok general::case_65_the_result_does_not_depend_on_whether_the_call_is_made_on_a_runtime
ok ok general::case_66_the_messages_of_the_errors_are_those_of_section_5_3
ok ok interface::case_01_the_names_of_section_5_are_exported_with_their_members_and_variants
ok ok scan::case_58_the_tail_of_a_log_above_the_bound_is_its_last_entries
ok ok scan::case_59_a_search_from_the_start_is_cut_at_the_bound_and_goes_on_from_next
ok ok scan::case_60_a_search_from_the_end_is_cut_when_the_scan_runs_out_before_the_start
ok ok scan::case_61_a_read_forwards_is_cut_only_when_the_scan_ends_before_the_file
ok ok scan::case_62_the_bound_without_a_line_feed
ok ok search::case_46_the_search_is_for_the_bytes_of_the_text_inside_the_text_of_one_entry
ok ok search::case_47_lines_that_do_not_hold_the_text_count_against_no_limit
ok ok search::case_48_the_note_is_offered_whenever_a_search_passes_it
ok ok search::case_49_a_search_over_many_lines_ends_at_the_limit_of_entries
ok ok search::case_50_no_form_of_a_character_is_made_equal_to_another
ok ok search::case_51_the_store_returns_and_searches_the_text_as_the_wrapper_masked_it
ok ok search::case_52_no_error_holds_the_search_text
ok ok tail::case_28_the_limit_of_entries_takes_the_last_entries
ok ok tail::case_29_the_limit_of_bytes_takes_the_last_entries_that_fit
ok ok tail::case_30_the_note_is_an_entry_of_the_tail_with_the_position_that_the_header_names
ok ok tail::case_31_the_entries_after_a_note_carry_the_positions_of_the_whole_log
ok ok tail::case_32_the_fragment_is_in_no_answer_and_moves_no_position
ok ok tail::case_33_the_default_and_the_largest_limits_of_a_tail
ok ok tail::case_34_the_longest_entries_against_the_limit_of_bytes
```

`state_prune`:

```text
ok ok interface::case_01_the_names_of_section_5_are_exported_from_the_crate_root
ok ok interface::case_02_the_interface_is_used_through_a_generic_bound_and_in_a_local_task
ok ok interface::case_03_without_a_data_root_every_method_answers_that_nothing_is_there
ok ok interface::case_04_the_three_reading_methods_change_nothing
ok ok interface::case_05_a_second_store_value_gives_the_same_answers_and_nothing_is_kept_between_calls
ok ok logs::case_40_the_logs_and_the_temporary_logs_of_every_step_folder_are_removed_and_nothing_else
ok ok logs::case_41_a_run_without_its_logs_is_read_as_before_and_its_log_is_missing
ok ok logs::case_42_the_logs_of_a_run_that_is_not_finished_are_kept
ok ok logs::case_43_only_a_regular_file_with_a_log_name_is_removed
ok ok logs::case_44_a_a_link_at_steps_blocks_the_removal_and_is_not_gone_through
ok ok logs::case_44_b_a_regular_file_at_steps_blocks_the_removal
ok ok logs::case_44_c_a_run_without_steps_has_no_logs
ok ok logs::case_45_an_entry_of_steps_that_is_no_step_folder_is_passed_over_with_everything_in_it
ok ok oldest::case_06_a_page_holds_the_oldest_runs_and_names_its_last_run_when_one_follows
ok ok oldest::case_07_the_limit_0_is_taken_as_1
ok ok oldest::case_08_one_answer_holds_at_most_1000_runs
ok ok oldest::case_09_the_order_is_by_run_id_then_space_then_workflow
ok ok oldest::case_10_after_is_compared_by_the_order_alone_and_need_not_name_a_run
ok ok oldest::case_11_a_walk_gives_every_run_exactly_once_whatever_the_limit_is
ok ok oldest::case_12_a_run_folder_is_listed_whatever_it_holds
ok ok oldest::case_13_nothing_outside_runs_is_looked_at
ok ok oldest::case_14_what_is_not_of_the_layout_is_counted_and_never_gone_through
ok ok oldest::case_15_a_link_at_runs_is_not_a_folder_and_is_not_gone_through
ok ok oldest::case_15_a_regular_file_at_runs_is_not_a_folder
ok ok oldest::case_16_removing_runs_of_an_earlier_page_does_not_disturb_the_later_pages
ok ok removing::case_25_a_finished_run_is_removed_with_its_weight_whatever_the_time_is
ok ok removing::case_26_every_reader_answers_that_nothing_is_there_for_a_removed_run
ok ok removing::case_27_a_run_with_a_marker_is_kept_whatever_its_run_state_says
ok ok removing::case_28_a_run_that_is_not_finished_is_kept_however_old_it_is
ok ok removing::case_29_a_leftover_is_removed_only_when_its_run_id_is_old
ok ok removing::case_30_a_damaged_run_is_removed_only_when_its_run_id_is_old
ok ok removing::case_31_a_blocked_run_is_kept_however_old_it_is
ok ok removing::case_32_a_nothing_is_removed_through_a_link_at_runs
ok ok removing::case_32_b_nothing_is_removed_through_a_link_at_the_space_folder
ok ok removing::case_32_c_nothing_is_removed_through_a_link_at_the_workflow_folder
ok ok removing::case_32_d_nothing_is_removed_through_a_link_at_the_run_folder
ok ok removing::case_32_e_a_regular_file_at_the_run_folder_is_not_removed
ok ok removing::case_33_a_link_inside_a_removed_run_folder_is_removed_as_a_link
ok ok removing::case_34_a_run_without_a_folder_is_kept_as_absent_and_no_folder_is_made
ok ok removing::case_35_what_lies_at_the_parked_name_is_left_to_the_rename
ok ok removing::case_36_a_folder_that_cannot_be_written_leaves_the_parked_folder_for_a_later_sweep
ok ok removing::case_37_the_folders_above_a_removed_run_stay_also_when_they_are_empty
ok ok removing::case_38_everything_in_the_run_folder_goes_with_it_whatever_its_name_is
ok ok removing::case_39_the_size_after_a_removal_is_the_size_before_minus_what_was_freed
ok ok size::case_52_the_size_is_the_weight_of_everything_below_runs_and_of_nothing_else
ok ok size::case_53_a_link_at_runs_is_not_a_folder_and_is_not_gone_through
ok ok size::case_53_a_regular_file_at_runs_is_not_a_folder
ok ok size::case_54_runs_itself_is_not_counted_and_an_empty_folder_weighs_one_entry
ok ok size::case_55_the_answers_do_not_depend_on_whether_a_call_is_made_on_a_runtime
ok ok size::case_85_the_space_on_disk_is_the_blocks_that_the_system_reports
ok ok standing::case_17_the_eight_standings
ok ok standing::case_18_a_run_without_a_folder_is_absent
ok ok standing::case_19_anything_at_the_place_of_the_marker_makes_the_run_marked
ok ok standing::case_20_the_status_and_the_times_of_a_run_state_are_answered_as_they_are_written
ok ok standing::case_21_a_run_state_that_is_not_valid_makes_the_run_damaged
ok ok standing::case_22_a_a_link_at_runs_blocks_the_run
ok ok standing::case_22_b_a_link_at_the_space_folder_blocks_the_run
ok ok standing::case_22_c_a_link_at_the_workflow_folder_blocks_the_run
ok ok standing::case_22_d_a_link_at_the_run_folder_blocks_the_run
ok ok standing::case_22_e_a_regular_file_at_the_run_folder_blocks_the_run
ok ok standing::case_23_a_a_regular_file_at_active_blocks_the_run
ok ok standing::case_23_b_a_link_at_active_blocks_the_run_and_is_not_gone_through
ok ok standing::case_24_a_link_at_the_place_of_the_run_state_blocks_the_run
ok ok standing::case_86_a_run_state_of_another_space_or_workflow_blocks_the_run
ok ok sweeping::case_46_a_sweep_removes_every_parked_folder_and_the_old_temporary_files_of_markers
ok ok sweeping::case_47_a_temporary_file_of_a_marker_is_removed_only_when_its_run_id_is_old
ok ok sweeping::case_48_nothing_else_in_active_is_removed
ok ok sweeping::case_49_nothing_with_a_parked_name_is_removed_unless_it_is_a_folder_in_a_workflow_folder
ok ok sweeping::case_50_a_a_sweep_works_in_runs_and_in_active
ok ok sweeping::case_50_b_a_sweep_works_in_runs_when_nothing_is_at_active
ok ok sweeping::case_50_c_a_regular_file_at_runs_ends_the_sweep_before_anything_is_removed
ok ok sweeping::case_50_d_a_regular_file_at_active_ends_the_sweep_before_anything_is_removed
ok ok sweeping::case_51_a_link_inside_a_parked_folder_is_removed_as_a_link
```

`state_runs`:

```text
ok ok active::case_69_no_active_folder_and_an_empty_one_give_an_empty_list
ok ok active::case_70_the_active_runs_come_in_the_order_of_the_run_list
ok ok active::case_71_only_a_regular_file_with_the_name_of_a_marker_counts
ok ok active::case_72_the_content_of_a_marker_is_not_read
ok ok active::case_73_the_list_is_the_names_in_the_active_folder_and_nothing_below_runs_is_looked_at
ok ok active::case_74_a_file_in_place_of_the_active_folder_fails_the_list
ok ok active::case_75_a_finished_run_is_no_longer_listed
ok ok creating::case_14_a_new_run_is_the_tree_of_section_6_with_its_marker_and_is_owned
ok ok creating::case_15_the_frozen_reader_of_the_harness_finds_the_documents_of_a_new_run
ok ok creating::case_16_a_run_without_steps_has_an_empty_steps_folder
ok ok creating::case_17_the_step_states_are_listed_in_the_order_of_the_step_keys
ok ok creating::case_18_a_finished_status_is_refused_and_every_other_status_is_accepted
ok ok creating::case_19_a_context_of_another_run_is_refused
ok ok creating::case_20_a_step_state_of_another_run_and_a_second_state_of_a_step_are_refused
ok ok creating::case_21_workflow_bytes_with_another_hash_than_the_context_names_are_refused
ok ok creating::case_22_a_document_of_another_format_is_refused_with_the_first_one_in_the_order_of_n3
ok ok creating::case_23_the_values_are_checked_in_the_order_of_n2_and_n3
ok ok creating::case_24_a_refused_new_run_changes_nothing_and_leaves_the_id_free
ok ok creating::case_25_an_id_is_taken_for_the_store_that_created_the_run_and_for_a_new_store
ok ok creating::case_26_a_file_with_the_name_of_the_run_folder_takes_the_id
ok ok creating::case_27_an_id_is_taken_only_within_its_workflow
ok ok creating::case_28_the_workflow_bytes_are_kept_exactly_whatever_they_are
ok ok creating::case_29_a_file_in_place_of_the_runs_folder_fails_the_creation_and_changes_nothing
ok ok creating::case_30_a_file_in_place_of_the_active_folder_fails_before_the_id_is_taken
ok ok creating::case_31_a_marker_that_cannot_be_written_leaves_an_empty_run_folder_and_no_run
ok ok data_root::case_09_a_root_that_is_not_absolute_is_refused_with_the_text_as_given
ok ok data_root::case_10_the_root_loses_the_slashes_at_its_end_and_nothing_else
ok ok data_root::case_11_a_store_over_a_root_that_does_not_exist_reads_nothing_and_creates_nothing
ok ok places::case_12_the_places_are_the_paths_of_section_6_and_cost_no_input_or_output
ok ok places::case_13_the_places_of_a_created_run_hold_what_the_store_writes_and_nothing_more
ok ok reading::case_51_what_does_not_exist_reads_as_none_and_an_empty_list
ok ok reading::case_52_every_store_over_the_root_reads_every_run_finished_or_not
ok ok reading::case_53_a_run_state_that_cannot_be_used_is_an_error_and_never_none
ok ok reading::case_54_a_context_a_step_state_and_a_step_result_that_cannot_be_used_are_errors
ok ok reading::case_55_a_run_state_that_names_another_run_is_misplaced
ok ok reading::case_56_a_run_context_that_names_another_run_is_misplaced
ok ok reading::case_57_a_step_state_of_another_step_or_of_another_run_is_misplaced
ok ok reading::case_58_a_step_result_of_another_attempt_step_or_run_is_misplaced
ok ok reading::case_59_a_folder_in_place_of_a_document_is_a_failure_of_the_storage
ok ok reading::case_60_a_file_above_the_documents_is_a_failure_of_the_storage_and_never_none
ok ok reading::case_61_every_read_returns_what_the_file_holds_at_that_moment
ok ok reading::case_62_the_workflow_copy_is_checked_against_the_hash_of_the_context
ok ok reading::case_63_the_copy_is_that_of_the_run_the_context_names_with_the_hash_it_names
ok ok reading::case_64_only_folders_named_by_a_step_key_that_hold_a_state_are_listed
ok ok reading::case_65_the_first_step_state_that_cannot_be_read_ends_the_list
ok ok reading::case_66_a_step_result_is_read_from_the_file_of_its_attempt_alone
ok ok reading::case_67_the_smallest_and_the_largest_attempt_number_read_as_none
ok ok reading::case_68_a_temporary_file_of_an_interrupted_write_is_not_read_and_is_replaced
ok ok run_state::case_34_a_state_that_is_not_finished_replaces_run_json_and_keeps_the_marker
ok ok run_state::case_35_a_store_that_does_not_own_the_run_does_not_write_it_and_reads_it
ok ok run_state::case_36_a_run_that_never_existed_is_not_owned_and_nothing_is_created
ok ok run_state::case_37_a_state_of_another_format_is_refused_after_the_check_of_the_ownership
ok ok run_state::case_38_a_finished_state_ends_the_run_removes_its_marker_and_the_run_stays_readable
ok ok run_state::case_39_a_marker_that_is_already_gone_does_not_fail_the_finished_state
ok ok run_state::case_40_a_marker_that_cannot_be_removed_keeps_the_run_owned_until_the_call_is_repeated
ok ok run_state::case_41_no_write_creates_a_run_folder_that_is_gone
ok ok run_state::case_42_a_folder_in_place_of_run_json_fails_the_write_and_stays
ok ok skeleton::case_01_every_name_of_section_5_is_imported_from_the_crate_root
ok ok skeleton::case_02_the_types_have_the_bounds_and_the_public_fields_of_section_5
ok ok skeleton::case_03_every_error_prints_the_text_of_section_5_4_and_keeps_its_cause
ok ok skeleton::case_04_a_shared_store_is_used_through_generics_on_the_local_runtime
ok ok skeleton::case_05_every_future_of_the_file_store_is_ready_at_its_first_poll
ok ok step_state::case_43_a_step_state_replaces_state_json_and_nothing_else
ok ok step_state::case_44_a_key_without_a_state_gets_its_folder_and_its_state
ok ok step_state::case_45_a_step_state_of_another_run_is_refused_before_the_ownership_is_checked
ok ok step_state::case_46_a_step_state_is_written_only_by_the_store_that_owns_the_run
ok ok step_state::case_47_a_step_state_of_another_format_is_refused
ok ok step_state::case_48_the_steps_folder_is_made_again_when_it_is_missing
ok ok step_state::case_49_what_stands_in_the_way_of_a_step_state_fails_the_write_and_the_read
ok ok taking::case_77_a_run_is_owned_by_its_creator_and_taken_once_by_a_new_store
ok ok taking::case_78_a_finished_run_and_a_run_that_never_existed_are_not_active
ok ok taking::case_79_a_marker_whose_run_has_no_run_json_is_a_leftover_and_is_removed
ok ok taking::case_80_a_marker_without_a_run_folder_is_a_leftover_and_nothing_is_created
ok ok taking::case_81_a_finished_state_with_a_marker_is_taken_and_ended_by_writing_the_state_again
ok ok taking::case_82_a_run_with_a_damaged_run_state_is_taken_and_a_write_repairs_it
ok ok taking::case_83_a_path_that_cannot_be_looked_at_fails_the_take_and_nothing_is_owned
```

`state_workflows`:

```text
ok ok accepting::case_10_a_new_version_replaces_the_record_and_removes_the_older_copy
ok ok accepting::case_11_the_same_file_from_the_same_source_writes_nothing
ok ok accepting::case_12_the_same_file_from_another_clone_changes_the_source_root_alone
ok ok accepting::case_13_the_same_file_without_a_source_root_takes_the_root_away
ok ok accepting::case_14_a_record_follows_its_file_and_an_apply_leaves_the_file_of_the_record_alone
ok ok accepting::case_15_only_the_accepted_hash_counts_and_an_earlier_text_is_a_new_version
ok ok accepting::case_16_a_base_version_is_compared_with_the_accepted_version_before_anything_else
ok ok accepting::case_17_every_base_version_conflicts_for_a_workflow_that_does_not_exist
ok ok accepting::case_18_every_workflow_has_its_own_record_copy_and_audit_records
ok ok accepting::case_19_the_text_the_times_and_the_source_are_stored_as_given
ok ok accepting::case_20_a_tombstone_of_the_greatest_version_leaves_no_next_one
ok ok accepting::case_20_the_greatest_version_has_no_next_one_and_still_follows_its_source
ok ok accepting::case_21_a_full_audit_trail_refuses_every_change_that_needs_a_record
ok ok accepting::case_21_a_full_audit_trail_refuses_the_first_accept_before_anything_is_written
ok ok accepting::case_22_a_record_that_cannot_be_used_refuses_a_base_version_and_what_is_not_damaged_refuses_every_change
ok ok accepting::case_23_a_tombstone_of_a_newer_format_or_of_another_place_refuses_the_accept
ok ok accepting::case_23_an_accept_counts_past_a_damaged_tombstone_and_says_so
ok ok accepting::case_23_dm6_a_tombstone_that_the_system_refuses_to_read_refuses_the_accept
ok ok accepting::case_23_without_a_tombstone_the_count_starts_again
ok ok accepting::case_24_a_tombstone_is_not_read_while_the_workflow_exists
ok ok accepting::case_25_a_folder_in_place_of_the_copy_fails_the_read_and_the_accept
ok ok accepting::case_25_accepting_the_same_text_writes_a_missing_or_a_cut_copy_anew
ok ok accepting::case_26_a_plain_file_in_place_of_the_folder_of_the_workflow_fails_every_call_for_it
ok ok accepting::case_26_a_plain_file_in_place_of_the_folder_workflows_fails_every_call
ok ok accepting::case_27a_a_folder_in_place_of_the_new_copy_fails_the_accept_before_its_audit_record
ok ok accepting::case_27b_a_plain_file_in_place_of_the_audit_folder_fails_every_change_before_it_writes
ok ok accepting::case_27c_a_folder_in_place_of_the_tombstone_fails_the_removal
ok ok accepting::case_27d_a_folder_with_the_name_of_an_audit_record_counts_for_the_next_number
ok ok accepting::case_28_a_cleanup_removes_regular_files_with_a_copy_name_and_nothing_else
ok ok audit::case_52_one_audit_record_for_every_write_and_every_removal_of_the_record_and_for_nothing_else
ok ok audit::case_53_the_next_number_follows_the_greatest_record_name_and_other_names_are_ignored
ok ok audit::case_54_a_record_that_cannot_be_used_is_returned_beside_the_others_and_hides_none
ok ok audit::case_55a_a_missing_audit_folder_is_an_empty_trail_and_the_next_accept_starts_it_again
ok ok audit::case_55b_a_plain_file_in_place_of_the_audit_folder_fails_the_trail
ok ok crash::case_56_a_temporary_file_of_an_interrupted_write_is_ignored_and_replaced_by_the_next_write
ok ok crash::case_57a_a_copy_without_a_record_is_no_workflow_and_the_first_accept_writes_over_it
ok ok crash::case_57b_the_same_call_after_a_death_takes_the_same_version_and_the_next_audit_number
ok ok crash::case_58_an_older_copy_that_a_cleanup_left_is_removed_by_the_next_new_version
ok ok crash::case_59a_a_tombstone_beside_a_record_that_can_be_read_is_not_read
ok ok crash::case_59b_a_copy_that_a_removal_left_is_removed_when_the_name_returns
ok ok crash::case_75_when_the_write_of_the_record_fails_its_audit_record_is_removed_again
ok ok crash::case_76a_when_the_write_of_the_audit_record_fails_the_accept_leaves_the_workflow_as_it_was
ok ok crash::case_76b_when_the_write_of_the_audit_record_fails_the_removal_leaves_the_workflow_as_it_was
ok ok crash::case_77_a_link_that_leads_nowhere_at_the_path_of_the_record
ok ok damaged::case_68_an_accept_without_a_base_version_replaces_a_document_of_another_kind
ok ok damaged::case_68_an_accept_without_a_base_version_replaces_a_record_of_no_bytes
ok ok damaged::case_68_an_accept_without_a_base_version_replaces_a_record_that_was_cut_short
ok ok damaged::case_68_an_accept_without_a_base_version_replaces_a_record_without_members
ok ok damaged::case_69a_nothing_survives_and_the_count_starts_at_1
ok ok damaged::case_69b_the_copy_names_count_whatever_kind_of_entry_has_them
ok ok damaged::case_69c_the_audit_records_of_the_trail_count_and_what_cannot_be_used_gives_no_number
ok ok damaged::case_69d_a_tombstone_of_the_workflow_counts
ok ok damaged::case_69e_a_folder_in_place_of_the_tombstone_gives_no_number
ok ok damaged::case_69e_a_tombstone_of_a_newer_format_gives_no_number
ok ok damaged::case_69e_a_tombstone_of_another_workflow_gives_no_number
ok ok damaged::case_69e_a_tombstone_of_one_byte_gives_no_number
ok ok damaged::case_69f_a_copy_name_of_the_greatest_version_leaves_no_next_one
ok ok damaged::case_69g_a_listing_that_fails_fails_the_count_and_the_accept
ok ok damaged::case_70a_the_count_does_not_fall_back_over_a_damaged_record
ok ok damaged::case_70b_an_old_tombstone_beside_a_damaged_record_does_not_set_the_count_back
ok ok damaged::case_70c_a_copy_that_an_interrupted_accept_left_counts_and_its_number_is_left_out
ok ok damaged::case_71a_a_removal_removes_a_record_of_no_bytes_and_keeps_the_count_in_its_audit_record
ok ok damaged::case_71b_a_removal_removes_a_record_that_was_cut_short_and_keeps_its_bytes_as_the_tombstone
ok ok damaged::case_71c_a_removal_over_a_damaged_record_of_which_nothing_survives_names_the_version_0
ok ok interface::case_01_a_shared_store_of_both_interfaces_is_used_through_generics_on_the_local_runtime
ok ok interface::case_01_the_values_have_the_public_members_of_section_5_1
ok ok interface::case_02_every_future_of_the_file_store_is_ready_at_its_first_poll
ok ok interface::case_03_every_error_prints_the_text_of_section_5_3_and_keeps_its_cause
ok ok interface::case_04_nothing_is_read_from_and_nothing_is_created_in_a_data_root_that_does_not_exist
ok ok interface::case_05_the_store_works_the_same_when_runs_and_active_are_plain_files
ok ok interface::case_06_nothing_below_runs_or_active_is_touched_by_an_accept_or_a_removal
ok ok interface::case_07_a_second_store_over_the_same_root_reads_and_continues_what_the_first_wrote
ok ok interface::case_08_the_first_accept_writes_the_copy_the_audit_record_and_the_record
ok ok interface::case_09_the_record_and_the_audit_record_are_the_json_texts_of_example_e1
ok ok reading::case_41_the_copy_is_checked_against_the_record_at_every_read
ok ok reading::case_42_a_copy_with_the_hash_of_its_record_that_is_not_text_is_refused
ok ok reading::case_42_the_hash_of_a_copy_is_checked_before_its_text
ok ok reading::case_43_a_record_that_cannot_be_used_is_an_error_of_both_reads_and_its_workflow_is_listed
ok ok reading::case_44_the_names_of_a_space_are_its_folders_with_something_at_accepted_json
ok ok removing::case_36_a_removal_keeps_the_record_as_the_tombstone_and_leaves_the_small_documents
ok ok removing::case_36_rm2_the_tombstone_holds_the_bytes_of_the_record_in_whatever_spelling_they_had
ok ok removing::case_37_removing_a_workflow_that_does_not_exist_changes_nothing
ok ok removing::case_38_the_version_count_goes_on_when_the_name_returns
ok ok removing::case_39_the_version_of_a_removed_workflow_is_no_base_version
ok ok small_documents::case_45_a_write_replaces_the_whole_document_and_changes_only_its_file
ok ok small_documents::case_46_the_paused_state_is_the_json_text_of_example_e4
ok ok small_documents::case_47_a_write_for_a_workflow_that_does_not_exist_is_refused_and_creates_nothing
ok ok small_documents::case_48_a_document_that_cannot_be_written_is_refused_before_the_workflow_is_looked_for
ok ok small_documents::case_49_a_last_interval_that_cannot_be_used_is_an_error_of_its_own_read_alone
ok ok small_documents::case_49_a_paused_state_that_cannot_be_used_is_an_error_of_its_own_read_alone
ok ok small_documents::case_50_an_accept_leaves_the_paused_state_and_the_last_interval_alone
ok ok small_documents::case_51_a_workflow_with_a_damaged_record_exists_for_the_write_of_a_paused_state
ok ok small_documents::case_72_each_of_the_two_documents_is_removed_by_its_own_method_and_by_no_other
ok ok small_documents::case_73_the_two_documents_of_a_removed_workflow_can_be_removed_so_that_the_name_starts_afresh
ok ok small_documents::case_74_a_removal_that_the_system_refuses_is_an_error_and_changes_nothing
```

`workflow_cron`:

```text
ok ok dialect::case_001_every_text_of_section_6_1_is_an_expression_with_the_values_of_its_row
ok ok dialect::case_002_texts_that_name_the_same_values_are_equal_expressions
ok ok dialect::case_003_every_text_of_section_6_2_is_refused_with_the_error_of_its_row
ok ok dialect::case_004_the_errors_of_section_6_2_keep_the_rules_of_a_message
ok ok dialect::case_005_long_and_odd_texts_are_read_in_whole
ok ok dialect::case_006_errors_built_by_hand_keep_the_rules_of_a_message
ok ok dialect::case_007_the_five_fields_have_their_order_their_names_and_their_ranges
ok ok intervals::case_175_the_intervals_of_consecutive_fire_times_lie_end_to_start
ok ok intervals::case_176_three_named_times_in_one_gap_give_one_fire_time
ok ok points::case_100_point_pt1
ok ok points::case_101_point_pt2
ok ok points::case_102_point_pt3
ok ok points::case_103_point_pt4
ok ok points::case_104_point_pt5
ok ok points::case_105_point_pt6
ok ok points::case_106_point_pt7
ok ok points::case_107_point_pt8
ok ok points::case_108_point_pt9
ok ok points::case_109_point_pt10
ok ok points::case_110_point_pt11
ok ok points::case_111_point_pt12
ok ok points::case_112_point_pt13
ok ok points::case_113_point_pt14
ok ok points::case_114_point_pt15
ok ok points::case_115_point_pt16
ok ok points::case_116_point_pt17
ok ok points::case_117_point_pt18
ok ok points::case_118_point_pt19
ok ok points::case_119_point_pt20
ok ok points::case_120_point_pt21
ok ok points::case_121_point_pt22
ok ok points::case_122_point_pt23
ok ok points::case_123_point_pt24
ok ok points::case_124_point_pt25
ok ok points::case_125_point_pt26
ok ok points::case_126_point_pt27
ok ok points::case_127_point_pt28
ok ok points::case_128_point_pt29
ok ok points::case_129_point_pt30
ok ok points::case_130_point_pt31
ok ok points::case_131_point_pt32
ok ok points::case_132_point_pt33
ok ok points::case_133_point_pt34
ok ok points::case_134_point_pt35
ok ok points::case_135_point_pt36
ok ok points::case_136_point_pt37
ok ok points::case_137_point_pt38
ok ok points::case_138_point_pt39
ok ok points::case_139_point_pt40
ok ok points::case_140_point_pt41
ok ok points::case_141_point_pt42
ok ok points::case_142_point_pt43
ok ok points::case_143_point_pt44
ok ok points::case_144_point_pt45
ok ok points::case_145_point_pt46
ok ok points::case_146_point_pt47
ok ok points::case_147_point_pt48
ok ok points::case_148_point_pt49
ok ok points::case_149_point_pt50
ok ok points::case_150_point_pt51
ok ok points::case_151_point_pt52
ok ok points::case_152_point_pt53
ok ok points::case_153_point_pt54
ok ok points::case_154_point_pt55
ok ok points::case_155_point_pt56
ok ok points::case_156_point_pt57
ok ok points::case_157_point_pt58
ok ok points::case_158_point_pt59
ok ok points::case_159_point_pt60
ok ok points::case_160_point_pt61
ok ok points::case_161_point_pt62
ok ok points::case_162_point_pt63
ok ok points::case_163_point_pt64
ok ok points::case_164_point_pt65
ok ok points::case_165_point_pt66
ok ok points::case_166_point_pt67
ok ok points::case_167_point_pt68
ok ok points::case_168_point_pt69
ok ok points::case_169_point_pt70
ok ok points::case_170_point_pt71
ok ok points::case_171_point_pt72
ok ok points::case_172_point_pt73
ok ok points::case_173_point_pt74
ok ok points::case_174_point_pt75
ok ok timetables::case_013_the_types_implement_what_the_specification_names
ok ok timetables::case_014_the_end_of_the_range_is_the_start_of_the_year_4000
ok ok timetables::case_015_a_new_timetable_keeps_its_expression_and_its_zone
ok ok timetables::case_016_the_timetable_of_a_schedule_is_in_its_zone_or_in_the_default_zone
ok ok timetables::case_017_the_timetable_of_a_broken_schedule_is_its_first_fault
ok ok timetables::case_018_a_call_gives_the_same_result_every_time_and_on_a_clone
ok ok timetables::case_019_equal_expressions_have_equal_fire_times
ok ok timetables::case_020_the_three_functions_agree_between_two_fire_times
ok ok validation::case_177_doc_1_the_schedule_of_the_example_of_the_concept_has_no_fault
ok ok validation::case_178_doc_2_a_schedule_without_a_zone_has_no_fault
ok ok validation::case_179_doc_3_a_schedule_in_utc_has_no_fault
ok ok validation::case_180_doc_4_a_zone_in_lower_case_has_no_fault
ok ok validation::case_181_doc_5_a_tab_between_two_fields_has_no_fault
ok ok validation::case_182_doc_6_a_broken_expression_and_an_unknown_zone_are_two_faults
ok ok validation::case_183_doc_7_a_broken_expression_is_a_fault_also_when_the_schedule_is_off
ok ok validation::case_184_doc_8_a_fixed_offset_is_no_zone
ok ok validation::case_185_doc_9_an_empty_expression_and_an_empty_zone_are_two_faults
ok ok validation::case_186_doc_10_numbers_are_read_as_texts_and_are_two_faults
ok ok validation::case_187_doc_11_a_nul_and_a_line_separator_reach_a_message_only_escaped
ok ok validation::case_188_doc_12_a_block_text_ends_with_a_line_break_and_is_refused
ok ok validation::case_189_doc_13_an_expression_that_names_no_date_is_a_fault
ok ok validation::case_190_order_s_the_two_faults_stand_between_the_parameters_and_the_default_timeout
ok ok validation::case_191_cut_a_the_two_faults_count_toward_the_cut
ok ok validation::case_192_cut_b_the_two_faults_are_cut_like_every_other_fault
ok ok validation::case_193_doc_6_the_two_faults_as_values
ok ok validation::case_194_a_file_without_a_schedule_has_no_fault
ok ok validation::case_195_the_two_faults_built_by_hand_keep_the_rules_of_a_message
ok ok windows::case_021_window_utc_1
ok ok windows::case_022_window_utc_2
ok ok windows::case_023_window_utc_3
ok ok windows::case_024_window_utc_4
ok ok windows::case_025_window_utc_5
ok ok windows::case_026_window_utc_6
ok ok windows::case_027_window_utc_7
ok ok windows::case_028_window_utc_8
ok ok windows::case_029_window_utc_9
ok ok windows::case_030_window_utc_10
ok ok windows::case_031_window_utc_11
ok ok windows::case_032_window_utc_12
ok ok windows::case_033_window_utc_13
ok ok windows::case_034_window_utc_14
ok ok windows::case_035_window_utc_15
ok ok windows::case_036_window_utc_16
ok ok windows::case_037_window_utc_17
ok ok windows::case_038_window_waw_1
ok ok windows::case_039_window_waw_2
ok ok windows::case_040_window_waw_3
ok ok windows::case_041_window_waw_4
ok ok windows::case_042_window_kyiv_1
ok ok windows::case_043_window_kyiv_2
ok ok windows::case_044_window_kyiv_3
ok ok windows::case_045_window_kyiv_4
ok ok windows::case_046_window_kyiv_5
ok ok windows::case_047_window_kyiv_6
ok ok windows::case_048_window_kyiv_7
ok ok windows::case_049_window_kyiv_8
ok ok windows::case_050_window_kyiv_9
ok ok windows::case_051_window_kyiv_10
ok ok windows::case_052_window_kyiv_11
ok ok windows::case_053_window_kyiv_12
ok ok windows::case_054_window_kyiv_13
ok ok windows::case_055_window_kyiv_14
ok ok windows::case_056_window_kyiv_15
ok ok windows::case_057_window_kyiv_16
ok ok windows::case_058_window_kyiv_17
ok ok windows::case_059_window_kyiv_18
ok ok windows::case_060_window_kyiv_19
ok ok windows::case_061_window_lon_1
ok ok windows::case_062_window_lon_2
ok ok windows::case_063_window_lon_3
ok ok windows::case_064_window_lon_4
ok ok windows::case_065_window_lon_5
ok ok windows::case_066_window_ny_1
ok ok windows::case_067_window_ny_2
ok ok windows::case_068_window_ny_3
ok ok windows::case_069_window_ny_4
ok ok windows::case_070_window_ny_5
ok ok windows::case_071_window_ny_6
ok ok windows::case_072_window_ny_7
ok ok windows::case_073_window_ny_8
ok ok windows::case_074_window_ny_9
ok ok windows::case_075_window_ny_10
ok ok windows::case_076_window_ny_11
ok ok windows::case_077_window_lhi_1
ok ok windows::case_078_window_lhi_2
ok ok windows::case_079_window_lhi_3
ok ok windows::case_080_window_lhi_4
ok ok windows::case_081_window_lhi_5
ok ok windows::case_082_window_lhi_6
ok ok windows::case_083_window_lhi_7
ok ok windows::case_084_window_lhi_8
ok ok windows::case_085_window_sao_1
ok ok windows::case_086_window_sao_2
ok ok windows::case_087_window_sao_3
ok ok windows::case_088_window_sao_4
ok ok windows::case_089_window_kol_1
ok ok windows::case_090_window_kol_2
ok ok windows::case_091_window_kol_3
ok ok windows::case_092_window_apia_1
ok ok windows::case_093_window_apia_2
ok ok windows::case_094_window_apia_3
ok ok windows::case_095_window_apia_4
ok ok windows::case_096_window_apia_5
ok ok windows::case_097_window_mon_1
ok ok windows::case_098_window_end_1
ok ok windows::case_099_window_end_2
ok ok zones::case_008_utc_is_a_zone_with_the_name_utc
ok ok zones::case_009_every_name_of_section_6_3_is_found_with_the_spelling_of_the_database
ok ok zones::case_010_every_other_text_of_section_6_3_is_refused_as_unknown
ok ok zones::case_011_a_name_of_10_000_characters_is_kept_in_the_error_and_cut_in_its_text
ok ok zones::case_012_the_text_of_a_missing_database
```

`workflow_parse`:

```text
ok ok bounds::case_186_collections_nested_up_to_the_size_limit_are_a_fault_of_the_syntax
ok ok bounds::case_187_lines_indented_one_blank_more_each_are_a_fault_of_the_syntax
ok ok bounds::case_188_one_long_key_and_one_quote_that_is_not_closed_are_faults_of_the_syntax
ok ok bounds::case_189_one_long_value_and_a_file_of_comments_read
ok ok bounds::case_190_as_many_steps_as_the_size_limit_holds_read
ok ok bounds::case_191_seven_thousand_parameters_read
ok ok bounds::case_192_a_document_marker_on_every_line_fails_at_the_second_document
ok ok bounds::case_193_aliases_nested_thirty_levels_deep_fail_at_the_first_anchor
ok ok bounds::case_194_a_name_as_long_as_the_size_limit_holds_fails_with_a_cut_message
ok ok encoding::case_11_a_file_of_one_byte_more_than_the_limit_is_too_large
ok ok encoding::case_12_the_size_is_judged_before_the_encoding
ok ok encoding::case_13_a_file_of_exactly_the_limit_reads
ok ok encoding::case_14_a_file_of_exactly_the_limit_that_is_not_utf8_is_not_too_large
ok ok encoding::case_15_a_byte_that_is_not_utf8_fails_with_its_offset
ok ok encoding::case_16_a_character_cut_off_at_the_end_fails_with_the_offset_of_its_first_byte
ok ok encoding::case_17_the_encoding_is_judged_before_the_syntax
ok ok encoding::case_18_utf16_and_utf32_after_a_byte_order_mark_are_not_utf8_at_offset_0
ok ok encoding::case_19_utf32_with_the_high_byte_first_after_its_mark_is_not_utf8_at_offset_2
ok ok encoding::case_20_utf16_and_utf32_without_a_mark_low_byte_first_fail_at_the_first_zero_byte
ok ok encoding::case_21_utf16_and_utf32_without_a_mark_high_byte_first_fail_at_the_first_zero_byte
ok ok encoding::case_22_the_byte_order_mark_of_utf8_at_the_start_is_skipped
ok ok encoding::case_23_a_column_on_the_first_line_does_not_count_the_byte_order_mark
ok ok encoding::case_24_a_key_after_the_byte_order_mark_stands_in_column_1
ok ok encoding::case_25_a_byte_order_mark_inside_the_file_is_a_fault_of_the_syntax
ok ok encoding::case_26_a_line_ends_at_cr_lf_and_at_a_cr_alone
ok ok encoding::case_27_lines_are_counted_at_cr_lf_and_at_a_cr_alone
ok ok encoding::case_28_a_file_need_not_end_with_a_line_break
ok ok fields::case_104_an_unknown_field_of_the_workflow_fails_with_the_fields_of_the_workflow
ok ok fields::case_105_an_unknown_field_of_a_step_fails_with_the_fields_of_a_step
ok ok fields::case_106_an_unknown_field_of_schedule
ok ok fields::case_107_an_unknown_field_of_concurrency
ok ok fields::case_108_an_unknown_field_of_defaults
ok ok fields::case_109_an_unknown_field_of_retries
ok ok fields::case_110_an_unknown_field_of_check
ok ok fields::case_111_an_unknown_field_of_a_command
ok ok fields::case_112_an_unknown_field_of_notify
ok ok fields::case_113_an_unknown_field_of_a_parameter
ok ok fields::case_114_the_workflow_version_is_not_a_field
ok ok fields::case_115_a_later_field_of_a_step
ok ok fields::case_116_a_later_field_of_schedule
ok ok fields::case_117_a_later_field_of_the_workflow
ok ok fields::case_118_a_later_field_of_notify
ok ok fields::case_119_a_later_field_at_another_place_or_in_another_case_is_an_unknown_field
ok ok fields::case_120_a_later_field_of_a_step_in_a_command_is_an_unknown_field
ok ok fields::case_121_a_missing_name
ok ok fields::case_122_a_missing_run_of_a_step
ok ok fields::case_123_a_missing_cron_fails_at_the_brace_of_a_flow_mapping
ok ok fields::case_124_a_missing_run_of_a_command
ok ok fields::case_125_a_key_written_twice_fails_at_the_second_key_with_or_without_quotes
ok ok fields::case_126_a_key_of_a_step_written_twice
ok ok fields::case_127_a_parameter_name_written_twice
ok ok fields::case_128_a_key_that_looks_like_a_number_or_a_boolean_is_its_text
ok ok fields::case_129_a_null_key_fails_as_a_null_text
ok ok fields::case_130_a_key_that_is_a_list_or_a_mapping_fails
ok ok format_version::case_100_a_key_format_in_quotes_counts
ok ok format_version::case_101_a_format_inside_another_mapping_does_not_count
ok ok format_version::case_102_a_second_format_after_format_1_is_a_duplicate_key_whatever_its_value
ok ok format_version::case_103_the_first_format_decides_when_it_is_not_1
ok ok format_version::case_88_a_root_without_format_fails_at_its_start
ok ok format_version::case_89_only_a_key_format_of_the_root_counts
ok ok format_version::case_90_the_place_of_a_missing_format_is_the_start_of_the_root_mapping
ok ok format_version::case_91_a_plain_value_that_is_no_decimal_number_fails_with_its_text
ok ok format_version::case_92_a_value_in_quotes_fails_whatever_its_text
ok ok format_version::case_93_a_block_scalar_fails_at_the_first_character_of_its_text
ok ok format_version::case_94_a_format_with_nothing_after_the_colon_fails_at_the_colon
ok ok format_version::case_95_a_list_and_a_mapping_fail
ok ok format_version::case_96_a_format_above_1_is_not_supported
ok ok format_version::case_97_the_format_0_is_not_supported
ok ok format_version::case_98_the_largest_number_of_a_format_is_not_supported
ok ok format_version::case_99_format_1_passes_wherever_it_stands_with_blanks_and_with_a_comment
ok ok general::case_10_the_largest_workflow_file_has_262144_bytes
ok ok general::case_1_hello_reads_to_its_value
ok ok general::case_2_the_documents_of_011_that_read_give_the_value_of_the_contract_types
ok ok general::case_3_the_invalid_documents_of_011_fail_with_a_place
ok ok general::case_4_the_later_documents_of_011_fail_with_their_later_field
ok ok general::case_5_parse_is_parse_bytes_of_the_bytes_of_the_text
ok ok general::case_6_the_same_bytes_give_an_equal_result_on_every_call
ok ok general::case_7_every_start_of_a_file_and_every_replaced_byte_gives_a_result
ok ok general::case_8_the_fault_and_the_place_have_the_traits_of_the_interface
ok ok general::case_9_no_fault_has_a_source
ok ok messages::case_173_the_text_of_every_variant
ok ok messages::case_174_the_place_of_every_variant
ok ok messages::case_175_a_place_is_written_as_a_line_and_a_column_and_is_ordered_so
ok ok messages::case_176_a_column_counts_characters_not_bytes
ok ok messages::case_177_a_tab_is_one_column
ok ok messages::case_178_a_key_outside_ascii_is_shown_as_it_is
ok ok messages::case_179_a_line_far_down_the_file_is_counted
ok ok messages::case_180_a_long_key_is_cut_to_64_characters_in_the_text_and_kept_whole_in_the_field
ok ok messages::case_181_the_cut_never_splits_an_escape
ok ok messages::case_182_a_line_break_and_a_quote_in_a_key_are_written_as_escapes
ok ok messages::case_183_a_message_of_the_contracts_is_cut_to_300_characters
ok ok messages::case_184_a_control_character_in_a_message_is_written_as_an_escape_before_the_cut
ok ok messages::case_185_a_long_value_and_a_long_tag_are_cut_in_the_text
ok ok order::case_29_a_fault_of_the_syntax_comes_before_an_unknown_field_above_it
ok ok order::case_30_a_newer_format_comes_before_an_unknown_field_above_it
ok ok order::case_31_a_tag_comes_before_a_newer_format
ok ok order::case_32_a_node_with_a_tag_and_an_anchor_fails_with_the_tag
ok ok order::case_33_an_alias_comes_before_a_quote_that_is_not_closed_below_it
ok ok order::case_34_an_anchor_comes_before_a_tag_below_it
ok ok order::case_35_an_anchor_comes_before_the_alias_to_it
ok ok order::case_36_an_unknown_field_written_twice_is_an_unknown_field
ok ok order::case_37_a_key_written_twice_fails_before_its_value_is_looked_at
ok ok order::case_38_a_value_is_read_to_its_end_before_the_next_key
ok ok order::case_39_an_unknown_field_fails_before_the_value_of_a_later_key
ok ok order::case_40_a_missing_field_is_found_when_its_mapping_ends
ok ok order::case_41_a_missing_field_comes_before_what_follows_its_mapping
ok ok order::case_42_an_unknown_field_comes_before_a_missing_field_below_it
ok ok order::case_43_a_fault_of_a_value_comes_before_a_missing_field_of_its_mapping
ok ok order::case_44_of_several_missing_fields_of_the_workflow_the_first_is_reported
ok ok order::case_45_of_several_missing_fields_of_a_step_the_first_is_reported
ok ok order::case_46_of_several_missing_fields_of_a_check_the_first_is_reported
ok ok order::case_47_of_several_missing_fields_of_a_parameter_the_first_is_reported
ok ok order::case_48_a_file_has_one_fault_and_the_same_one_on_every_call
ok ok skeleton::case_195_the_workflow_files_of_the_skeleton_read
ok ok skeleton::case_196_the_file_bad_of_the_skeleton_fails_with_its_unknown_field
ok ok skeleton::case_197_a_step_without_a_timeout_reads
ok ok values::case_131_a_null_optional_scalar_or_block_is_absent
ok ok values::case_132_every_optional_field_of_a_step_and_of_a_command_may_be_null
ok ok values::case_133_a_null_field_inside_a_block_is_absent_and_the_block_stays
ok ok values::case_134_a_null_required_text_fails
ok ok values::case_135_a_required_text_with_nothing_after_the_colon_fails_at_the_colon
ok ok values::case_136_a_null_item_of_a_list_of_texts_fails
ok ok values::case_137_a_null_list_fails
ok ok values::case_138_a_null_map_parameter_step_or_command_fails
ok ok values::case_139_a_null_type_fails_as_a_word_that_is_not_allowed
ok ok values::case_140_null_and_the_empty_text_in_quotes_are_text
ok ok values::case_141_a_text_field_takes_every_scalar_as_its_text
ok ok values::case_142_a_boolean_is_true_or_false_in_three_spellings
ok ok values::case_143_another_scalar_is_not_a_boolean
ok ok values::case_144_a_boolean_in_quotes_fails
ok ok values::case_145_a_list_and_a_block_scalar_are_no_boolean
ok ok values::case_146_a_whole_number_in_the_forms_that_the_library_takes
ok ok values::case_147_another_scalar_is_not_a_whole_number
ok ok values::case_148_a_whole_number_in_quotes_fails
ok ok values::case_149_zero_fails_at_the_key
ok ok values::case_150_max_runs_and_backoff_are_whole_numbers
ok ok values::case_151_on_overlap_is_one_of_its_words_with_or_without_quotes
ok ok values::case_152_another_scalar_is_not_a_word_of_on_overlap
ok ok values::case_153_a_list_and_a_mapping_that_is_not_one_word_are_no_word
ok ok values::case_155_mode_and_type_are_one_of_their_words
ok ok values::case_156_a_duration_without_a_unit_fails_with_the_text_of_the_contracts
ok ok values::case_157_a_name_that_breaks_its_rule_fails_with_the_text_of_the_contracts
ok ok values::case_158_every_name_and_duration_fails_with_the_text_of_its_contract_type
ok ok values::case_159_a_duration_in_quotes_and_a_timeout_of_zero_read
ok ok values::case_160_a_scalar_or_a_mapping_where_a_list_is_expected_fails
ok ok values::case_161_a_scalar_or_a_list_where_a_mapping_is_expected_fails
ok ok values::case_162_a_list_or_a_mapping_where_a_single_value_is_expected_fails
ok ok values::case_163_a_default_written_as_a_boolean_is_a_boolean
ok ok values::case_164_a_default_written_as_a_whole_number_is_a_whole_number
ok ok values::case_165_a_default_with_a_fraction_or_an_exponent_is_a_number_with_a_fraction
ok ok values::case_166_every_other_default_is_text
ok ok values::case_167_a_default_that_is_not_finite_fails
ok ok values::case_168_a_default_that_is_null_or_a_list_fails_at_the_key
ok ok values::case_169_a_default_that_is_a_mapping_fails_at_the_value
ok ok values::case_170_a_whole_number_outside_the_range_of_a_default_fails
ok ok values::case_171_a_fault_that_the_reader_has_no_words_for_keeps_the_text_of_the_library
ok ok values::case_172_the_faults_of_validation_and_of_the_schedule_read
ok ok yaml::case_49_a_file_without_content_is_empty
ok ok yaml::case_50_a_quote_that_is_not_closed_is_a_fault_of_the_syntax
ok ok yaml::case_51_a_tab_as_indentation_is_a_fault_of_the_syntax
ok ok yaml::case_52_a_line_indented_less_than_its_list_is_a_fault_of_the_syntax
ok ok yaml::case_53_a_second_colon_in_a_plain_value_is_a_fault_of_the_syntax
ok ok yaml::case_54_a_bracket_that_is_not_closed_is_a_fault_of_the_syntax
ok ok yaml::case_55_a_control_character_in_a_plain_value_is_a_fault_of_the_syntax
ok ok yaml::case_56_a_control_character_inside_quotes_and_in_a_comment_is_a_fault_of_the_syntax
ok ok yaml::case_57_the_directive_yaml_2_0_is_a_fault_of_the_syntax
ok ok yaml::case_58_a_value_that_starts_with_a_reserved_character_is_a_fault_of_the_syntax
ok ok yaml::case_59_a_key_of_more_than_1024_characters_is_a_fault_of_the_syntax
ok ok yaml::case_60_a_second_document_fails_where_it_starts
ok ok yaml::case_61_a_second_document_after_the_end_marker_fails_at_its_first_line
ok ok yaml::case_62_a_second_document_comes_before_an_unknown_field_of_the_first
ok ok yaml::case_63_an_anchor_on_a_value_fails_at_its_ampersand
ok ok yaml::case_64_an_anchor_on_a_mapping_on_a_key_and_on_a_list_fails
ok ok yaml::case_65_an_ampersand_that_starts_a_value_fails_as_an_anchor
ok ok yaml::case_66_an_alias_fails_at_its_star
ok ok yaml::case_67_a_cron_expression_without_quotes_that_starts_with_a_star_fails_as_an_alias
ok ok yaml::case_68_a_star_that_starts_a_value_fails_as_an_alias_whatever_follows
ok ok yaml::case_69_a_tag_on_a_value_fails_with_the_tag_as_written
ok ok yaml::case_70_a_tag_on_a_key_on_a_list_and_on_a_mapping_fails
ok ok yaml::case_71_a_tag_that_the_parser_refuses_is_a_fault_of_the_syntax
ok ok yaml::case_72_a_root_that_is_a_list_fails
ok ok yaml::case_73_a_root_that_is_a_single_value_fails
ok ok yaml::case_74_the_three_characters_inside_a_plain_value_are_characters_of_the_value
ok ok yaml::case_75_the_three_characters_in_a_block_in_quotes_and_in_a_comment_are_no_faults
ok ok yaml::case_76_directives_and_document_markers_change_nothing
ok ok yaml::case_77_the_directive_yaml_1_1_does_not_make_yes_a_boolean
ok ok yaml::case_78_flow_style_and_quoted_keys_read
ok ok yaml::case_79_a_tab_after_a_colon_before_a_comment_and_inside_a_value_is_no_fault
ok ok yaml::case_80_the_characters_85_2028_and_2029_end_no_line
ok ok yaml::case_81_a_merge_key_in_a_step_fails
ok ok yaml::case_82_a_merge_key_at_the_root_in_a_block_and_in_params_fails
ok ok yaml::case_83_a_merge_key_in_quotes_is_an_ordinary_key
ok ok yaml::case_84_a_value_nested_deeper_than_the_format_fails_where_it_leaves_the_format
ok ok yaml::case_85_more_than_255_flow_collections_inside_each_other_are_a_fault_of_the_syntax
ok ok yaml::case_86_more_than_255_block_collections_inside_each_other_are_a_fault_of_the_syntax
ok ok yaml::case_87_a_deep_value_under_an_unknown_field_fails_as_the_unknown_field
```

`workflow_validate`:

```text
ok ok blank::case_056_an_empty_run
ok ok blank::case_057_a_run_of_blanks
ok ok blank::case_058_a_run_of_a_tab_and_a_line_break
ok ok blank::case_059_a_run_of_a_no_break_space
ok ok blank::case_060_a_run_that_is_an_empty_block_scalar
ok ok blank::case_061_a_zero_width_space_is_not_white_space
ok ok blank::case_062_a_run_that_is_only_a_comment_is_not_blank
ok ok blank::case_063_a_run_of_several_lines
ok ok blank::case_064_an_empty_run_of_a_hook_command
ok ok blank::case_065_an_empty_probe
ok ok blank::case_066_a_probe_of_blanks
ok ok cycles::case_035_two_steps_that_need_each_other
ok ok cycles::case_036_a_cycle_of_three_follows_the_needs
ok ok cycles::case_037_a_cycle_starts_with_its_first_step_in_the_file
ok ok cycles::case_038_a_step_that_leads_into_a_cycle_is_not_part_of_it
ok ok cycles::case_039_a_cycle_that_the_walk_meets_in_its_middle_is_turned
ok ok cycles::case_040_a_walk_of_two_steps_into_a_cycle
ok ok cycles::case_041_two_cycles_in_the_order_of_the_search
ok ok cycles::case_042_a_second_loop_through_a_freed_step_is_not_reported
ok ok cycles::case_043_the_walk_passes_a_free_step
ok ok cycles::case_044_the_first_edge_decides_the_cycle
ok ok cycles::case_045_a_cycle_of_four_shows_three_ids
ok ok cycles::case_046_a_cycle_of_five_shows_three_ids
ok ok cycles::case_047_a_cycle_stands_before_the_faults_of_its_steps
ok ok cycles::case_048_the_steps_whose_needs_are_met_are_released_first
ok ok cycles::case_049_three_cycles_that_hang_on_each_other
ok ok cycles::case_050_a_step_of_a_found_cycle_is_free_for_the_next_walk
ok ok cycles::case_051_two_cycles_behind_one_step
ok ok cycles::case_052_a_ring_of_a_thousand_steps_is_one_cycle
ok ok cycles::case_053_a_chain_of_a_thousand_steps_written_backwards_has_no_fault
ok ok cycles::case_054_the_longest_ids_in_a_cycle
ok ok file_check::case_152_hello_through_the_file_check
ok ok file_check::case_153_a_file_that_does_not_read_has_the_one_fault_of_reading
ok ok file_check::case_154_a_file_that_reads_and_has_faults
ok ok file_check::case_155_the_empty_byte_string
ok ok file_check::case_156_a_byte_that_is_not_utf_8
ok ok file_check::case_157_a_byte_order_mark_gives_another_hash_and_the_same_workflow
ok ok file_check::case_158_a_file_over_the_size_limit
ok ok file_check::case_159_a_file_that_does_not_read_is_not_validated
ok ok file_check::case_160_a_fault_of_reading_becomes_a_file_error
ok ok file_check::case_161_the_text_and_the_findings_of_101_faults
ok ok general::case_001_hello_has_no_fault
ok ok general::case_002_full_has_no_fault
ok ok general::case_003_small_workflows_without_a_fault
ok ok general::case_004_the_shape_of_a_path_is_not_judged
ok ok general::case_005_the_three_limits_have_their_values
ok ok general::case_006_the_types_have_the_traits_of_the_interface
ok ok general::case_007_no_fault_and_no_file_error_has_a_source
ok ok general::case_008_the_same_argument_gives_an_equal_result_on_every_call
ok ok general::case_009_every_start_of_a_document_gives_a_result_through_check_bytes
ok ok general::case_164_the_fields_that_validation_does_not_judge
ok ok lists::case_127_the_commands_of_the_five_lists_in_their_order
ok ok lists::case_128_a_list_of_101_commands_is_one_fault_and_its_commands_are_not_judged
ok ok lists::case_129_a_list_of_100_commands_is_judged_command_by_command
ok ok lists::case_130_the_commands_of_one_list_by_position
ok ok names::case_093_a_secret_that_a_step_names_twice
ok ok names::case_094_a_secret_is_reported_once_at_its_second_entry
ok ok names::case_095_a_secret_that_a_hook_command_names_twice
ok ok names::case_096_one_secret_in_several_commands_is_no_fault
ok ok names::case_097_a_variable_that_vars_names_twice
ok ok names::case_098_a_variable_is_reported_once_at_its_second_entry
ok ok needs::case_026_a_need_that_names_no_step
ok ok needs::case_027_a_step_that_needs_itself
ok ok needs::case_028_a_need_that_stands_twice
ok ok needs::case_029_the_needs_are_judged_in_the_order_written
ok ok needs::case_030_the_step_itself_twice
ok ok needs::case_031_three_needs_that_name_no_step
ok ok needs::case_032_two_needs_that_stand_twice
ok ok needs::case_033_the_name_of_a_list_is_no_step
ok ok needs::case_034_a_need_that_stands_87355_times_gives_two_faults
ok ok nul::case_081_a_nul_in_run
ok ok nul::case_082_a_nul_in_probe
ok ok nul::case_083_a_nul_in_workdir
ok ok nul::case_084_a_nul_in_both_paths_of_check
ok ok nul::case_085_a_nul_written_with_the_other_escapes
ok ok nul::case_086_a_text_that_is_only_a_nul_is_not_blank
ok ok nul::case_087_a_blank_and_a_nul_in_probe_are_not_blank
ok ok nul::case_088_a_nul_in_both_texts_of_a_hook_command
ok ok nul::case_089_a_nul_in_run_of_a_notification_command
ok ok nul::case_090_every_other_control_character_may_stand_in_the_texts_of_a_command
ok ok nul::case_091_a_nul_in_a_description_is_no_fault
ok ok nul::case_092_a_line_break_and_an_escape_character_in_a_default
ok ok order::case_131_the_faults_of_order
ok ok order::case_132_a_hundred_faults_are_listed_without_a_cut
ok ok order::case_133_the_entry_about_the_cut_stands_first_when_every_fault_is_about_a_command
ok ok order::case_134_a_hundred_faults_of_both_groups_are_listed_without_a_cut
ok ok order::case_135_the_entry_about_the_cut_stands_after_the_faults_about_no_command
ok ok order::case_136_a_hundred_faults_about_no_command_are_listed_without_a_cut
ok ok order::case_137_the_cut_leaves_no_room_for_the_fault_of_a_command
ok ok order::case_138_the_cut_among_the_faults_about_no_command
ok ok order::case_139_the_cut_among_the_faults_of_the_commands
ok ok params::case_099_a_text_as_the_default_of_a_bool
ok ok params::case_100_what_is_no_boolean
ok ok params::case_101_what_is_no_text
ok ok params::case_102_what_is_no_number
ok ok params::case_103_a_number_or_a_boolean_as_the_default_of_a_choice
ok ok params::case_104_a_default_that_is_not_one_of_the_choices
ok ok params::case_105_a_choice_without_choices
ok ok params::case_106_a_choice_without_choices_and_with_a_number_as_default
ok ok params::case_107_choices_on_another_type_than_choice
ok ok params::case_108_the_choices_of_another_type_are_not_looked_at_further
ok ok params::case_109_a_choice_that_stands_twice
ok ok params::case_110_a_choice_is_reported_once_at_its_second_entry
ok ok params::case_111_choices_that_differ_in_case_or_in_a_blank_are_different
ok ok params::case_112_defaults_that_match_their_types
ok ok params::case_113_the_parameters_are_judged_in_the_order_of_their_names
ok ok params::case_114_a_long_default_is_cut_in_the_text_and_whole_in_the_value
ok ok params::case_115_a_quote_a_line_break_and_a_backslash_in_a_default_are_escaped
ok ok params::case_116_line_separators_and_control_characters_in_a_default_are_escaped
ok ok params::case_117_a_long_choice_is_cut
ok ok params::case_118_the_cut_counts_characters_and_not_bytes
ok ok params::case_119_the_longest_name_and_a_default_of_quotes
ok ok params::case_120_a_nul_in_a_default
ok ok params::case_121_a_nul_in_a_default_of_the_wrong_type
ok ok params::case_122_a_nul_in_choices
ok ok params::case_123_a_nul_as_the_one_choice_and_as_the_default
ok ok params::case_124_a_nul_in_the_choices_of_another_type
ok ok params::case_125_a_nul_as_a_default_that_is_no_choice
ok ok params::case_126_the_cut_hides_the_nul_and_the_message_still_names_it
ok ok review::review_1_finding_1_a_long_lists_stand_before_the_commands_in_the_order_of_o1
ok ok review::review_1_finding_1_b_above_the_limit_there_is_no_cycle_and_no_fault_of_a_need
ok ok review::review_1_finding_1_c_a_zero_default_stands_before_no_steps
ok ok review::review_1_finding_1_d_twelve_shared_ids_in_the_order_of_their_first_steps
ok ok steps::case_012_a_workflow_without_steps
ok ok steps::case_013_without_steps_the_lists_are_still_judged
ok ok steps::case_014_a_thousand_steps_are_allowed
ok ok steps::case_015_one_step_more_than_the_limit
ok ok steps::case_016_above_the_limit_the_steps_are_not_judged_one_by_one
ok ok steps::case_017_nine_thousand_steps_give_one_fault
ok ok steps::case_018_a_workflow_at_every_limit_has_no_fault
ok ok steps::case_019_two_steps_with_one_id
ok ok steps::case_020_an_id_is_reported_once_with_the_number_of_its_steps
ok ok steps::case_021_the_ids_are_reported_in_the_order_of_their_first_steps
ok ok steps::case_022_a_need_of_a_shared_id_names_a_step
ok ok steps::case_023_a_shared_id_names_its_first_step_in_the_cycle_search
ok ok steps::case_024_the_second_step_of_a_shared_id_needs_itself
ok ok steps::case_025_the_steps_of_a_shared_id_are_judged_one_by_one
ok ok timeouts::case_067_a_step_without_a_timeout
ok ok timeouts::case_068_empty_defaults_set_no_timeout
ok ok timeouts::case_069_defaults_with_retries_only_set_no_timeout
ok ok timeouts::case_070_a_timeout_of_zero_in_every_unit
ok ok timeouts::case_071_a_zero_default_is_one_fault_and_none_of_the_step_that_uses_it
ok ok timeouts::case_072_a_zero_default_is_a_fault_also_when_no_command_uses_it
ok ok timeouts::case_073_a_zero_default_and_a_zero_timeout_of_a_step
ok ok timeouts::case_074_a_zero_timeout_of_a_step_whatever_the_default_is
ok ok timeouts::case_075_a_hook_command_without_a_timeout
ok ok timeouts::case_076_the_default_timeout_serves_every_command
ok ok timeouts::case_077_a_zero_timeout_of_a_hook_command
ok ok timeouts::case_078_the_timeouts_of_notification_commands
ok ok timeouts::case_079_the_steps_without_a_timeout_in_the_order_of_the_file
ok ok values::case_140_the_text_of_a_duplicate_variable
ok ok values::case_141_the_texts_of_choices_that_are_not_allowed_and_of_no_choices
ok ok values::case_142_the_texts_of_the_faults_that_quote_a_choice_or_a_default
ok ok values::case_143_the_texts_of_a_default_of_the_wrong_type
ok ok values::case_144_the_texts_of_the_faults_of_the_whole_workflow
ok ok values::case_145_the_text_of_a_cycle_shows_at_most_three_ids
ok ok values::case_146_the_text_of_too_many_commands_names_the_path_of_the_list
ok ok values::case_147_the_faults_that_hold_a_step_id_have_the_key_of_that_step
ok ok values::case_148_the_text_of_a_nul_character_names_the_field
ok ok values::case_149_the_faults_that_hold_a_key_start_with_it
ok ok values::case_150_a_text_field_has_its_name_as_text_and_as_display
```

`wrapper_grace_group`:

```text
ok ok output::case_4_what_a_member_writes_while_the_wrapper_waits_for_it_reaches_the_log
ok ok poll::case_5_the_poll_is_one_second
ok ok request::case_3_a_second_stop_request_during_the_wait_for_the_group_changes_nothing
ok ok wait::case_1_a_child_that_outlives_the_shell_is_waited_for_until_the_grace_has_passed
ok ok wait::case_2_when_the_child_has_finished_its_work_the_stop_ends_one_poll_later
```

`wrapper_links`:

```text
ok ok failures::case_25_a_folder_at_the_temporary_name_of_the_result_fails_the_result_and_stays
ok ok failures::case_26_a_result_whose_rename_fails_removes_its_file_and_has_written_through_no_link
ok ok failures::case_27_a_result_in_a_folder_that_does_not_exist_is_not_written_and_creates_no_folder
ok ok failures::case_28_a_folder_at_the_temporary_name_of_the_log_stops_the_step_before_it_starts
ok ok planted::case_22_a_step_that_plants_symbolic_links_to_files_writes_through_none
ok ok planted::case_23_a_step_that_plants_dangling_symbolic_links_creates_nothing_where_they_lead
ok ok planted::case_24_a_step_that_plants_hard_links_writes_into_no_file_with_another_name
ok ok staged::case_20_d_dangling_symbolic_links_at_both_temporary_names_create_nothing
ok ok staged::case_20_f_symbolic_links_to_a_folder_at_both_temporary_names_are_removed
ok ok staged::case_20_h_hard_links_at_both_temporary_names_are_removed
ok ok staged::case_20_s_symbolic_links_to_files_at_both_temporary_names_are_removed
ok ok staged::case_20_z_leftovers_of_a_killed_wrapper_are_removed_and_never_opened
ok ok staged::case_21_d_dangling_symbolic_links_at_both_final_names_are_replaced
ok ok staged::case_21_f_symbolic_links_to_a_folder_at_both_final_names_are_replaced
ok ok staged::case_21_h_hard_links_at_both_final_names_are_replaced
ok ok staged::case_21_s_symbolic_links_to_files_at_both_final_names_are_replaced
```

`wrapper_links_pure`:

```text
ok ok creation::case_01a_a_leftover_at_the_temporary_name_is_removed_and_never_opened
ok ok creation::case_01b_a_leftover_that_may_not_be_written_is_removed_and_never_opened
ok ok creation::case_02_a_symbolic_link_to_a_file_at_the_temporary_name_is_removed
ok ok creation::case_03_a_dangling_symbolic_link_at_the_temporary_name_creates_nothing_where_it_leads
ok ok creation::case_04_a_symbolic_link_to_a_folder_at_the_temporary_name_is_removed
ok ok creation::case_05_a_hard_link_at_the_temporary_name_is_removed_and_the_file_keeps_its_bytes
ok ok creation::case_06_a_named_pipe_at_the_temporary_name_is_removed_without_an_open
ok ok creation::case_07a_a_folder_at_the_temporary_name_fails_create_and_stays
ok ok creation::case_07b_a_folder_at_the_temporary_name_fails_with_cap_and_stays
ok ok creation::case_08_d_a_dangling_symbolic_link_at_the_name_of_the_log_is_replaced
ok ok creation::case_08_f_a_symbolic_link_to_a_folder_at_the_name_of_the_log_is_replaced
ok ok creation::case_08_h_a_hard_link_at_the_name_of_the_log_is_replaced
ok ok creation::case_08_s_a_symbolic_link_to_a_file_at_the_name_of_the_log_is_replaced
ok ok drop::case_09_a_leftover_at_the_temporary_name_is_removed_by_a_drop_and_never_opened
ok ok drop::case_10_a_symbolic_link_to_a_file_at_the_temporary_name_is_removed_by_a_drop
ok ok drop::case_11_a_dangling_symbolic_link_at_the_temporary_name_is_removed_by_a_drop
ok ok drop::case_12_a_symbolic_link_to_a_folder_at_the_temporary_name_is_removed_by_a_drop
ok ok drop::case_13_a_hard_link_at_the_temporary_name_is_removed_by_a_drop
ok ok drop::case_14_a_folder_with_a_file_at_the_temporary_name_fails_the_drop_and_stays
ok ok drop::case_15_a_drop_whose_rename_fails_removes_its_file_and_has_written_through_no_link
ok ok drop::case_16_entries_go_through_the_handle_and_a_drop_replaces_a_link_at_the_name_of_the_log
ok ok drop::case_17_every_drop_removes_what_has_the_temporary_name
```

`wrapper_log_cap`:

```text
ok ok capped::case_30_a_large_output_keeps_its_head_and_its_tail_and_every_look_is_whole
ok ok capped::case_32_the_same_step_without_the_failure_has_no_log_stop
ok ok capped::case_36_a_cap_below_the_smallest_is_the_smallest
ok ok given_up::case_31_a_drop_that_fails_gives_the_log_up_and_the_result_says_so
ok ok uncapped::case_33_a_step_without_a_cap_and_one_with_the_largest_have_no_log_stop
ok ok uncapped::case_34_a_cap_without_a_log_file_has_no_effect
ok ok uncapped::case_35_a_log_that_cannot_be_created_is_not_a_log_that_was_given_up
```

`wrapper_log_cap_pure`:

```text
ok ok creation::case_01_the_constants_of_the_cap
ok ok creation::case_02_a_log_is_created_with_its_header_and_its_cap
ok ok creation::case_03_a_cap_outside_the_bounds_is_taken_as_the_nearest_bound
ok ok creation::case_04_a_folder_that_does_not_exist_gives_the_create_error
ok ok failures::case_13_a_folder_at_the_temporary_name_fails_the_drop_and_ends_the_log
ok ok failures::case_14_a_folder_at_the_name_of_the_log_fails_the_rename_and_the_new_file_is_removed
ok ok failures::case_15_bytes_that_are_no_whole_entries_are_refused_before_anything_is_written
ok ok failures::case_16_the_entry_that_causes_a_drop_must_be_a_line_of_output
ok ok followers::case_19_followers_keep_their_place_across_every_drop
ok ok generated::case_17_generated_entries_one_in_a_call
ok ok generated::case_18_generated_entries_many_in_a_call
ok ok generated::case_20_the_default_cap_at_its_real_size
ok ok replacement::case_09_a_handle_that_was_opened_before_a_drop_keeps_the_replaced_file
ok ok replacement::case_10_the_name_of_the_log_leads_to_a_whole_version_at_every_moment
ok ok replacement::case_11_between_two_drops_the_file_only_grows_at_its_end
ok ok replacement::case_12_a_file_that_was_left_at_the_temporary_name_is_used_and_gone
ok ok step::case_22_the_cap_stands_among_the_other_calls_and_debug_shows_no_value
ok ok under_a_cap::case_05_an_entry_that_fills_the_cap_fits_and_one_byte_more_drops
ok ok under_a_cap::case_06_the_first_drop_keeps_the_head_and_the_tail_around_one_note
ok ok under_a_cap::case_07_the_second_drop_keeps_the_head_and_counts_into_the_same_note
ok ok under_a_cap::case_08_the_longest_entries_leave_no_head_and_no_tail
ok ok under_a_cap::case_21_an_entry_that_continued_a_dropped_one_stays_as_it_is
```

`wrapper_logs`:

```text
ok ok capture::case_051_the_two_streams_of_a_command_are_in_its_log
ok ok capture::case_052_a_command_that_writes_nothing_leaves_a_log_of_the_header
ok ok capture::case_053_the_lines_of_each_stream_keep_their_order
ok ok capture::case_054_an_entry_carries_the_time_of_the_clock_at_its_read
ok ok capture::case_055_a_last_line_without_a_line_feed_is_an_entry
ok ok capture::case_056_a_long_line_is_cut_into_two_entries
ok ok capture::case_057_a_byte_that_is_not_text_becomes_the_replacement_character
ok ok capture::case_058_every_round_of_a_large_output_is_in_the_file_before_the_command_goes_on
ok ok capture::case_059_the_standard_input_of_the_command_is_at_its_end
ok ok capture::case_060_the_last_words_of_a_command_that_fails_are_in_its_log
ok ok capture::case_061_a_value_to_mask_reaches_no_file_of_the_attempt
ok ok capture::case_062_a_value_that_is_written_in_two_parts_is_masked
ok ok capture::case_134_a_step_holds_no_descriptor_of_the_wrapper
ok ok failures::case_070_a_command_that_cannot_be_started_leaves_a_log_of_the_header
ok ok failures::case_071_a_log_that_cannot_be_created_stops_the_step_before_it_starts
ok ok failures::case_072_a_file_at_the_path_of_the_log_is_replaced_and_never_changed
ok ok failures::case_073_a_step_without_a_log_file_has_no_log_and_its_mask_has_no_effect
ok ok failures::case_074_once_the_result_exists_the_log_never_changes_again
ok ok stop::case_063_the_timeout_stops_a_command_whose_output_is_captured
ok ok stop::case_064_output_that_is_written_during_the_stop_is_captured
ok ok stop::case_065_after_the_kill_the_pipes_end_and_the_capture_with_them
ok ok stop::case_066_a_request_right_after_the_start_leaves_a_whole_log_or_none
ok ok stop::case_067_the_capture_goes_on_until_the_pipes_end_and_the_end_time_does_not_wait
ok ok stop::case_068_a_pipe_that_stays_open_is_read_for_the_drain_time_and_no_longer
ok ok stop::case_069_a_stop_request_stops_a_command_whose_output_is_captured
```

`wrapper_logs_pure`:

```text
ok ok encoder::case_014_one_line_is_one_entry_of_35_bytes
ok ok encoder::case_015_the_example_of_the_encoder_alone
ok ok encoder::case_016_an_entry_carries_the_time_of_the_call_that_completed_it
ok ok encoder::case_017_the_two_streams_are_apart
ok ok encoder::case_018_empty_lines_and_calls_that_append_nothing
ok ok encoder::case_019_nothing_but_the_line_feed_is_taken_from_a_text
ok ok encoder::case_020_bytes_that_are_not_text_become_the_replacement_character
ok ok encoder::case_022_a_line_of_exactly_one_entry_is_not_followed_by_an_empty_one
ok ok encoder::case_023_an_entry_is_written_when_the_first_character_that_does_not_fit_arrives
ok ok encoder::case_024_no_character_is_cut_at_the_border_of_an_entry
ok ok encoder::case_025_a_long_line_in_two_calls_and_its_end
ok ok encoder::case_026_after_end_the_stream_begins_again
ok ok encoder::case_027_a_value_across_the_cut_of_two_entries_is_masked
ok ok encoder::case_028_a_value_in_two_reads_is_masked
ok ok encoder::case_029_a_value_with_a_line_feed_is_masked
ok ok encoder::case_030_the_end_of_a_stream_that_looks_like_the_beginning_of_a_value
ok ok encoder::case_031_a_line_feed_that_may_begin_a_value_is_held_back
ok ok encoder::case_032_what_out_held_before_stays_in_front
ok ok encoder::case_035_debug_of_the_encoder_shows_no_value_and_no_byte
ok ok encoder::case_132_a_stream_that_is_cut_off
ok ok encoder::case_133_a_value_of_wide_characters_is_masked_at_every_pair_of_cuts
ok ok encoder_generated::case_021_generated_bytes_become_text_however_they_are_divided
ok ok encoder_generated::case_033_generated_streams_give_the_entries_of_the_reference
ok ok encoder_generated::case_034_two_generated_streams_that_alternate_stay_apart
ok ok file::case_036_create_leaves_a_file_of_exactly_the_header
ok ok file::case_037_append_writes_behind_what_the_file_holds
ok ok file::case_038_a_reader_with_an_open_handle_sees_the_file_grow
ok ok file::case_039_create_replaces_a_file_and_never_changes_it
ok ok file::case_040_a_temporary_file_that_was_left_behind_is_taken_over
ok ok file::case_041_a_folder_that_does_not_exist_gives_the_create_error
ok ok file::case_042_a_path_without_a_file_name_is_an_invalid_input
ok ok file::case_043_a_folder_at_the_path_of_the_log_is_left_as_it_was
ok ok file::case_044_what_the_encoder_and_the_file_write_is_read_back_as_a_log
ok ok mask::case_001_a_value_in_one_piece_is_replaced
ok ok mask::case_002_the_table_of_m3
ok ok mask::case_003_a_stream_divided_at_any_position_gives_the_same
ok ok mask::case_004_a_stream_pushed_byte_by_byte_gives_the_same
ok ok mask::case_005_what_is_held_back_and_when_it_is_settled
ok ok mask::case_006_the_replacement_comes_when_the_first_byte_of_its_run_is_settled
ok ok mask::case_007_finish_lets_the_held_bytes_go_and_begins_a_new_stream
ok ok mask::case_008_empty_values_repeated_values_and_the_order_of_the_values
ok ok mask::case_009_longest_is_the_length_in_bytes
ok ok mask::case_010_generated_streams_equal_the_definition_however_they_are_divided
ok ok mask::case_011_values_of_wide_characters_that_overlap_are_one_run_of_valid_text
ok ok mask::case_012_a_thousand_values_and_one_long_value
ok ok mask::case_013_debug_of_the_mask_and_of_a_stream_shows_no_value_and_no_byte
ok ok mask::case_130_a_stream_that_is_cut_off_drops_what_was_held
ok ok mask::case_131_generated_streams_cut_off_at_every_position
ok ok step::case_045_debug_of_a_step_shows_no_value
```

`wrapper_run`:

```text
ok ok daemon_gone::case_21_the_step_ends_and_its_result_is_written_after_the_daemon_was_terminated
ok ok daemon_gone::case_22_the_wrapper_outlives_the_kill_of_the_process_group_of_the_daemon
ok ok groups::case_01_the_wrapper_and_the_shell_each_lead_a_process_group_of_their_own
ok ok groups::case_02_under_a_daemon_the_daemon_the_wrapper_and_the_step_are_three_groups
ok ok groups::case_03_the_standard_input_of_the_command_is_at_its_end
ok ok groups::case_04_the_output_of_the_command_does_not_reach_the_output_of_the_daemon
ok ok groups::case_05_a_command_that_exits_with_3_gives_that_code_and_no_stop
ok ok stop_request::case_17_a_request_through_the_stopper_stops_the_command
ok ok stop_request::case_18_a_request_through_the_process_of_the_step_stops_the_command
ok ok stop_request::case_19_a_requested_stop_kills_a_command_that_ignores_the_signal_after_the_grace
ok ok stop_request::case_20_a_request_right_after_the_start_stops_the_command_or_ends_the_wrapper
ok ok time::case_06_the_two_times_of_the_result_are_read_from_the_clock
ok ok time::case_07_a_second_before_the_deadline_nothing_is_stopped
ok ok time::case_08_without_a_timeout_a_day_passes_and_nothing_is_stopped
ok ok timeout::case_09_the_timeout_ends_a_command_with_the_termination_signal
ok ok timeout::case_10_a_command_that_handles_the_signal_keeps_its_exit_code_and_is_stopped
ok ok timeout::case_11_a_command_that_ignores_the_signal_is_killed_when_the_grace_has_passed
ok ok timeout::case_12_with_a_grace_of_0s_the_kill_follows_the_termination_signal_at_once
ok ok timeout::case_13_the_grace_is_counted_from_the_termination_signal
ok ok timeout::case_14_after_a_stop_nothing_of_the_group_is_left
ok ok timeout::case_15_a_timeout_of_0s_stops_the_command_as_soon_as_it_is_started
ok ok timeout::case_16_what_a_command_leaves_behind_after_a_normal_end_is_not_signalled
```

