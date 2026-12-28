Verdict: approved

# 130-config-main: code review 1

Reviewed at 07b200f: the local diff `git diff origin/main...HEAD`, with main at 6bc7175, which the merge commit fd301da already brought into the branch. The product code is commit d985270: `crates/pero-config/` and `Cargo.lock`. Read against `spec.md` (design iteration 2), `test-cases.md`, `design-review-2.md`, the sections “Daemon supervision”, “Layout on disk and configuration”, “Cleanup and retention”, “Environments” and “Resources and concurrency” of `docs/concept.md`, and `CLAUDE.md` of this worktree.

Open: 0 P0, 0 P1, 0 P2, 7 P3.

The code does what the specification says, statement by statement. `scripts/check.sh` is green, the frozen acceptance tests are unchanged and all 62 pass, and no rule of `CLAUDE.md` is broken. The seven findings are minor and go to the backlog: five are gaps in the tests that the mutants found or that reading found, and two are about the wording of the specification. None of them is a fault of the code as it is.

## Findings

### 1. P3: no test checks that a control character is reported before a `..` component

- **Where:** `crates/pero-config/src/value.rs:26` (the code, which is right) and its tests at `value.rs:95` and `value.rs:119`; `tests/acceptance/tests/config_main/iteration2.rs:190`.
- **Reference:** V2 (“Refused, in this order”); test case 70 (“the value with the line feed is `ControlCharacter`: the order of V2”).
- **What is wrong:** the value of the frozen test, `/a/..` followed by a line feed, has no `..` component: its last component is `..` with the line feed. A check that reports `..` before a control character passes all 81 tests of the crate (mutant V2c). A unit test with a value that has both, such as `/a/../b` with a line feed in it, closes the gap; the value of case 70 is for the next specification review.

### 2. P3: the replaced control characters in the message of `FileTooLarge` are not tested

- **Where:** `crates/pero-config/src/error.rs:43`; the unit test at `error.rs:240`.
- **Reference:** section 5.5 (“`{file}`, in every variant”); G5.
- **What is wrong:** `FileTooLarge` that writes its file as it is passes all tests (mutant G5g). Case 74 covers `Read`, `File`, `FileNotUtf8`, `NotAFile`, `FilePathNotUtf8`, `UnknownVariable` and the origin of a value, and the unit test builds `NotAFile` only. The unit test can build every variant that writes `{file}`.

### 3. P3: the exact names `PERO_CONFIG` and `HOME` of the environment are not tested

- **Where:** `crates/pero-config/src/environment.rs:61`; the unit test at `environment.rs:75`.
- **Reference:** E1 (“keeps a pair when its name is `PERO_CONFIG`, is `HOME`, or starts with `PERO_DAEMON_` … and drops every other pair”).
- **What is wrong:** a filter that keeps every name that starts with `HOME` or with `PERO_CONFIG`, such as `HOMEBREW_PREFIX` or `PERO_CONFIG_X`, passes all tests (mutants E1g and E1h). No name in a test starts with `HOME` or with `PERO_CONFIG` without being that name. Two more names in the unit test close it.

### 4. P3: the bound of the read is guarded by review only

- **Where:** `crates/pero-config/src/file.rs:46` to `file.rs:51`.
- **Reference:** P7 (“reads at most `MAX_FILE_BYTES + 1` bytes”); G4; test case 75.
- **What is wrong:** with `take(u64::MAX)` in place of `take(MAX_FILE_BYTES + 1)` every test passes (mutant P7a), because the size check after the read gives the same result for every file that a test may write. Case 75 leaves the bound to the reviewer, and it is there today. A later change of this function can lose it without a red test. A private function that reads from any `impl Read`, tested with a reader in memory that counts what is asked of it and fails beyond the bound, would guard it without a device.

### 5. P3: nothing ties a row of `SETTINGS` to the code that reads its variable

- **Where:** `crates/pero-config/src/settings.rs:85`; `crates/pero-config/src/load.rs:351` (`unknown_variable`, which asks the table) and `load.rs:365` (`env_values`, which lists the settings by hand); the same ten names again in `file.rs:16`, `load.rs:217`, `load.rs:232` and `load.rs:289`.
- **Reference:** E2; D20; D26 (“A name that is accepted and ignored would let a person write an access rule that nothing enforces”); section 10, the note for every later task of this crate.
- **What is wrong:** a later task that adds a row to `SETTINGS` and forgets the line in `env_values` gets a variable that is accepted and silently ignored, and no test fails. A unit test over all rows closes it: each variable set to a value that every kind refuses, such as one control character, must give `ConfigError::Value` with the name of that row.

