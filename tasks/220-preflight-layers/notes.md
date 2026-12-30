# 220-preflight-layers: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 220-preflight-layers` of `docs/open-questions.md` (seventeen assumptions, A1 to A17, seven of them for the person, and what is proposed for the board).

### What to know first

- **The task is split.** 220 keeps layer 2 and the report of layers 1 and 2: two synchronous functions, `check_environment` and `check_file`, three types and two constants. Layer 3, the probes, is proposed as `223-preflight-probes`. It needs a place in the data root for a command outside a run, proposed as `117-state-probe-files`, and the function of 200 that builds the environment of a step. 221 and 222 need 220 only; 300 needs 223 (spec, sections 1, 8 and 12).
- **Why the split.** A probe runs through the wrapper, the wrapper hands its result over in a file, and only the state store knows where a file of the daemon lies. The layout has no place for it today (110, design review 1, finding 12). Layer 2 alone is about 500 lines and one pull request; with the probes it would wait for a state task and for 200.
- **No contract changes and nothing blocks.** The answer is built from `CheckFinding`, `CheckedCommand` and `CheckReport` of 016 as they are. Two things are written up for the contracts owner and are not needed now: one sentence on the order of an extended notification list (id suggestion `025-contracts-notify-order`), and a finding that warns without failing (spec, section 12).
- **Dependencies.** `pero-contracts`, `pero-workflow` and `pero-config`, and `tempfile` for tests. No Tokio, no `log`, no `thiserror`, no `pero-platform`, no state store, no wrapper: they come with 223, 221 and 222.
- **Layer 2 has no effect.** It opens no file, lists no folder, writes nothing, starts nothing, reads no clock and no environment variable. It asks the file system for the kind and the mode of paths (`std::fs::metadata`) and calls `pero_config::resolve_workdir`. It never sees a secret value: the caller passes the names in.
- **“Programs in PATH” is the first word only**, and only when it plainly names a program (spec D12, P2, P3). Everything else of a command is not judged, and section 7 of the specification lists what a report without findings does not say.
- **What a member learns through layer 2** (spec D20, A17): whether a path exists, its kind and whether it has an execute permission, for everything the user of the daemon can look at, because the source root of a request and an absolute program word are not restricted. It is less than a probe gives the same caller, and it is recorded for the person.
- **The acceptance tests** are one new target, `tests/acceptance/tests/preflight_layers/`, of plain function calls on temporary folders, and one line in `tests/acceptance/Cargo.toml`. No case starts `pero`. The cases 62 and 80 start `mkfifo`, which ends by itself; the cases 31, 47 and 64 do not run as the user id 0 and say so on standard error.

### The notes that earlier tasks passed to 220

| From | Answer |
| --- | --- |
| 110, design review 1, finding 12: where does the output of a probe go, and what bounds it | Spec D1 and section 8, L8 and L9. Through the wrapper the output is a log file, so “written nowhere” is not possible: the file lies in a place that the state store gives for one probe (117), the wrapper is its one writer, the daemon reads it once and the state store removes it. It is bounded by the log cap of 123 and by the time limit of 30 seconds. The answer carries only the last line that is not blank, in the message of the finding. Built by 223 and 117, not here |
| 132, code review 1: what does layer 2 answer when the names of the secrets cannot be read | Spec D10 and N3; cases 16 to 19. One finding with the reason, about no single command, and no finding about a single secret; nothing when no command names a secret |
| 101, design review 1, finding 9: control characters | Spec D19, F4 and the rule `B` of section 5.1: every message has at most 303 characters, and a control character, U+2028 and U+2029 are replaced by U+FFFD. Cases 86, 87, 88 and 107. One text of an answer can still hold a control character, `CheckedCommand.workdir`, when the source root of the request held one: the note for 152 and 153 in section 13 |
| 101, design review 1, finding 11: the small stack | This crate starts no thread. The note for 300 in section 13: call `check_file` on the thread of the runtime or on a blocking thread with the default stack |
| 101, design review 1, finding 7: the key of a notification command | Spec D7, K1 and A7: the commands of the workflow first, then the default commands of the space. The note for 202 in section 13, and the wording task 025 in section 12 |
| 150, section 12: a probe must not outlive a dropped command | Spec section 8, L7: a guard that calls `Stopper::request_stop()` when the future of the probe function is dropped. For 223 |
| 156, the stub of `workflow_check` | Not on main and not in this worktree: it was not read, and nothing of it is a dependency. 300 replaces it (section 13) |
| 135, `pero_platform::open_regular` | Layer 2 opens no file, so nothing here would move to it. The place where a later task would use it is a check that reads the schema file before a run: the note for 201 in section 13 |

