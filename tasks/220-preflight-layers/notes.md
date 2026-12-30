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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 2 (approved in `design-review-2.md`), before development. The implementation does not exist: `crates/pero-preflight` is an empty library. Neither prototype of the design nor the reviewers' scratch was read.

**The tests have never run against an implementation.** What ran is listed under “What was checked”.

### The merge of main

The branch stood on main 29ab853. `git merge origin/main` (18f3b9d) merged cleanly into the commit 58a6401, before anything was written. The line of this task in `tests/acceptance/Cargo.toml` stands beside the lines that main added.

### Files to freeze

All under `tests/acceptance/`:

- `Cargo.toml`: one line added under `[dev-dependencies]`, `pero-preflight = { workspace = true }`. No existing line changed.
- `tests/preflight_layers/main.rs`, new: the rules of the target and the list of its modules.
- `tests/preflight_layers/support.rs`, new: the conventions of `test-cases.md` (the case folder, `ENV`, the texts `BASE`, `FULL`, `LISTS`, `NAMES` and `STEPS`, the short forms, the helper of “Every answer”, a case that does not run, waiting).
- `tests/preflight_layers/surface.rs`, `passing.rs`, `commands.rs`, `names.rs`, `workdirs.rs`, `program_words.rs`, `bare_words.rs`, `slash_words.rs`, `probe.rs`, `result_check.rs`, `order.rs`, `report.rs`, `general.rs`, all new: the tests.

No helper under `tests/acceptance/src/` changed, and no file of another task. Of the harness of 020 the target uses `wait_for` alone.

Outside `tests/acceptance/`, one line: `Cargo.lock` has the edge `pero-preflight` in the dependencies of `pero-acceptance`, which Cargo wrote for the manifest line, as section 11 of the specification names it (“the one edge that it adds to `Cargo.lock`”). Without it no command with `--locked` runs. It is no file of the freeze.

### The cases

105 cases of kind A, counted in `test-cases.md`: 1 to 100 and 113 to 117. One test each, 105 tests; the number in a test name is the case. Not mine: 101, 103, 104 (kind R), 102, 105, 106 (kind C), 107 to 112 (kind U). **No case of kind A is left out.**