### 6. P3: F4 does not say which 64 bits; an integer from 2^63 to 2^64 − 1 is reported as `File`

- **Where:** `crates/pero-config/src/file.rs:22` and `file.rs:25` (`Spanned<i64>`).
- **Reference:** F4 (“An integer that does not fit 64 bits is refused; which of the two errors reports it is not fixed”); V4 (“any other integer is `NotACount`”); test case 57.
- **What is wrong:** `max_steps = 9223372036854775807` is `ConfigError::Value` with `NotACount`, and `max_steps = 9223372036854775808` is `ConfigError::File` with the message ``invalid value: integer `9223372036854775808`, expected i64``. The second number fits 64 bits without a sign, so by the letter F4 does not cover it. An integer of TOML has 64 bits with a sign, and case 57 takes `i64::MAX` as the largest one, so the reading of the code is sound; the words “64 bits with a sign” in F4 would close it. For the next specification review, not for the developer.

### 7. P3: U+2028 and U+2029 are written as they are in a path, a name and the message of the reader

- **Where:** `crates/pero-config/src/error.rs:229` (`one_line`); `crates/pero-config/src/file.rs:71`.
- **Reference:** G5 (“one line without a control character”); section 5.5; F3.
- **What is wrong:** the code keeps the specification to the letter: the two characters are no control characters by `char::is_control`. A key written as `"a\u2028b"` gives a message that holds the character U+2028 itself, while `{value:?}` writes it as an escape. Some terminals and log viewers break a line there. If “one line” is to hold for them too, the three texts of section 5.5 and `message` replace these two characters as well. For the next specification review.

## Answers to the points of the main session

1. **The frozen tests.** `git diff --exit-code 95ad9f95a4260fb577b2d3b33a4f12580b8cf188 HEAD -- tests/acceptance/tests/config_main/` prints nothing. Against that commit `tests/acceptance/Cargo.toml` has exactly one added line, `pero-state = { workspace = true }`, the change of main; against main it has exactly one added line, `pero-config = { workspace = true }`. On the branch only 95ad9f9 (step 2a) and the merge fd301da touch `tests/acceptance/`; the commit of the developer, d985270, changes `crates/pero-config/**`, `Cargo.lock` and `notes.md` and nothing else. The 62 tests pass, in `scripts/check.sh`, alone, and on one thread. Nothing in the code is bent to a test: no branch exists for a value of a test, and the one freedom that the code uses, F4, is the subject of point 5.
2. **The order of the settings.** `gather` checks the file, then the variables, and returns `from_env.over(from_file)`; `Values::over` names all ten settings, and both loads put the default last. The mutants R1a to R1h and M6 to M8, which turn the order or lose one source for one setting, all fail a test; case 14 sets each of the ten variables alone over the full file. The five names of the skeleton and their variables are those of `crates/pero/src/settings.rs`, which the branch does not touch.
3. **The main file.** `file::read` asks `std::fs::metadata` once, which follows links and does not wait on a named pipe; anything but a regular file is `NotAFile` and is not opened; then one `File::open` and one read through `take(MAX_FILE_BYTES + 1)`. These are the only three calls to the file system in the product code. A folder, `/dev/null`, a socket and a named pipe on a path that stays what it is are refused at once: case 72 ends with the whole test binary in 0.06 seconds. The order of P5 is kept: the size before the content.
   The gap between the question and the open is not closed, as P6 allows. What a path does that is swapped in that moment, read from the code and tried with `File::open` on macOS:
   - A device that never ends: the read stops after 1 048 577 bytes and the load returns `FileTooLarge`. The buffer grows to about 2 MiB at most. Nothing can fill the process.
   - A folder: the open succeeds, the read fails with “Is a directory”, and the load returns `Read`.
   - A socket: the open fails, `Read`.
   - A named pipe without a writer: the open waits, which design review 2, finding 2, accepts. With a writer the read ends with the writer or after 1 048 577 bytes.
   - A terminal or another device that waits for input: the read waits, and is still bounded.

   Nothing is written, nothing panics, and no input reads more than the bound. Finding 4 is about keeping that bound under test.