### What was checked with a prototype

A throwaway implementation of the specification, `target/design1-220/proto/` in the task worktree: a package `proto220` that is no member of the workspace, with path dependencies on `pero-config`, `pero-contracts` and `pero-workflow`. Its library has 533 lines and holds all of layer 2 and `check_file`. It ran on macOS 27.3 only; nothing ran on Linux.

- **It compiles against the real types.** `cargo build --offline` passed (`build1.log`), so the interface of section 5.2 can be written with the contract types, `Config`, `Space`, `Pool` and `SecretsError` as they are on main.
- **The cases.** The scratch tests are the cases of kind A written as scenes that print their findings and commands; every expected value of `test-cases.md` was copied from that output (`final1.log`: 14 tests passed; `more2.log`: 5; `more3.log`: 1; `example1.log`: 1, the scene of section 9). What differs from the cases as written: the scenes group the cases otherwise, most of them print and do not assert, and the two cases with a named pipe call the function directly, without `wait_for`.
- **The rule for the first word, against four shells** (`shells2.log`): `/bin/sh` (bash 3.2.57), `/bin/dash`, `/bin/bash` and `/bin/zsh` started as `sh`. For every sample text where the rule names a program word, the test asserts that each shell reported exactly that word as not found. For the sample texts where the rule names none (an assignment, a function definition, a comment, `:`, `if`, a quoted word, an expansion, `-x`) the test only asserts that the rule names no word and prints what each shell did: the rule is one-sided, and some of these texts do start a program, about which the check then says nothing. Every builtin and reserved word that this bash lists with `compgen -b` and `compgen -k`, 79 words, is in the list of section 5.3 or is not a plain word; six words of the list are unknown to this bash (`chdir`, `compopt`, `coproc`, `mapfile`, `readarray`, `sleep`) and come from newer versions of bash, from dash and from BusyBox.
- **A finding of the comparison**: every one of the four shells reads a command text that starts with `-` or `+` as an option of the shell, because the wrapper starts `/bin/sh` with the two arguments `-c` and the text (120 C1). So such a word is never a program (P3), and such a command never runs. Spec section 12, “Found on the way”: a small task for the wrapper, level P3.
- **The cost**, a release build, a local disk (`cost-release.log`): layer 2 for 100 workflows of 5 steps 3.1 ms; layers 1 and 2 for 100 such files 7.7 ms; layer 2 for one workflow of 1,000 steps 3.5 ms. A debug build: 6 ms, 49 ms and 6 ms. The prototype remembers, within one call, what a bare word gave for a folder; the specification allows that and does not ask for it (section 15).
- **The dependencies**: `cargo tree --offline -e normal` of the prototype shows no `tokio`, `pero-wrapper`, `pero-state`, `pero-access` or `pero-platform`.

Not checked by a run: anything on Linux, a `/bin/sh` that is dash or the shell of BusyBox as the system shell, the user id 0, a network drive, and everything of layer 3: no probe and no wrapper process was started. `scripts/check.sh` was not run, because no tracked file outside the task folder and `docs/open-questions.md` changed.

The acceptance test author does not read the prototype: the tests are written from the specification. The developer may read it and is free to ignore it.

### What ran

All in the task worktree, each command under a time limit, the output in files under `target/design1-220/`. The only processes that the runs started were `cargo`, the test binaries, the four shells with one short command text each (a name that no folder holds, so each ended at once) and `mkfifo`. No signal was sent to anything. `pgrep -fl "proto220|nonexistent-220"` at the end showed no process.