| File | Tests |
| --- | --- |
| `surface.rs` | `case_1_the_public_items_are_at_the_crate_root`, `case_2_the_types_and_the_signatures_are_those_of_the_specification`, `case_3_of_takes_the_environment_of_a_space_from_the_configuration`, `case_4_passed_is_true_exactly_when_there_is_no_finding`, `case_117_a_closure_on_another_thread_answers_as_a_call_in_place` |
| `passing.rs` | `case_5_the_base_workflow_passes`, `case_6_a_workflow_that_uses_everything_passes`, `case_7_the_example_of_the_specification` |
| `commands.rs` | `case_8_the_commands_of_an_extended_workflow_and_their_keys`, `case_9_in_the_mode_replace_the_default_commands_are_no_commands`, `case_10_a_workflow_without_a_notify_block_extends`, `case_11_replace_with_no_command_of_its_own`, `case_12_in_an_extended_list_the_commands_of_the_workflow_come_first`, `case_13_a_default_command_is_looked_at_like_a_command_of_the_workflow` |
| `names.rs` | `case_14_every_name_that_the_space_does_not_have`, `case_15_only_the_names_that_are_missing`, `case_16_secret_names_that_cannot_be_read_give_one_finding`, `case_17_the_error_is_not_reported_when_no_command_names_a_secret`, `case_18_the_message_is_the_chain_of_the_error`, `case_19_a_default_command_counts_unless_the_mode_is_replace`, `case_20_every_entry_of_secrets_gives_a_finding`, `case_21_no_value_of_a_variable_and_no_member_of_a_pool_changes_an_answer` |
| `workdirs.rs` | `case_22_no_working_directory_is_the_first_apps_root_that_exists`, `case_23_a_folder_of_the_first_apps_root`, `case_24_a_folder_of_the_second_apps_root`, `case_25_a_folder_of_no_apps_root`, `case_26_a_folder_of_the_source`, `case_27_a_folder_that_the_source_does_not_have`, `case_28_a_dot_is_the_source_root`, `case_29_an_absolute_path_is_refused`, `case_30_what_resolve_workdir_refuses_is_a_finding`, `case_31_a_folder_that_cannot_be_entered`, `case_32_a_source_path_without_a_source_root`, `case_33_no_apps_root`, `case_34_no_apps_root_that_exists`, `case_35_a_link_is_followed_and_not_resolved_in_the_text`, `case_36_the_answer_is_the_answer_of_resolve_workdir` |
| `program_words.rs` | `case_37_the_first_word_is_the_program`, `case_38_plain_words_that_are_no_shell_words`, `case_39_texts_whose_first_word_does_not_stand_alone`, `case_40_words_that_are_no_program_and_characters_that_are_not_plain`, `case_41_the_shell_words_are_never_looked_up`, `case_42_a_shell_word_is_the_whole_word_only` |
| `bare_words.rs` | `case_43_a_later_entry_of_the_path`, `case_44_a_file_without_an_execute_permission_does_not_end_the_search`, `case_45_a_folder_and_links_in_the_path`, `case_46_one_execute_permission_for_anybody_is_enough`, `case_47_an_entry_that_cannot_be_searched_is_passed_over`, `case_48_entries_that_name_nothing_a_file_or_end_with_a_slash`, `case_49_a_word_that_is_only_in_the_working_directory`, `case_50_entries_that_are_empty_or_not_absolute_are_the_working_directory`, `case_51_a_relative_entry_is_relative_to_the_folder_of_the_command`, `case_52_the_hint_is_for_the_folder_of_each_command`, `case_53_the_place_of_a_relative_entry_depends_on_the_folder`, `case_54_a_command_that_names_the_secret_path_gets_no_lookup_of_a_bare_word` |
| `slash_words.rs` | `case_55_a_file_with_an_execute_permission_under_the_working_directory`, `case_56_nothing_is_at_the_candidate`, `case_57_a_file_without_an_execute_permission`, `case_58_a_folder_is_not_a_regular_file`, `case_59_a_path_below_a_regular_file_cannot_be_looked_at`, `case_60_a_word_that_starts_with_a_slash_is_looked_at_as_it_is_written`, `case_61_links_are_followed`, `case_62_a_named_pipe_is_not_a_regular_file_and_is_not_opened`, `case_63_without_a_working_directory_the_first_apps_root_that_exists`, `case_64_a_folder_that_cannot_be_searched` |
| `probe.rs` | `case_65_the_program_of_a_probe_is_checked_like_that_of_run`, `case_66_the_first_word_of_a_probe`, `case_67_nothing_of_a_workflow_is_ever_run`, `case_68_what_depends_on_a_folder_that_is_not_there_is_not_looked_at` |
| `result_check.rs` | `case_69_a_schema_that_is_a_regular_file`, `case_70_a_schema_that_is_not_there`, `case_71_a_schema_that_is_a_folder`, `case_72_a_schema_below_a_regular_file_cannot_be_looked_at`, `case_73_an_empty_path`, `case_74_an_absolute_path`, `case_75_a_parent_component_is_a_whole_part_of_the_path`, `case_76_a_control_character_is_judged_before_the_other_rules`, `case_77_the_path_is_quoted_and_cut_and_a_refused_schema_is_not_looked_for`, `case_78_the_mode_of_a_schema_and_the_result_file_are_not_looked_at`, `case_79_links_are_followed`, `case_80_a_named_pipe_is_not_a_regular_file_and_is_not_opened` |
| `order.rs` | `case_81_the_order_of_the_findings_of_one_command`, `case_82_one_hundred_findings_are_not_cut`, `case_83_one_finding_more_is_cut_and_says_so_first`, `case_84_the_general_findings_stand_before_the_cut`, `case_85_more_general_findings_than_the_bound`, `case_86_a_message_is_cut_to_303_characters`, `case_87_no_control_character_reaches_a_message`, `case_88_every_answer_keeps_the_rules_of_a_message`, `case_89_the_same_check_gives_the_same_answer`, `case_113_a_message_that_ends_with_a_value_ends_as_the_value_ends`, `case_114_the_cut_removes_the_end_of_a_path_and_never_the_reason`, `case_115_a_format_character_that_reorders_text_is_replaced_in_a_path`, `case_116_a_cut_answer_keeps_every_command` |
| `report.rs` | `case_90_a_file_that_passes_both_layers`, `case_91_a_file_that_fails_layer_2`, `case_92_a_file_that_fails_layer_1_is_not_held_against_the_environment`, `case_93_bytes_that_do_not_read`, `case_94_layer_2_runs_only_when_layer_1_found_nothing`, `case_95_the_report_never_has_the_probe_layer`, `case_96_the_refusal_stays_under_the_bound_of_an_api_message` |
| `general.rs` | `case_97_no_workflow_value_makes_the_check_panic`, `case_98_a_root_that_is_not_absolute_is_a_value_like_any_other`, `case_99_a_folder_that_ends_with_a_slash_gets_no_second_one`, `case_100_the_check_changes_nothing_on_the_disk` |