4. **The overlap rules.** `holds` is `Path::starts_with`, which compares components: a `/` at the end, a repeated `/` and a `.` do not count, and `/srv/pero/data2` is not inside `/srv/pero/data`. `check_path` refuses `..` for a root and for the socket from both sources, and `home` uses the same check, so a `HOME` with `..` gives no home folder. O1 compares the spaces root and then the apps root; O4 the spaces root, the apps root and then the data root, the last one only by “is or holds”. The default socket cannot be refused: if `<data root>/pero.sock` overlapped the spaces root or the apps root, the data root itself would overlap that root, and O1 returns first; and the data root cannot lie inside its own `pero.sock`. All 22 mutants of the two checks fail a test.
5. **Errors and messages.** Every error names what is wrong and where: the file with the line and the column (`File`, and `Value` with an origin in the file), the variable (`Value` with an origin in a variable, `UnknownVariable`, `NoHome`), what named the path (`FilePathNotUtf8`), or the two paths and the setting (`Overlap`, `SocketOverlap`). The chain is one line without a control character for every input that was tried: beyond the tests, 43 faulty files of this review. `{file}`, `{path}` and `{variable}` go through one function that writes U+FFFD for a control character, and the fields keep the text as it was given. The messages of section 5.5 are the texts of the specification, in lower case and without a full stop.
   - Nothing that could be a secret is repeated beyond the specification. An unknown key or table is reported by its name, never with its value. An unknown variable is reported by its name only. A text that is not TOML, such as a string that is not closed, a value without quotes or a key that comes twice, is reported without the text. What is repeated is the value of a known setting: by `ValueError`, in quotes, and by the reader for a string, a number or a boolean of the wrong type, such as ``invalid type: string "8", expected i64``. F3 asks for the message of the reader, and no setting of this task is a secret.
   - **`max_steps = 99999999999999999999` as `ConfigError::File`: sound.** F4 leaves the variant open and case 26 takes both. The error has the place of the value, line 1 and column 13, and the message ``invalid type: integer `99999999999999999999` as i128, expected i64``, which names the number. An integer that fits `i64` and is no count is `Value` with `NotACount`, as V4 says, up to `i64::MAX` and down to `i64::MIN`. The one unclear range is finding 6.
   - Read from the code and not a finding: a message can be as long as the file allows, because `ValueError` repeats a refused value whole, as section 5.5 writes it. A root of a megabyte that does not start with `/` gives one line of a megabyte.
6. **The environment as a value.** `std::env` stands in one documentation comment and nowhere else in the crate; case 55 scans for it. The unit tests build `Environment::new` from pairs; the only thing that asks the process for anything is `tempfile`, for the folder of temporary files. The check for unknown variables is in `gather`, which both loads call, so it holds for every command. `PERO_TEST_CLOCK` does not start with `PERO_DAEMON_` and is dropped by `Environment::new`; `PERO_CONFIG` is kept by its exact name and is never looked at as a setting (case 34).
7. **The cases of kind U.** Each test checks its case.
   - Case 56, `file::tests::place_counts_lines_from_line_feeds_and_columns_in_characters`: the offset 0; the second line after a line with `ü`, where the column starts at 1 again; before and after `ü` on one line, one column apart; `\r\n` line ends; the length of the text and offsets past it. The mutants F3a to F3d and F3k fail it, and F3c, a column that counts bytes, fails only it.
   - Case 57, `value::tests::every_control_character_is_refused_in_a_path_and_in_a_text`: all 65 control characters, for a path and for a text, and before the missing `/`. `value::tests::the_limits_of_a_count_are_exact`: `u32::MAX` and one more as a text and as an integer, `i64::MIN` with the value `-9223372036854775808`, and `i64::MAX`.
   - Case 58, `load::tests::the_socket_name_is_joined_to_a_data_root_without_its_last_slashes`: `/d`, `/d/`, `/d//` and `/`. `load::tests::the_home_folder_loses_its_last_slashes`: `/`, `//` and `/h/`.
