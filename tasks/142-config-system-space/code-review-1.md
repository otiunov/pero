Verdict: approved

# 142-config-system-space: code review 1

Code review, iteration 1. Reviewed: the local diff of the branch `task/142-config-system-space` at `124e24c` (development 1) against main `1b86457`, which the branch holds. The diff has the three files of `crates/pero-config/src/` (`system.rs` new, `spaces.rs`, `lib.rs`), the task folder, 19 lines of `docs/open-questions.md` from the design step, and the eleven files of the frozen target `tests/acceptance/tests/config_system_space/`. Nothing else.

No finding at the level P0, P1 or P2. Five notes at the level P3 for the backlog.

## 1. Findings

### P0, P1, P2

None.

### P3 (backlog)

- **R1 (P3). Three comments of `Config` are no longer exact, in a file that the task may not open.** `crates/pero-config/src/load.rs:187-188` (`Config::timezone`: “Whether the zone exists is asked by `Spaces::load`”), `:193-194` (`Config::schedules_on`: “in a space that does not say”) and `:199` (`Config::vars`: “the variables that every space has”). Reference: specification D8 (“reads `Spaces::load` and `Spaces::add_system`”), V6, V2; L3, which limits the task to three files; design review 1, F5, which leaves the decision to this review. Leaving the file alone is right for this task. The follow-up that the developer proposes in `notes.md` is worth a small task of `pero-config`, comments only, and it should take the comment of `Config::timezone` as the third; 138 does not touch that file.
- **R2 (P3). The insertion leaves the list of spaces with room for about as many spaces again.** `crates/pero-config/src/spaces.rs:220`: the list has exactly its length as capacity after a load, so `Vec::insert` grows it to twice that. Measured in a scratch test: a `Space` is 296 bytes, and (length, capacity) goes from (3, 3) to (4, 6), from (20, 20) to (21, 40) and from (100, 100) to (101, 200). An idle daemon with 100 spaces keeps about 29 KB that it never uses. Reference: specification, section 8 (“Afterwards: one `Space` more”), D16; `CLAUDE.md`, lightness budget. Far below the budget; `reserve_exact(1)` in front of the insertion would make the sentence of section 8 exact.
- **R3 (P3). The check of the variables keeps a second map for the length of the call.** `crates/pero-config/src/system.rs:127` and `:146`: `places` holds a clone of every key with the place of its first pair, beside the map of the values. Reference: specification, section 8 (“one copy of the pairs into a map”). The map is dropped at the return and has a handful of entries with the values of 231; the developer names it in `notes.md`. The first place is needed for the refusal only and could be found there by a search of the pairs.
- **R4 (P3). Three unit tests cannot tell some wrong values from the right ones, and two names promise a little more than the test shows.** `crates/pero-config/src/spaces.rs:1153`: the configuration has the zone `UTC`, a value without outer spaces, no secret in a command and a non-empty list for each kind, so a zone fixed to `UTC`, a trimmed value, sorted secrets and commands of the main file taken for an empty list pass it (faults 46, 36, 57 and 56 of section 6); the comparison of `ignored()` at `:1218` has no ignored folder to compare (fault 65). `crates/pero-config/src/spaces.rs:1224`: the name that is refused is one that a space has, so a space left behind under a new name is not seen (fault 64). `crates/pero-config/src/system.rs:398`: the texts of `NotSystem`, `AlreadyAdded` and `UnknownTimeZone` are not compared (faults 72 to 74). `crates/pero-config/src/system.rs:292` is named “every control character” and tries six; `:446` compares every answer with the rule written in the expressions of the code. Reference: specification V2, V4, V7, A3, C2, C9; `CLAUDE.md`, “Tests”. Every one of these is held by a frozen case (3, 8, 11, 17, 19, 26, 27, 35 and 2), so nothing is open; no change is asked.
- **R5 (P3). Two statements are held by the unit tests of the developer alone.** A control character that is not ASCII in a `workdir` (C8; fault 34 fails `no_text_makes_a_check_panic` and no frozen case), and two equal commands next to each other in one list (V7; fault 76 fails the unit test at `crates/pero-config/src/spaces.rs:1153` and no frozen case: frozen case 10 has its repeated command apart). Reference: specification C8, V7; `test-cases.md`, cases 10 and 24. The frozen tests are not changed for it; a later review of the target may add the two values.

## 2. The ten points of the main session