### What had to be read into the cases

Nothing contradicts the specification, and no expected value is mine: 117 of the string literals of the tests stand word for word in `test-cases.md` or `spec.md`, and the others are texts that a case gives by a rule (“the same text with the key `c`”, “with `<t>` in the place of `/srv/pero`”). These points are readings, for the reviewer of the freeze:

1. **Cases 31, 47 and 64, “does not run as the user id 0”.** As the test cases say: a folder of the mode `0o000` in a temporary folder of its own is listed; when the listing succeeds, the line `preflight_layers: case N did not run: the user is not stopped by permissions` goes directly to `std::io::stderr()` and the test ends as passed. One thing is added, by the rule that a case which cannot run where it must run fails: the test passes itself over only when `pero_platform::current_uid()` is 0. For any other user whom a mode does not stop it fails with a line that names the volume of the temporary folder, as the frozen tests of 134 do. `test-cases.md` writes “when the listing succeeds (the user id 0)”, so the two are the same wherever modes are kept.
2. **The case folder.** Beside the check that `test-cases.md` names (starts with `/`, plain characters only), the helper refuses a `t` that ends with `/`, has a part `..` or has more than 150 characters, each with a line that says so. The last is finding 6 (c) of design review 2: case 114 expects a start of a message that holds `t`.
3. **Case 88, “every case of this file”.** The helper of “Every answer” runs inside every test, in `Scene::check`, `support::check` and `Scene::check_file`. The test of case 88 itself holds it against seven workflows and four files that together give a finding of every kind of text (names, a chain of 132, a chain of 134, the rows of a program and of a result check, a cut message, a cut list, findings of layer 1). The scenes of that one test are mine; they compare no text, they only ask that each gives a finding and that the helper holds.
4. **The helper on answers of `check_file`.** The four checks of the messages run on every answer of `check_file` too, also when its findings are those of layer 1 (cases 92 to 94; design review 2 ran exactly that). The check of the layer (F1) runs on answers of `check_environment` only.
5. **Cases 3 and 117, the configuration.** The case leaves the paths open. The main file has `path = "/opt/x:/bin"`; the roots come from the environment value, as in the tests of 131; the space `archive` has the folder `<t>/spaces/archive` and the space file `<t>/spaces.d/archive.toml` with the apps root `<t>/apps-archive`, the variable `REGION`, the pool `db` and one command for each notification. The two apps roots lie under `t` and are not made, so the calls of case 117 ask the file system about nothing outside the temporary folder.
6. **Case 98, the second and the third part.** They change `source_root` of `ENV` and nothing else: `apps_roots` is `OWN` and `MAIN` again, because a case names the fields that it sets otherwise.
7. **Where a case names a part of an answer, a few tests hold more of it, each by a statement of the specification:** case 13, second part, the whole list of commands (K2, W1); case 36, no finding where `resolve_workdir` answers `Ok` (W1, P5); case 7 and case 83, the layer of the findings (F1); case 94, that the list of findings is not empty (R2, R3); case 96, that `refusal()` is `Some`; case 100, the four findings of the scene of case 8 and that both texts pass layer 1; case 116, the key of every command (K1). Where a case gives findings and no commands, the test compares no commands.
8. **Cases 62 and 80.** The thread calls `check_environment` itself and sends the answer; the helper of “Every answer” runs on the answer after `wait_for` returned, so a broken rule of a message is reported as that and not as a thread that ended.

### What the tests do and do not do