8. **The rules of the workspace.** Outside the tests there is no `unwrap`, `expect` or `panic`, no indexing, no `unsafe`, no `cfg(target_os)`, no printing, no `static`, no `async` and no Tokio. The errors are `thiserror` enums without `#[non_exhaustive]`. `FileSettings`, the one type read from a file, has `#[serde(deny_unknown_fields)]`. The two times are `Option<pero_contracts::Duration>`. Paths are `String`; a root in a variable that is not UTF-8 is `ValueError::NotUtf8`, a file that is not UTF-8 is `FileNotUtf8`, and a `HOME` that is not UTF-8 gives no home folder. Every public item has a documentation comment: the crate builds with `-W missing_docs` and its documentation with `-D warnings`. The crate root exports exactly the 19 names of sections 5.4 and 5.5, and no module is public.
   - **One load, measured** in a release build on this Mac: without a file 0.9 microseconds; with the file of section 5.2 about 24 microseconds, most of it the three system calls; with a file at the bound of 1 048 576 bytes 0.7 to 1.5 milliseconds. The process that made one load at the bound peaked 1.3 to 3.4 MB above the one that read no file. A deep nesting of a megabyte of `[` or of dotted keys ends with the reader's “max recursion depth met”, not with a crash. So the load is far below anything that the lightness budget notices.
9. **`Cargo.lock`.** Against main: the line `"pero-config"` in the list of `pero-acceptance`, and the dependency list of `pero-config` (`pero-contracts`, `serde`, `tempfile`, `thiserror`, `toml`). No package is new. `cargo tree -p pero-config --edges normal --depth 1` shows `pero-contracts`, `serde`, `thiserror` and `toml`, each with `workspace = true` in the manifest, which is that of section 8.
10. **The checks** are in the next section.
11. **The mutants** are in the section after it.

## Checks

Run on macOS 27.3 with the toolchain 1.101.0, at 07b200f with a clean tree, each under `timeout 900`. The outputs are in `target/review-130-c1/`.

| Check | Result |
| --- | --- |
| `scripts/check.sh` | Exit 0. 39 test results, 932 tests passed, none failed: `config_main` 62, the unit tests of `pero-config` 19, `state_runs` 76, `skeleton` 43 |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning |
| `cargo build --workspace --locked` | Exit 0, no warning |
| `cargo test -p pero-config --locked` | Exit 0, 19 passed |
| `cargo test -p pero-acceptance --locked --test config_main`, and again with `--test-threads=1` | 62 passed both times, in 0.06 and 0.18 seconds |
| `git diff --name-only origin/main HEAD` | Only files that section 9 of the specification lists |

Nothing ran on Linux. The linter for the Linux target type-checks the whole crate there; case 72 and the cases with a device, a socket and file names with control characters first run on Linux in GitHub Actions.

## Mutants

161 deliberate faults, one at a time, in a scratch copy of the sources under `target/review-130-c1/mut/`, never in `crates/`. Each ran against the 19 unit tests and the 62 frozen tests, built in place. The mutant that opens a named pipe ran against case 72 only: the test failed when the watchdog ended it after 60.02 seconds, the run ended by itself and left no process. No mutant read a device without the bound, started a process or sent a signal.

- **156 fail a test:** 84 fail both suites, 70 only the acceptance tests, and 2 only the unit tests (a column that counts bytes; only ASCII control characters replaced in a path).
- **0 do not compile.**
- **5 pass unnoticed:**

| Mutant | The fault | Statement | Finding |
| --- | --- | --- | --- |
| V2c | In an absolute path a `..` component is reported before a control character | V2 | 1 |
| G5g | `FileTooLarge` writes its file with the control characters | Section 5.5, G5 | 2 |
| E1g | A name that starts with `PERO_CONFIG` is kept in the environment | E1 | 3 |
| E1h | A name that starts with `HOME` is kept in the environment | E1 | 3 |
| P7a | The read has no bound; the size is checked after the whole file was read | P7, G4 | 4 |

The list of the mutants with the tests that each fails is `target/review-130-c1/mutants/results.tsv`, and the faults themselves are in `target/review-130-c1/mutants.py`.

## Leftovers

Everything is below `target/review-130-c1/` in the task worktree, 6 MB, ignored by git, and goes with the next `cargo clean` there: the outputs of the checks, the scratch workspace `mut/` with the copy of the sources and a probe program, the runner `mutants.py` with its logs, and three files of a megabyte each in `bench/`. The two scratch build folders were removed with `cargo clean --manifest-path target/review-130-c1/mut/Cargo.toml` and `cargo clean --target-dir target/review-130-c1/td`. Nothing was written outside the worktree except temporary folders of `tempfile`, which removed themselves. No process is left, and nothing needs `rm`.