1. **The values of the space.** Held, by reading `crates/pero-config/src/spaces.rs:200-219` and by the runs. One struct expression sets every member from the origin of the table of 5.2: the name passed; `file`, `parent`, `folder` and `secrets_file` are `None`; `managed_by` is `ManagedBy::Api`; `access` is an empty map; `vars` is the map that `system::vars` made of the pairs and nothing else; the two lists are clones of the two lists passed; `apps_roots` is one text, `config.apps_root()`; `timezone` is `config.timezone()`; `pools` has one entry for every pool of `config`, owned by the daemon, through the merged helper `pool`; `schedules_on` is the literal `true`. Nothing of `config.vars()`, `config.notify_failed()`, `config.notify_recovered()`, `config.schedules_on()` or `config.administrators()` is read. R2 to R8 of 231 hold. Faults 35 to 58, 76 and 78 change one value each, and each fails a test.
2. **The refusals and their order.** Held. The order in the code is the one of C1: the name (`:180`), the binary search whose `Ok` is `AlreadyAdded` (`:183`), the zone (`:189`), `system::vars` (`:194`, for each pair the key, the repeat, the value), the failed list (`:195`), the recovered list (`:196`). The place of a command comes from `enumerate` over its own list (`crates/pero-config/src/system.rs:155`), from 0. The value is unchanged after every error: the one write of the function is the `insert` at `:220`, behind the last `?`, and nothing in front of it touches `self`. Faults 1 to 26, 28 to 32, 63, 64 and 69 drop or move a refusal, miscount a place or leave something behind, and each fails a test.
3. **Secrets.** No secret value can reach a text: a command carries the names of its secrets only, and the check does not look at them (`crates/pero-config/src/system.rs:168-187`, assumption A2 of the specification; fault 81 fails `nothing_else_of_a_command_is_looked_at` and eleven frozen cases). The new code writes no log line and prints nothing. A variable value that the caller passes does end up in an error text: `VarValue` carries the whole value and prints it quoted, and so do `UnknownTimeZone` and `WorkdirControlCharacter` with their texts. That is exactly what section 4 and C7 ask, and a variable is not a secret by the concept (“Secrets”). `Debug` of `SystemValues` prints the values and the secret names, no secret value. With the arguments of the daemon no such refusal can come (231, V4).
4. **`Spaces::load` unchanged.** Held. The diff of `spaces.rs` has two import lines, the comment of `Spaces`, the method `add_system` behind `ignored()`, one sentence of the comment of `managed_by`, and tests at the end of the test module. `Spaces::load`, `zone_exists`, `pool`, `space`, `get`, `all` and every other function are byte for byte those of main, and no visibility is wider. `Spaces` has the same three members and the same derives. A caller that never calls `add_system` sees no difference; the eight frozen targets of `pero-config` are unchanged and green.
5. **Access.** Held, and the task changes nothing in `pero-access`. `crates/pero-access/src/map.rs:126-137`: an owner and an identity of `[administrators]` are administrators, and an administrator has the level `administrator` in every space of the map; `:148-173`: anybody without a level, and any space that the map does not hold, is `NotVisible`. An empty `access()` gives the space no grant, so only those two kinds reach it. The frozen cases 30 to 32 really show it: case 30 builds the map from `all()` with nothing added by hand and compares it with the hand-built one, and asks an administrator by name, one by a group and an owner at every level; case 31 asks a member, a reader and a stranger, and the listing; case 32 asks a map built in front of the addition. Fault 42 (an access entry) fails case 30.
6. **Code rules.** Held. Two error enums with `thiserror`, named `…Error`, not `#[non_exhaustive]`, with the failing value in the fields and `#[source]` on `VarKey.source` and `Command.source`, as section 4 has them letter for letter; every message starts in lower case and has no full stop. No `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, indexing, print, `log`, `std::fs`, environment, clock, `unsafe` or `cfg(target_os)` in the new code outside the tests. The 25 added lines that name `unwrap()` are all in test code: 22 in `spaces.rs` at line 1108 and below (the test module starts at 854), 3 in `system.rs` at 205, 313 and 354 (its test module starts at 189); no `.expect(` and no `panic!` is added. No global state, no new dependency, no manifest or lock file change. Maps are `BTreeMap`; `SystemValues` is no contract type, and its form is the one of D3.
7. **The unit tests.** Each does what its name says, with the two small reservations of R4. Thirteen tests; 82 faults seeded by this review in a scratch copy; every fault fails at least one test. The unit tests catch 73, the frozen target 80. Section 6 has the table.
8. **The readings of the developer.** All four are allowed. The body of `add_system` stands in `spaces.rs`: section 7 leaves that to the developer, and it keeps L4 without its exception. F5 left alone: L3 allows no fourth file (R1). The reworded sentence of the paragraph of 131 in `crates/pero-config/src/lib.rs:11-13`: reading case 44 asks that no sentence of the crate documentation still says that every space has a file or a folder, and `lib.rs` is a file of the task. Unit case 38 is held through `add_system` on loaded spaces, and unit case 40 compares every answer with the rule, which is more than C10 asks and not against it.
9. **Lightness.** No file is read and no folder is listed; at most one question to `jiff`, through the merged `zone_exists`. Per call: the new `Space` with its copies, as section 8 lists them; the second map of R3, dropped at the return; and one growth of the list of spaces, which copies the list once by memory and no space by `clone` (R2). No clone of the whole set. An idle daemon holds one `Space` more and the spare capacity of R2.
10. **Shape and size.** Nothing of 300 (no call at a start, no log line), of 232, of 138 (none of `links.rs`, `secrets.rs`, `sources.rs`, `workdir.rs`, `error.rs` is touched) or of 210 is built. `system.rs` has 187 lines of product code with its comments, `add_system` 73 with its comment; the rest of the 843 added lines of the crate are tests and documentation.

## 3. The statements of the specification

- **A1 to A7.** Held. One space more after an `Ok` (`insert`); `get` finds it because the place is the one of the binary search that `get` uses; nothing else is written; the derives of `Spaces` and `Space` give A4; A5 and A6 by point 2; the function keeps nothing (no static, no member).
- **V1 to V9.** Held, by point 1. V9: the function reads the `config` of the call and does not compare it with anything.
- **C1 to C10.** Held, by point 2. C8: `check_command` looks at `run.is_empty()`, at `workdir` for the empty text and for `char::is_control`, and at `timeout`, in this order, and at nothing else. C9: the texts are those of section 4; a value, a zone and a working directory are written with `{:?}`, which escapes every control character, and the text of a refused key is the one of the contracts, which quotes it too. C10: no panic path; the place of a binary search is at most the length, which `insert` takes.
- **N1 to N6.** Held: nothing of the load, of the reserved name or of the constant is changed, and the crate has no other way to a `Space`.
- **X1 to X5.** Not behaviour of this diff; they hold with the merged crates as the frozen cases 28 to 37 show, and they pass.
- **L1 to L5.** Held. L1: the export line has the three types and no other; `vars` and `check_commands` are `pub(crate)`. L5: the four comments say what the statement lists.
- **T1 to T7.** The unit tests work in temporary folders of `tempfile`; the roots `/x/apps` and `/x/data` are made-up texts that nothing opens, as in the merged tests of the file. No network, no real time, no process, no secret value.

## 4. Reading and command cases

| Case | Result |
| --- | --- |
| 41 | Held by reading: see point 6 and L2 |
| 42 | Held: `git diff --name-status` has the three files of the crate; the load path is unchanged; no merged error type is touched |
| 43 | Held: the public items added are `SystemValues`, `SystemSpaceError`, `SystemCommandError` and `Spaces::add_system` |
| 44 | Held: the comments of `Spaces`, `Space::managed_by` and `add_system`, the new paragraph, and the reworded sentence of the paragraph of 131 |
| 45 | Held: point 1 |
| 46 | Held: only new files below `tests/acceptance/tests/config_system_space/`; no line of them has `pero_exe`, `get_program`, `get_envs`, `current_exe`, `Command::` or `process::` |
| 47 | `case_67` alone passed, then `scripts/check.sh` passed (macOS) |
| 48 | The eight frozen targets passed inside the check (42, 3, 20, 62, 31, 64, 60 and 72 tests), and their diff against main is empty |
| 49 | `cargo test -p pero-config`: 141 passed; the linter ran over the workspace inside the check |
| 50 | For the integration tester. Here: three runs on macOS, 37 passed each |
| 51 | Empty |

The freeze: `git diff --exit-code 2a5b459 HEAD -- tests/acceptance/tests/config_system_space` is empty, and no other file under `tests/acceptance/` differs from main. The development commit touches the three files of the crate and `notes.md`, and its message has no co-author line.

## 5. The unit tests

Labels for the table of section 6.

| Label | Test | File |
| --- | --- | --- |
| S1 | `the_default_values_are_empty` | `system.rs` |
| S2 | `the_pairs_become_one_entry_each_whatever_their_order` | `system.rs` |
| S3 | `a_pair_is_checked_for_its_key_then_for_a_repeat_then_for_its_value` | `system.rs` |
| S4 | `every_control_character_of_a_value_is_refused` | `system.rs` |
| S5 | `a_thousand_pairs_pass_and_one_more_that_repeats_the_first_key_is_refused` (case 39) | `system.rs` |
| S6 | `a_command_is_checked_for_run_then_workdir_then_timeout` | `system.rs` |
| S7 | `nothing_else_of_a_command_is_looked_at` | `system.rs` |
| S8 | `a_refused_command_is_named_by_its_list_and_its_place_in_that_list` | `system.rs` |
| S9 | `the_chain_of_a_refusal_is_one_line_in_the_words_of_the_specification` | `system.rs` |
| S10 | `no_text_makes_a_check_panic` (case 40) | `system.rs` |
| P1 | `the_system_space_takes_its_place_in_an_empty_list_at_the_end_and_at_the_start` (case 38) | `spaces.rs` |
| P2 | `the_system_space_has_the_fixed_values_the_passed_ones_and_those_of_the_configuration` | `spaces.rs` |
| P3 | `a_refused_addition_changes_nothing_and_the_checks_have_one_order` | `spaces.rs` |

None restates the implementation in a way that would hide a fault: the values are written out, and only S10 uses the rule as its oracle, beside tests that pin the same rule with fixed values. Every test fails for at least one seeded fault, so none is empty.

## 6. Seeded faults

82 faults, numbered 1 to 83 (27 is not used), in a scratch copy of the tree at `124e24c`, in the product code of `system.rs` and `spaces.rs` alone. Each is switched on at run time, so one build serves all, and the tests of the copy are those of the branch. Each fault ran against the 141 unit tests of the crate and against the frozen target `config_system_space`, in a Linux container. Without a fault the copy passes both.

Result: every fault fails at least one test. The unit tests catch 73 of 82 (not 36, 46, 56, 57, 64, 65, 72, 73 and 74: R4). The frozen target catches 80 of 82 (not 34 and 76: R5). No fault passes both.

| # | Fault | Unit tests that fail | Frozen cases that fail |
| --- | --- | --- | --- |
| 1 | Every name is taken | P3 | 17 |
| 2 | A second call adds a second space | P3 | 16 |
| 3 | A second call replaces the space | P3 | 16 |
| 4 | The zone is not asked | P3 | 18 |
| 5 | A key that is no name is passed over | P3 S3 S9 S10 | 20 23 25 |
| 6 | Of a repeated key the last pair wins | S3 S5 S9 S10 | 21 23 |
| 7 | Of a repeated key the first pair wins | S3 S5 S9 S10 | 21 23 |
| 8 | The value is not checked | S3 S4 S9 S10 | 22 23 |
| 9 | No list of commands is checked | P3 | 24 25 |
| 10 | The failed list is not checked | P3 | 24 25 |
| 11 | The recovered list is not checked | P3 | 24 |
| 12 | `EmptyRun` dropped | P3 S6 S10 | 24 25 |
| 13 | `EmptyWorkdir` dropped | S6 S10 | 24 25 |
| 14 | `WorkdirControlCharacter` dropped | S6 S9 S10 | 24 25 |
| 15 | `NoTimeout` dropped | P3 S6 S8 S9 S10 | 24 25 |
| 16 | `ZeroTimeout` dropped | S6 S10 | 24 25 |
| 17 | Whether the space is there, in front of the name | P3 | 17 |
| 18 | The zone in front of whether the space is there | P3 | 16 |
| 19 | The zone behind the variables | P3 | 18 |
| 20 | The zone last | P3 | 18 |
| 21 | The commands in front of the variables | P3 | 25 |
| 22 | The recovered list in front of the failed list | P3 | 25 |
| 23 | The value in front of the repeat | S3 | 23 |
| 24 | All keys, then all values | S3 | 23 |
| 25 | `workdir` in front of `run` | S6 | 25 |
| 26 | `timeout` in front of `workdir` | S6 | 25 |
| 28 | A place of the second list counted over both lists | P3 | 24 |
| 29 | The place of a variable counted from 1 | P3 S3 S4 S5 S9 | 20 21 22 23 25 |
| 30 | The place of a command counted from 1 | P3 S8 S9 | 24 25 |
| 31 | `first` and `place` exchanged | S3 S5 S9 | 21 23 |
| 32 | The other list is named | P3 S8 S9 | 24 25 |
| 33 | A value: only ASCII control characters refused | S4 S10 | 22 |
| 34 | A `workdir`: only ASCII control characters refused | S10 | none |
| 35 | The empty value refused | P2 S2 S4 S10 | 03 05 08 14 15 16 22 28 29 30 31 |
| 36 | A value trimmed when it is stored | none | 03 08 14 16 |
| 37 | Folder-managed | P2 | 03 33 |
| 38 | A space file | P2 | 03 |
| 39 | A folder | P2 | 03 27 |
| 40 | A parent | P2 | 03 |
| 41 | A secrets file | P2 | 03 28 |
| 42 | An access entry | P2 | 03 30 |
| 43 | No apps root | P2 | 03 13 33 34 35 36 37 |
| 44 | The apps root twice | P2 | 03 13 33 |
| 45 | The apps root with a slash at its end | P2 | 03 13 33 |
| 46 | The zone `UTC`, whatever the configuration says | none | 03 16 19 |
| 47 | `schedules_on` from the configuration | P2 | 03 06 |
| 48 | `schedules_on` false | P2 | 03 06 |
| 49 | The variables of the main file joined | P2 | 03 09 14 16 33 34 37 |
| 50 | The variables of the main file win | P2 | 03 09 14 16 33 34 37 |
| 51 | No pool | P2 | 03 12 13 33 |
| 52 | The pools owned by the space | P2 | 03 12 13 33 |
| 53 | A limit one too high | P2 | 03 12 13 33 |
| 54 | The two lists exchanged | P2 | 03 10 11 16 26 33 34 |
| 55 | The commands of the main file appended | P2 | 03 11 16 33 34 35 36 37 |
| 56 | The commands of the main file where none is passed | none | 11 35 |
| 57 | The secrets of a command sorted, each once | none | 26 |
| 58 | A repeated command kept once | P2 | 10 |
| 59 | The space at the end of the list | P1 | 03 04 05 06 09 11 12 13 14 15 16 29 |
| 60 | The space at the start of the list | P1 P2 P3 | 03 04 06 09 11 12 13 14 15 16 27 29 |
| 61 | In front of the first name that begins with `sys` | P1 | 04 |
| 62 | Behind the last name that begins with `system` | P1 | 04 |
| 63 | A half-added space: put in in front of the checks and left there by a refusal | P3 | 20 21 22 23 24 25 |
| 64 | A refused other name leaves a space of that name | none | 17 |
| 65 | An accepted call empties `ignored()` | none | 27 |
| 66 | An accepted call changes the other spaces | P2 | 05 06 |
| 67 | An accepted call changes `files_folder()` | P2 | 05 |
| 68 | “Already added” kept for the process and not read from the value | P1 P2 P3 | 34 of the 37 (all but 01, 02 and 32) |
| 69 | A second call is refused and takes the space away | P3 | 16 |
| 70 | The value of `VarValue` written without quotes | S9 S10 | 02 22 |
| 71 | The working directory written without quotes | S9 S10 | 02 |
| 72 | The zone written without quotes | none | 02 |
| 73 | A full stop at the end of `AlreadyAdded` | none | 02 |
| 74 | `NotSystem` starts in upper case | none | 02 |
| 75 | `SystemValues::default()` is not empty | S1 | 01 06 |
| 76 | Two equal commands next to each other kept once | P2 | none |
| 77 | The list written in its `Debug` form | S9 | 02 |
| 78 | Only the first command of a list kept | P2 | 03 10 16 26 |
| 79 | A `run` with a control character refused | S7 S10 | 03 05 14 15 16 26 28 29 30 31 |
| 80 | A `workdir` that starts with `/` refused | S7 S10 | 26 |
| 81 | A command that names a secret refused | S7 | 03 05 10 14 15 16 26 28 29 30 31 |
| 82 | A `workdir` that starts with `./` refused | S7 S10 | 03 05 10 14 15 16 26 28 29 30 31 |
| 83 | A value that is not ASCII refused | S2 S4 S10 | 08 22 |

Not seeded: a missing `#[source]`, which the derive does not let a run switch. It is held by reading, and frozen case 2 compares the chain of every `Command` value and of the `VarKey` value.

## 7. What was run and what was not

macOS, the tracked tree of the worktree:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh` under a time limit of 50 minutes: exit code 0, “all checks passed”; 95 test targets, 4 598 tests passed, none failed, none ignored. It holds the dashboard checks, the formatting, the linter with `-D warnings`, the build and every test. Inside it: the unit tests of `pero-config` 141 passed; `config_system_space` 37 passed; the eight frozen targets of `pero-config` passed.
- `cargo test -p pero-acceptance --test config_system_space` twice more: 37 passed each time, the cases 36 and 37 among them.
- The scratch copy without a fault: the unit tests of `pero-config` 141 passed. Two faults (28 and 63) against the unit tests: the same one test fails as on Linux. One scratch test that prints the size of a `Space` and the capacity of the list (R2).

Linux, two runs of one container `pero-linux-cr1-142` (`docker run --rm --init`, `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), the scratch copy read-only at `/src`, the build in `/tgt/u142c/t` of the volume `pero-linux-target-137`, `/t` as the temporary folder, builds and tests as an ordinary user:

- `case_67` alone and first, in both runs: 1 passed.
- The scratch copy without a fault: the unit tests 141 passed, four times; `config_system_space` 37 passed, six times, case 37 with a real wrapper.
- The 82 faults of section 6, each against the unit tests and the frozen target.
- No process named `pero` was left, and the home folder of the user had no `.pero`.

Housekeeping: the home folder of the machine had no `.pero` at the start and at the end; no wrapper process was left; the worktree is clean apart from this file; the free disk space was 87 GiB in front of the first build and 82 GiB in front of the last container run.

Not run, not verified:

- `scripts/check.sh` as a whole on Linux, and the formatting and the linter on Linux by this review; the check on GitHub runs them when the task is published.
- The tracked tree itself on Linux: the Linux runs used the scratch copy with every fault off, which differs from the branch in the fault switches of two files alone.
- The eight frozen targets of `pero-config` on Linux.
- The faults on macOS, except two against the unit tests.
- A daemon, and everything that section 6 of the specification asks of 300.
- Case 19 on a machine without a time zone database.
- `cargo doc`: the links of the new comments were read, not built.
- The trial merge with main: taken from the main session; the branch holds main `1b86457`.

## 8. Notes for later tasks

- **300.** Section 6 of the specification, whole: the name built once; `add_system` directly behind `Spaces::load` and in front of `EnvFileSecrets::new`, the access map and the value that the engine shares; on an `Err` one line at the level error with the chain, which is one line by C9, and which says that the daemon runs without its system space and that no cleanup runs; `ensure_built_in` is then skipped. The chain of a `VarValue` holds the value of a variable, which is no secret. The hand insertion into the grants (133) and the hand-built `TargetSpace` (221) are superseded.
- **210.** `schedules_on()` and `timezone()` are read from each `Space` of `all()`, never from the `Config`: the system space answers `true` also on a daemon whose setting is `false`.
- **232.** Nothing from this task. The notes of 231 stand.
- **138.** The two tasks meet in `crates/pero-config/src/lib.rs` alone: a module line, an export line and one paragraph at the end of the crate documentation. Whoever merges second keeps both paragraphs. `src/load.rs` of R1 is no file of 138.
- **Backlog.** R1 as a comment-only task of `pero-config`; R2 and R3 as one small change of `add_system` and `system::vars`, if anybody opens the file again; R5 for a later review of the frozen target.

## 9. Left on disk, and slips

Removable only with `rm`, so it stays, for the person; all of it below `target/`, which git ignores:

- `target/cr1-142/src.tar` (29 MB): the tree at `124e24c`.
- `target/cr1-142/copy/` (31 MB): the scratch copy with the seeded faults, each under a comment that says so, one scratch test, and the two scripts of the container runs.
- `target/cr1-142/out/` (ten logs, under 1 MB).
- In the volume `pero-linux-target-137`: the empty folder `/tgt/u142c`.

The build folder of this review on the Mac and the one in the volume were cleared with `cargo clean`. The worktree’s own `target/debug` was used by the check and is not cleared.

Slips: none known. No command was refused; no `rm`, no push, no branch switch, no process stopped, no `pero` binary started by hand; no tracked file but this one was changed. Two early commands printed more than the tool shows and their output was stored outside the worktree; it was not opened, and the commands were repeated in a narrower form.