- Every test works in a `tempfile::TempDir` that it made, and creates nothing outside it. The paths outside it that a function under test is asked about are `/bin/sh`, `/usr` and `/nonexistent-220/tool` (cases 60, 61, 99; case 99 with the roots `/` and `/bin`).
- No network, no clock, no sleep, no runtime. The one wait is `wait_for` of the harness in the cases 62 and 80, whose watchdog only ends a failing test.
- The only process a test starts is `mkfifo` (cases 62 and 80), which ends at once; `status()` collects it. Case 117 starts one thread and joins it. No signal is sent.
- No program of a workflow is run. Case 67 writes a script that would create `<t>/ran` and looks for that file after `check_environment` and after `check_file`. Case 100 records every entry under `t` (kind, size, mode, modification time) before and after.
- A folder whose permissions a test takes away is held by a guard that sets `0o755` again, also when the test fails in between; the test checks the answer only after that.
- No `todo!`, `unimplemented!` or `unreachable!`: a failure of a helper is a `panic!` with a message that names what failed. Nothing is printed with `println!`, `eprintln!` or `dbg!`; the one line a test writes is the “did not run” line, with `writeln!` to `std::io::stderr()`.

### What was checked

All in the task worktree, each command under a time limit, the output under `target/acc-220/`.

| What | Result | Output |
| --- | --- | --- |
| `cargo metadata --offline`, then with `--locked` | The manifest parses; `Cargo.lock` got the one edge | `metadata.err`, `metadata2.err` |
| `cargo fmt --all -- --check` | Passes | `fmt6.log` |
| `cargo build --workspace --all-targets --locked --offline --keep-going` | Fails in one unit only, `pero-acceptance` (test "preflight_layers"), with 12 errors: 5 `E0432` (unresolved imports of `pero_preflight`) and 7 `E0425` (cannot find `CheckEnvironment`, `EnvironmentCheck`, `FileReport`, `check_environment`, `check_file`, `MAX_FINDINGS`, `MESSAGE_CHARS` in the crate `pero_preflight`). Every other target of the workspace builds: the second and third run compile nothing else and name no other unit | `build-all1.log` to `build-all3.log` |
| `cargo clippy --workspace --all-targets --locked --offline --keep-going -- -D warnings` | The same 12 errors in the same unit and nothing else | `clippy-all1.log` |
| `scripts/check.sh` | The dashboard steps and the formatting pass; the linter step stops at the same 12 errors. The build and test steps are not reached | `check1.log` |
| The test target against a stub of section 5.2 | See below | `typecheck-*.log` |
| The string literals of the tests against `test-cases.md` and `spec.md` | 117 stand there word for word; the 60 others are YAML texts of the cases, texts built by a rule of a case, and messages of the tests themselves; each was read | `literals.py` |

**The stub.** So that a wrong name or type does not cost a review round, the target was compiled outside the workspace against a stub that I wrote from section 5.2 alone: the three types, the two constants, `CheckEnvironment::of` as V1 words it, `check_environment` that answers with no finding and no command, and `check_file` that calls `pero_workflow::check_bytes` and answers by R1 to R3 with that empty layer 2. It is `target/acc-220/typecheck/` (a package of its own with a test target whose path is the frozen `main.rs`; nothing of the repository is copied). It is no implementation and decides no expected value. With it:

- the target compiles without a warning, and `cargo clippy --tests -- -D warnings` with the `clippy.toml` of the workspace is clean (`typecheck-clippy3.log`);
- `cargo test` runs 105 tests: 85 fail and 20 pass (`typecheck-run4.log`). Every failure is an assertion on the answer of the empty stub, none is a panic of a test's own setup: every YAML text of the cases passes layer 1 (the text of case 94 fails it, as the case wants), the configuration of the cases 3 and 117 loads, `mkfifo` runs, and the three permission cases ran as an ordinary user and gave their modes back. The 20 that pass are the cases whose whole expectation an answer without findings meets (1, 2, 3, 17, 39, 40, 41, 43, 48, 50, 55, 67, 69, 78, 89, 92, 93, 94, 95, 117). That says nothing about `pero-preflight`.

Not run: any test against an implementation; anything on Linux; the permission cases as the user id 0; the build and test steps of `scripts/check.sh`.

### Leftovers