| Command | Result | Output |
| --- | --- | --- |
| `git show board:tasks/board.md` | read, to see which task ids are free | `board.md` |
| `cargo build --offline` in the prototype | passed | `build1.log` |
| `cargo test --offline`, several rounds while the rules and the scenes were written | Three rounds failed and were corrected. Two failed on scene texts of mine that were no valid YAML (`run: "nope" x`, a text with U+00A0); the scenes now set the field of a read workflow, which became the convention “`W` with `run` = …”. One failed because the rule named `-x` as a program while `/bin/sh` reads it as an option: the rule changed (P3), see the finding above. The later rounds passed | `cases1.log` to `cases4.log`, `shells1.log`, `more1.log` |
| `cargo test --offline`, the whole prototype | 14 passed | `final1.log` |
| `cargo test --offline --test shells` | 3 passed | `shells2.log` |
| `cargo test --offline --test more2`, `--test more3`, `--test example` | 5, 1 and 1 passed | `more2.log`, `more3.log`, `example1.log` |
| `cargo test --offline --release --test cases cost` | passed, with the timings above | `cost-release.log` |
| `cargo clean --manifest-path target/design1-220/proto/Cargo.toml` | removed the build output of the prototype, 828 MiB | `clean1.log` |

### Leftovers

Nothing in the source tree. Under `target/design1-220/` of the task worktree, which git ignores, lie the sources of the prototype (`proto/Cargo.toml`, `proto/Cargo.lock`, `proto/src/lib.rs`, six files in `proto/tests/`), the logs named above, `clean1.log`, `board.md` and the empty `board.err`: about 700 KB. They can only be removed with `rm`, so they stay; they go with the worktree when the main session removes it. No process is left.

## Design 2

Design review 1 (`design-review-1.md`, at d0abdf8) asked for changes: three P2 findings and eight P3. All eleven are taken; none is left for the backlog. The rulings of the review that stand were not reopened: a program that is not found fails the check, `pero apply` and the gate (A2, A14); A17 stays a question for the person; section 8 stays as notes for 223.

What the review did not question is unchanged: the public items of section 5.2, the 78 shell words, the statements V1 to V3, K1, K3, N1 to N4, W1 to W3, P1 to P3, P5, P7, P8, S1, S2, S4, F1 to F3, F6, F7, R1 to R5, G1 to G5 and X2, and the messages M1 to M5, M12 to M16 and M19.

### How each finding was closed

