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