Nothing in the source tree. Under `target/acc-220/` of the task worktree, ignored by git: the logs named above, `literals.py`, `tests.txt`, `table.txt`, two drafts of this section, `metadata.json`, and the stub package `typecheck/` (two manifests, a lock file, two source files). The build output of the workspace and of the stub package lies in `target/debug` of the worktree, where the developer's build will reuse most of it; `cargo clean` removes it. `scripts/check.sh` created `crates/pero-dashboard/ui/node_modules` and `dist`, both ignored by git, as every run of the check does. All of it goes with the worktree. No process is left: `pgrep -fl "preflight_layers|mkfifo|acc220"` shows none.

## Development 1

Development, iteration 1: layer 2 and the report of layers 1 and 2, as `spec.md` of design 2 has them. Neither prototype of the design was read; they were gone with the `cargo clean` before this session.

### Files

- `crates/pero-preflight/Cargo.toml`: the dependencies `pero-config`, `pero-contracts`, `pero-workflow`, and `tempfile` for tests, each with `workspace = true` and no feature.
- `crates/pero-preflight/src/lib.rs`: the documentation of the crate (G5), the constants `MAX_FINDINGS` and `MESSAGE_CHARS`, `CheckEnvironment` with `of`, `EnvironmentCheck` with `passed`, `FileReport`, and `check_file` (R1 to R5).
- `crates/pero-preflight/src/environment.rs`: `check_environment`. The commands of K1, the names (N1 to N4), the working directories (W1), the programs (P4 to P6), the result check (S1, S3), the order and the cut (F2, F3).
- `crates/pero-preflight/src/word.rs`: the 78 shell words as a `const` array and `program_word`, the first word of a text and the rule P3, a function of the text alone.
- `crates/pero-preflight/src/text.rs`: `B` (`bounded`), `Q` (`quoted`), `rest`, `J` (`join`) and the chain of an error.
- `Cargo.lock`: the entry of `pero-preflight` gets its `dependencies` list, six lines: the opening and closing line and the four names `pero-config`, `pero-contracts`, `pero-workflow`, `tempfile`. No other line changed.

No manifest of another crate changed, and nothing under `tests/acceptance/`.

### Structure

`check_environment` builds the list of commands once, collects the general findings (N3, then N1) and the command findings in two lists, walks the commands in the order of K1 and for each asks in the order of F2, then joins the two lists through the cut of F3. Every message goes through `bounded` in the one function that makes a finding. The only calls into the file system are `std::fs::metadata` (in `ask` and in `schema`) and `pero_config::resolve_workdir`. Nothing is remembered within a call: the specification allows a memory for one call (section 15) and does not ask for it, so every command asks its own questions.

### Departures from the specification, and readings

- **None in behaviour.** No test and the specification disagreed: all 105 frozen tests passed at the first run against the code written from the specification.
- **`Cargo.lock`.** Section 11 speaks of "the three edges of `pero-preflight`"; X1 asks for `tempfile` under `[dev-dependencies]`, and Cargo writes that edge into the lock file too. So the entry has four names.
- **The mode of a file** is read with `std::os::unix::fs::PermissionsExt`, as `pero-config` does. That is `std`, not a difference between Linux and macOS, so no `cfg(target_os)` and no dependency on `pero-platform` was needed.
- **`Q`** is a copy of `pero_workflow::error::quoted`, which is `pub(crate)` there. Proposed task, level P3, not made here: one public home for `Q` (in `pero-workflow` or in the contracts), so that the two crates cannot drift apart.
- **`WorkdirError` of `pero-config`**: nothing was needed from it beyond its `Display` and `source()`. No change elsewhere is asked for by this task.
- **The documentation of the crate** says "a thread of its blocking pool" and does not name `tokio::task::spawn_blocking`, because the grep of case 102 allows the word `tokio` in no line outside a test module.
- **The index of a list entry** is `u32::try_from(index).unwrap_or(u32::MAX)`: a list longer than `u32::MAX` does not fit into memory, and the code may not panic.

### Unit tests