| Finding | Closed by |
| --- | --- |
| 1 (P2): F5 and the helper refuse the message of case 75 | F5 is rewritten: it speaks of the fixed text of a row, and a message that ends with a value ends as the value ends. Its second sentence now says what a message holds as the table has it, `{candidate}` included. The helper of “Every answer” keeps its four checks, and the fourth is left out for the answers of two cases that say so: the third pair of case 75 and the new case 113. Every kind A case was then run as a test that compares its texts, with the helper as an assertion (below) |
| 2 (P2): the thread of a call is told to 300 only | Section 13 has a rule of its own, “The thread of a call”, T1 to T4, for 221, 222, 223 and 300: every call on a `spawn_blocking` thread with the default stack (T1); the closure owns clones of the configuration and the space, the answer of `names` and the bytes, and builds the environment inside, one closure for all files of a space (T2); a call may not return, and what follows for the command, for the order of check and write, for the periodic check and for the end of the daemon (T3). The notes for 221, 222, 223 and 300 refer to it, and the note for 222 no longer says to call in place. D2 and section 5.2 point to it. Section 15 says how the questions grow and gives the figure for a `PATH` of 30 folders. The new case 117 holds that the closure of T2 compiles against the real types |
| 3 (P2): case 105 and X1 | Both now speak of the direct dependencies: `cargo tree -p pero-preflight -e normal --depth 1` lists the crate and exactly `pero-config`, `pero-contracts` and `pero-workflow`. What `pero-config` brings with it after 136 is not looked at |
| 4 (P3): a cut answer and 016 B27 | K2 says it in one sentence, the note for 152 and 153 repeats it, section 12 hands the clause for B27 to the contracts owner with 025, and says what layer 2 answers until then: every command, at most 101 findings, M19 whenever something was cut. New case 116 |
| 5 (P3): the cut removes the reason first | The program word goes through `Q` in M6 to M11, and in M7, M8, M9, M17 and M18 the reason and the cause stand before `{candidate}`, which is the one value without a bound of its own and now always stands last (F4, D19). The hint of M11 no longer repeats the word. New case 114 |
| 6 (P3): “nothing is there” | P4 and S3 name the error kind: `NotFound` is M6 or M16, every other kind M9 or M18. Cases 59 and 72 were already cases of it; case 59 says so now |
| 7 (P3): the hint for a file that cannot be run | P6 (2): the hint only when the file in the working directory has an execute permission; otherwise M10. Case 49: `plain.sh` now gives `NOPATH` |
| 8 (P3): what a caller learns, and a format character | (a) to (c) are in D20, in A17 and in the entry of A17 in `docs/open-questions.md`. (d) `B` also replaces U+202A to U+202E and U+2066 to U+2069 (section 5.1, F4, A13); the helper checks it; new case 115, and unit case 107 has more characters |
| 9 (P3): gaps in the notes | (a) the note for 201; (b) the note for 302 and 232, with the order of a deploy; (c) the note for 200 on an empty `path`; (d) one sentence in D20 on why the two functions take no `Admitted` |
| 10 (P3): small points of the test cases | (a) case 46 says that the file is written once; (b) the helper that makes the case folder checks that `t` is made of plain characters; (c) cases 86 and 114 name the need for names of 200 characters; (d) asks for nothing |
| 11 (P3): notes for 223 | L4 (a probe gets the parameters with their defaults, and 223 decides the variables of a run with 200; A16 follows), L6 (the finding of a probe that was not started names the bound), L8 (the place of 117 serves the gate too), L9 (the quoted line has a bound and passes `B`; how far the mask reaches) |

### What changed, by number

- **Decisions:** D2 (its last sentence), D19, D20.
- **Section 5.1:** `B` replaces nine more code points: U+202A to U+202E and U+2066 to U+2069. Section 5.2: one sentence added after the code block; no item changed.
- **Statements:** K2 (one sentence added), P4 (1 and 2), P6 (2), S3 (1 and 2), F4, F5, X1.
- **Messages:** M6 and M10 (the word in quotes, through `Q`), M7, M8, M9 (the word in quotes; the reason and the cause before the path), M11 (the text of the hint), M17 and M18 (the reason and the cause before the path).
- **Sections:** 8 (L4, L6, L8, L9), 9 (the last two findings of the example), 12 (the split as the board has it; the clause for B27; the wrapper follow-up), 13 (the rule T1 to T4; the notes for 221, 222, 223, 117, 200, 201, 300, 152 and 153, 302 and 232, the main session), 14 (A2, A13, A16, A17), 15 (how the questions grow).
- **Conventions of the test cases:** the case folder (the check of `t`), the short forms `NOPATH` and `HINT`, causes (a cause can stand in the middle), “Every answer”, three more names of characters.
- **Cases whose expected texts changed.** The program word in quotes, in M6, M10 and M11: 7, 8, 9, 10, 12, 37, 38, 42, 45, 47, 49, 51, 52, 53, 54, 56, 60, 61, 63, 65, 66, 81, 82, 83, 84, 87, 91; of these, 9 and 10 take their texts from case 8, and 82 and 84 from `STEPS`. M8, with the word in quotes and the path last: 7, 44, 46, 57. M7: 58, 60, 62. M9: 59, 64. M17: 71, 80. M18: 72. The hint: 49, whose second value is now `NOPATH`, and 52.
- **Cases changed otherwise:** 46 (the start), 59 (names the error kind), 75 (names the exception of the helper, and checks F5 too), 86 (a note), 88 (the helper), 105 (the command and what it shows), 107 (kind U, more characters). The table of statements at the end has the new cases and one new row, for section 5.2 and T2.
- **New cases:** 113 (messages that end with a value), 114 (long words and the cut), 115 (a format character), 116 (a cut answer keeps every command), 117 (the closure on another thread). All kind A. They stand in the groups they belong to, so 117 follows case 4 and 113 to 116 follow case 89.
- **Count:** 117 cases: 105 of kind A (1 to 100, 113 to 117), 3 of kind R (101, 103, 104), 3 of kind C (102, 105, 106), 6 of kind U (107 to 112).

### What was run

A second throwaway implementation, `target/design2-220/proto/`: the library of iteration 1 with the changed rules (535 lines), and three test files that compare. `tests/cases.rs` and `tests/more.rs` started as copies of the files in which design review 1 typed the cases from `test-cases.md` (`target/dr1-220/probe/tests/`); their expected texts were rewritten to the messages of design 2, and the helper of “Every answer” asserts in both. `tests/new.rs` is mine: the cases that the review had not typed (1, 3, 15, 62, 80, 100 and two rows of 97), the new cases 113 to 117, and the measurements.

A correction to the notes of iteration 1: they said that every expected value of kind A came from a run. The scenes of iteration 1 mostly printed and did not compare, and the cases 1, 3 and 100 were not run at all. In this iteration every case of kind A is a test that compares its texts, and all of them pass.

| Command, in `target/design2-220/proto` | Result | Output |
| --- | --- | --- |
| `cargo test --offline --no-run` | built | `build1.log` |
| `cargo test --offline`, first round | 13 of `cases.rs` passed; one test of `more.rs` failed, as it had to: the reviewer's printing test for a working directory `v1.` met the helper that now asserts. It became case 113, which sets the exception | `test1.log` |
| the same after that | 29 passed | `test2.log` |
| the same with case 15 and the rest of case 97 added | 30 passed: 13, 6 and 11 | `test3.log` |
| `cargo test --offline --release --test new cost_of_a_long_path` | 1,000 steps, 2,000 words, a `PATH` of 30 folders: 90 ms when no folder holds the programs, 86 ms when the last one does; 100 files of 5 steps through layers 1 and 2: 7.5 ms. In the debug build: 110 ms for both, and 51 ms | `cost-release.log`, `test2.log` |
| `cargo tree --offline -e normal --depth 1`, and the same with `-p pero-preflight` in the worktree | the form of the listing that X1 and case 105 expect. For the prototype: the line of the crate and three more, `pero-config`, `pero-contracts` and `pero-workflow`. For `pero-preflight`, which is still empty: the line of the crate alone | `tree1.log`, `tree2.log` |
| `cargo clean --manifest-path target/design2-220/proto/Cargo.toml` | removed the build output of the prototype, 603 MiB | `clean1.log` |
| `pgrep -fl "proto220"` at the end | no process | `pgrep1.log` |

The cases 31, 47 and 64 ran, as an ordinary user. The only process that a test started is `mkfifo`, in the cases 62 and 80; the program that case 67 writes was never started. No workflow command, no wrapper and no `pero` was started, nothing ran as the user id 0, and no signal was sent. Every command ran under a time limit with its output in a file.

Not run: anything on Linux; `scripts/check.sh`, because no tracked file outside the task folder and `docs/open-questions.md` differs from main; a network volume and a volume that hangs, so T3 is reasoned from the rules of Tokio (a blocking thread is not cancelled; `LocalRuntime::shutdown_background` exists in the version of the workspace, 1.55) and from what 140 measured for its lookups, not measured here.

### Leftovers

`target/design2-220/` in the task worktree, ignored by git: the sources of the second prototype (`proto/Cargo.toml`, `proto/Cargo.lock`, `proto/src/lib.rs`, three files in `proto/tests/`), the two lists of the shell words under `sh/`, the logs named above, and four files of the last proofreading (`status1.log` and three `diff-*.log`). Its build output was cleared with `cargo clean`. `target/design1-220/` and the reviewer's `target/dr1-220/` are as they were; nothing in them was changed. All three can only be removed with `rm` and go with the worktree. No process is left.