21, next to the code. Kind U: 107 (`bounded_cuts_…`), 108 (`quoted_is_…`), 109 (`rest_and_join`), 110 (`the_chain_joins_…`), 111 (`the_shell_words_are_the_78_…`, against the table of section 5.3 typed into the test), 112 (five tests in `word.rs`, the texts of the cases 37 to 41). Further: the bound of 303 characters, a `..` part, and nine tests of layer 2 in `environment.rs` (a program in the `PATH`, a bare word found nowhere with and without the advice, the secret `PATH`, a word with `/`, the order of the findings of one step, a folder that is not there, the order of an extended notification list, the cut as a function of two lists, `check_file` for a file that fails layer 1 and one that passes it). Each works in a `tempfile::TempDir` of its own and starts no process.

### What ran

All in the task worktree, each under a time limit, the output under `target/dev1-220/`. macOS 27.3, an ordinary user.

| Command | Result | Output |
| --- | --- | --- |
| `cargo clippy -p pero-preflight --all-targets --offline -- -D warnings` | clean; wrote the lock entry | `clippy1.log` |
| `cargo test -p pero-preflight --locked` | 21 passed (one round before failed on a workflow text of my own test that did not pass layer 1) | `unit2.log`, `unit3.log` |
| `cargo test -p pero-acceptance --locked --test preflight_layers` | 105 passed, at the first run | `acc1.log` |
| The test binary of `preflight_layers`, five times in a row | 105 passed each time | `acc-seq1.log` to `acc-seq5.log` |
| The same binary, four copies at once, three rounds | 105 passed in all twelve | `acc-par*.log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | clean | `clippy-linux.log` |
| `scripts/check.sh` | green: 2 992 tests passed in 77 test binaries, 0 failed, 0 ignored (main at 18f3b9d: 2 866; plus 105 and 21) | `check1.log` |
| `grep -rnE "std::(process\|env\|net\|thread)\|async fn\|tokio\|read_dir\|File::\|OpenOptions" crates/pero-preflight/src` (case 102) | no line | |
| `cargo tree -p pero-preflight -e normal --depth 1` (case 105) | the crate and `pero-config`, `pero-contracts`, `pero-workflow` | |
| `git diff --exit-code 05a9446 HEAD -- tests/acceptance/` | prints nothing | |

The cases 31, 47 and 64 ran in every run (no "did not run" line in any log) and gave their modes back: no temporary folder of a run was left behind. `platform_open` passed in the check. The harness race of `pero_exe()` did not show.

Not run: anything on Linux beyond the lint for the Linux target; the permission cases as the user id 0; a network volume.

### Leftovers

Nothing in the source tree. `target/dev1-220/` holds the logs named above; it is ignored by git and goes with the worktree or with `cargo clean`. No process is left.

## Publish

Publish, attempt 1. No product code, no test and no specification changed. macOS 27.3, an ordinary user; the output is under `target/publish-220/`.

- **Merge.** `git fetch origin`, then `git merge origin/main` (main at 9f969be, which gained 026, 160 and 023 since the base 18f3b9d): clean, no conflict, the merge commit is 810b74f.
- **Check.** `scripts/check.sh` on the merged tree: green at the first run, nothing rerun (`check1.log`). 3 082 tests passed, 0 failed, 0 ignored, in 63 lines that start with `test result: `, all `ok`. The target `preflight_layers`: `test result: ok. 105 passed; 0 failed; 0 ignored`. `platform_open` passed, as did `dashboard_ui`. (The count of 77 test binaries in "Development 1" came from a pattern that also matched the names of the tests of the module `result_check`; the same pattern gives 78 here.)
- **Linter for Linux.** `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean (`clippy-linux.log`).
- **Build.** `cargo build --workspace --locked`: passes (`build.log`).
- **Freeze.** `git diff --exit-code 05a9446 HEAD -- tests/acceptance/tests/preflight_layers/` prints nothing. Against origin/main the branch changes under `tests/acceptance/` only the 15 added files of `tests/preflight_layers/` and `Cargo.toml`, which gains the one line `pero-preflight = { workspace = true }` and loses none.
- **Files of the branch against origin/main**, 30: `Cargo.lock`; `crates/pero-preflight/` (`Cargo.toml`, `src/lib.rs`, and the new `src/environment.rs`, `src/text.rs`, `src/word.rs`); `docs/open-questions.md`; `tasks/220-preflight-layers/` (7 files); `tests/acceptance/` (the 16 above).
- **Leftovers.** Nothing in the source tree. `target/publish-220/` holds the logs named above and the body of the pull request; it is ignored by git and goes with the worktree or with `cargo clean`. No process is left.
