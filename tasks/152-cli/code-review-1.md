Verdict: changes requested

# Code review 1 of 152-cli

Reviewed: the branch `task/152-cli` at `3b59c92`, as the local diff against main `e354354`. The product code is the change of `crates/pero-api` since the freeze of the acceptance tests at `1f4546d`: `src/cli/mod.rs`, `src/cli/daemon.rs`, `src/cli/text.rs`, seventeen added lines of `src/client.rs`, the crate comment of `src/lib.rs`, and the unit tests in `src/tests/cli_commands.rs`.

The code does what the specification says. I read it against every statement of section 6 and every rule of sections 5.1 to 5.8 and found no statement that it breaks: no P0 and no P1. `scripts/check.sh` is green. What blocks is on the tests: seven of 102 seeded faults pass every test, and four of them change what a person reads from an ordinary daemon. The fix is a handful of assertions in the unit tests of the crate; no product line has to change.

## Findings

**P2-1. Seven seeded faults pass every test of the task.** Each row is one fault that I seeded alone into a scratch copy; with it, the 54 frozen tests of the target `cli` and the 119 unit tests of `pero-api` all pass. The main session set the bar for this review: a seeded fault that breaks a statement and survives is at least a P2 on the tests. The first four rows are visible with answers that an ordinary daemon gives; the last three need an answer that a daemon which keeps the contract does not give, or a build that names another version text.

| Fault | Where | What the fault does | Statement it breaks | Why no test sees it |
| --- | --- | --- | --- | --- |
| 112 | `crates/pero-api/src/cli/daemon.rs:284-287` | An administrator does not count for `R`. | `spec.md`, 5.7 (“the level `member` or `administrator`”), RL5 | No test compares the line of a reload without entries for an administrator of a folder-managed space. `tests/acceptance/tests/cli/reload_empty.rs` has members and readers only. `crates/pero-api/src/tests/cli_commands.rs:417-433` has exactly that answer (`STATUS`, line 95) and counts the write without comparing the text. With the fault an administrator who reloads when nothing changed reads `no space was reloaded: you are a member of no space that is managed through its folder`. |
| 72 | `crates/pero-api/src/cli/daemon.rs:114-128` | Only the pools of the first space that has one are written. | `spec.md`, 5.5, part 5 (“one row for each pool of each space”), ST2 | Every status body of the tests has pools in at most one space (`tests/acceptance/tests/cli/status.rs:23`, `crates/pero-api/src/tests/cli_commands.rs:95`). With the fault the pools of a second space are missing without a word. |
| 73 | `crates/pero-api/src/cli/daemon.rs:114-128` | The spaces that have pools are written in the opposite order. | `spec.md`, 5.5, part 5 (“the spaces in the order of the answer”) | The same gap: no body with pools in two spaces. |
| 44 | `crates/pero-api/src/cli/mod.rs:160` | The two versions count as equal when the text of the daemon starts with `VERSION`. | `spec.md`, V3 (“not equal to `VERSION`, as texts”) | The other version of every case is `9.9.9-other`, which differs in its first character. No case has a version that differs from `VERSION` only at its end; `0.1.1` against a daemon `0.1.10` is such a pair. |
| 67 | `crates/pero-api/src/cli/daemon.rs:82-98` | The rows of both tables are sorted by the name of the space. | `spec.md`, 5.5, parts 4 and 5 (“in the order of the answer”) | Every status body of the tests names its spaces in the order of their names. `DaemonStatus::new` sorts them so, and a daemon that builds its answer with it shows no difference; the statement is about the answer as it comes. |
| 119 | `crates/pero-api/src/cli/daemon.rs:270-273` | `no accepted version` is written also for an accepted or removed entry that names a workflow and has no version. | `spec.md`, 5.7, part 4, last sentence (“An entry that has no version and is not of that last kind has no second part”) | No test has such an entry. By the contract the version is absent only with `rejected`, so no daemon gives one. Its sibling corner of design review 1, P3-7, a version without a workflow, got a unit test in development (`crates/pero-api/src/tests/cli_commands.rs:101-104`); this one did not. |
| 132 | `crates/pero-api/src/cli/mod.rs:32` | `VERSION` is another text than the version of the package. | `spec.md`, 5.1 (`VERSION` is `env!("CARGO_PKG_VERSION")`) | Every test takes `pero_api::cli::VERSION` itself, so any text passes. The fault shows only against a daemon that names the version of the package (see point 8). |

Closed when each of the seven fails a test under `crates/pero-api/src/tests/`; the frozen target stays as it is. One status body whose spaces are not in the order of their names and both have pools holds 67, 72 and 73; comparing the line at `cli_commands.rs:417-433` holds 112.

**P3-1. Until 166 the error line of `pero run` carries texts of the daemon as they come, and this task adds one.** `spec.md`, D9 and section 13; `crates/pero-api/src/cli/mod.rs:99-109` and `160-164`; `crates/pero/src/main.rs:244`. As specified, and so no fault of this task: the rule of D9 is about the writer of a command, and 166 writes the line of an error through `safe_text`. In a scratch build I found three texts that reach that line with unsafe characters: (a) the version text of the daemon inside `OtherVersion`, which is new with this task, because `pero run` now asks the version; (b) the name of a member that `serde_json` quotes in `unknown field`, inside `Unreadable` and `OtherVersion`; (c) the message of an `ApiError`, as before this task. Texts of names and of `invalid type` are written in their debug form and are safe. The developer notes name (a) only. For the design of 166: its cases should hold all three.

**P3-2. The unsafe set of 5.4 leaves characters that change what a terminal shows.** `spec.md`, 5.4; `crates/pero-api/src/cli/text.rs:13-23`. The code has exactly the 76 characters of the specification; this is for a later review of the set, which 220 shares. `safe_text` and the JSON line pass these unchanged, as specified: the bidirectional marks U+200E, U+200F and U+061C; the invisible format characters U+200B to U+200D, U+2060, U+FEFF, U+00AD, U+206A to U+206F and U+180E; the tag characters from U+E0001. None of them moves the cursor or clears the screen; they can hide or reorder what a person reads in a path or a message.

**P3-3. `Transport` still reaches no command in any test.** `spec.md`, E1; design review 1, P3-4. Neither the frozen target nor `crates/pero-api/src/tests/cli_commands.rs` has a command whose request is accepted and not answered. Backlog, as the design review said; point 8 names it for 166.

**P3-4. No empty line before the heading that follows the section of 152.** `docs/open-questions.md:1434-1435`. The last entry of `## 152-cli` is followed at once by `## 036-platform-walk-bound-macos-26`; main has an empty line before that heading.

## Rulings on the eight points

### 1. The three assertions beyond `test-cases.md`

Each is said by the sentence it names. No finding for specification review.

- **Case 2 refuses `-j`** (`tests/acceptance/tests/cli/arguments.rs:39`). `spec.md`, 5.1: “`OutputArgs` has no short option.” With G7 an option that does not exist is a wrong usage. Seeded fault 130 (a short option `-j`) fails case 2 and nothing else.
- **Case 39, part (c)** (`tests/acceptance/tests/cli/reload_empty.rs:99-109`). `spec.md`, 5.7: “when the command named a space, only that space can be in `R`.” The body has a folder-managed space with the caller as a member and names the API-managed one, so `R` is empty by that sentence. Seeded fault 111 (`R` ignores the named space) fails case 39 and nothing else: without part (c) it would survive.
- **`added_5_5_a_control_character_of_the_version_is_written_as_its_escape`** (`tests/acceptance/tests/cli/status.rs:158`). `spec.md`, 5.5, part 1: “The line `daemon version ` and `S(a.version)`”, and G3. Seeded fault 60 (the version without `S`) fails this test and nothing else.

### 2. Terminal safety

No text of an answer reaches the writer of a command with an unsafe character.

- A scratch test ran `safe_text` over every Unicode scalar value: it changes exactly the 76 characters of 5.4 and no other. The highest of them is U+2069, so the comment at `crates/pero-api/src/cli/text.rs:51` (“Every unsafe character is below U+10000”) is true and four digits are always enough. The JSON line of a value that holds every scalar value has no unsafe character, reads back as the same value, and differs from the text of `serde_json` only in the 44 characters that `serde_json` leaves, each as `\u` and four lower-case digits.
- Thirteen hostile texts (escape sequences with ESC, CSI, OSC and BEL; NUL, DEL and backspace; the C1 controls; carriage return, line feed and tab; U+2028 and U+2029; the overrides and isolates; bidirectional marks; invisible format characters; characters above U+FFFF; backslashes; an escape that is already written out; spaces at both ends) went through `status` (version, time zone), `vars` (values) and `reload` (file, and findings with and without a step key), with and without `--json`: one write each, no unsafe character in the bytes, the right number of lines, and the JSON reads back equal.
- Invalid UTF-8, overlong forms, surrogates and raw control bytes in a body never reach `safe_text`: the answer does not read, and the text of that error holds no byte of the body.
- Every other text that a command writes is a name of a validated type or a number, which cannot hold an unsafe character.
- Outside the set, and so unchanged: P3-2. A text with a space at its end gives a line that ends with a space outside a table, as the assumption that development recorded for design review P3-6 says.
- **The version text in `OtherVersion`:** within this task as specified (D9, section 13), and a hole until 166. It is one of three such texts: P3-1.

### 3. Secrets

- `pero secrets` writes the names of `SecretNamesResponse` and nothing else, with and without `--json`; the type holds a set of `SecretName` and no value.
- A body with a member `values`, with a map, or with objects in the place of the names does not read, and the line of that error does not hold the value.
- One path quotes a text of the body: a body that puts a value where a name belongs, such as `["KEY_A=…"]`, fails with the error of the name type of `pero-contracts`, which quotes the offending text. It needs a daemon that sends a secret value as a name, which no command of the API does. No finding for this task.
- `pero vars` writes values of variables, which the concept treats as not secret. No debug form of this slice is written anywhere: the crate has no log record and no printing macro.

### 4. One write and the exit codes

- Every command ends in one call of `emit` (`crates/pero-api/src/cli/mod.rs:175-180`), which is one `write_all` and writes nothing for an empty text. The seeded fault of step 2a, `run` in two writes, now fails `every_command_writes_once_or_not_at_all`.
- The library returns `Ok` or an error; the codes 0, 1 and 2 are those of the binary and nothing in the crate names another.
- `reload` writes first and returns `Rejected` exactly when the count of `rejected` entries is above zero (`crates/pero-api/src/cli/daemon.rs:201-210`); a failing writer gives `Output` and not `Rejected`. Faults 85 to 88, 115 and 116 are all caught.
- The reload without entries asks `daemon_status` through the same `ask`, so V2 to V5 hold for it; a failure of that request fails the command with nothing written (faults 108, 113 and 114 are caught), and with `--json` no second request is sent (fault 107).

### 5. The version check

- It runs in one place, `explain` (`crates/pero-api/src/cli/mod.rs:145-172`): after `Malformed`, and after an `ApiError` with `unknown_command` or `bad_request`; never after another code, `Connect`, `Request`, `Transport` or `Encode`. It is asked once, and nothing is sent after it.
- Another version gives `OtherVersion` with the text of 5.2; the same version or none gives `Unreadable` for a `Malformed` and the error itself otherwise. Faults 30 to 37 and 43 are caught; 44 survives (P2-1).
- `Client::daemon_version` (`crates/pero-api/src/client.rs:120-127`) is added lines only, sends `POST /v1/daemon_status` with `{}`, and gives `None` for a failed request, for a status other than 200, and for a body that `pero_contracts::api::daemon_version` does not read. Faults 50 to 52 are caught by `daemon_version_reads_the_version_of_a_200_answer_and_nothing_else`.

### 6. The rules of `CLAUDE.md`

- **Thin client.** The three files of `src/cli/` read no file, no environment variable and no clock, start no process, write no log record and know nothing of the layout; every request goes through the `Client`.
- **Printing and the top-level command.** No printing macro; every command writes to the writer it is given. The crate defines argument types and functions, and no subcommand enum.
- **Typed errors.** `CliError` is the enum of 5.2, text for text. `Unreadable` and `OtherVersion` keep their cause in a field and not as `#[source]`, as 5.2 says, and the reason is written beside them (`crates/pero-api/src/cli/mod.rs:87-88` and `98`): design review 1, P3-2, stays as it was ruled there.
- **`deny_unknown_fields`.** The slice reads no type of its own: every answer is a contract type, which rejects unknown fields.
- **Dependencies.** No manifest and no lock file changed in development.
- **Outside tests** there is no `unwrap`, `expect` or panic, no `unsafe`, no time and no sleep. The unit tests wait for no time, use sockets in temporary folders and no network.
- The change stays in `crates/pero-api` and in documents, and `git diff --exit-code 1f4546d HEAD -- tests/acceptance` exits 0.

### 7. Deliberate faults

102 faults, one at a time, in a scratch copy of the tree with its own build folder: 99 through a switch that one build reads at run time, 3 through an edit and a rebuild. Each ran against the frozen target `cli` and the unit tests of `pero-api`.

- **Caught: 95.** The frozen target catches 79 of them; 16 more are caught by the unit tests alone (3, 4, 7, 11, 12, 13, 14, 22, 26, 38, 41, 50, 51, 52, 116, 118).
- **Survivors: 7**, which are P2-1: 44, 67, 72, 73, 112, 119, 132.
- **Cases 65 to 67 of `test-cases.md`.** Fault 1 (`S` returns its text) fails cases 11, 20 and 26, the added test of 5.5 and a unit test. Fault 85 (a rejected reload returns `Ok`) fails cases 23, 24, 25, 26, 29 and 30 and a unit test. Fault 30 (the version check is skipped) fails cases 40 to 43, 45, 46 and 51, the case of design review P3-3 and a unit test. Each list holds the cases that `test-cases.md` names.
- **The three survivors of step 2a** each fail a unit test now: 22 (the width of a column in bytes) fails `a_table_counts_characters_and_ends_no_line_with_a_space`; 38 (`run` in two writes) fails `every_command_writes_once_or_not_at_all`; 50 (`daemon_version` takes any status) fails `daemon_version_reads_the_version_of_a_200_answer_and_nothing_else`.

The faults, by number:

- **`safe_text` (1 to 15).** 1 the text unchanged; 2, 3, 4 no short escape for line feed, carriage return, tab; 5 upper-case digits; 6 four digits with zeros; 7 U+007F safe; 8 U+0080 to U+009F safe; 9 U+2028 and U+2029 safe; 10 the overrides safe; 11 the isolates safe; 12 U+00A0 unsafe; 13 U+202F unsafe; 14 U+2065 and U+206A unsafe; 15 a backslash doubled.
- **The JSON line (16 to 21).** 16 unsafe characters left; 17 the form `\u{…}`; 18 upper-case digits; 19 no line feed; 20 several lines; 21 digits without zeros.
- **The table (22 to 26).** 22 the width in bytes; 23 the last cell padded; 24 one space between columns; 25 the header not counted; 26 a table without rows writes its header.
- **Requests and errors (30 to 44).** 30 no version check; 31 a `Malformed` with the same version stays in `Client`; 32 the version asked after every `ApiError`; 33 not after `bad_request`; 34 not after `unknown_command`; 35 not after `Malformed`; 36 `OtherVersion` also for the same version; 37 the version asked twice; 38 `run` in two writes; 39 `run` ignores `--json`; 40 `run` writes no line feed; 41 a failed write returns `Ok`; 42 a failed request is sent again; 43 no version counts as another; 44 equal when the text starts with `VERSION`.
- **`daemon_version` (50 to 52).** 50 any status; 51 an empty body; 52 a lenient reader.
- **`status` (60 to 73).** 60, 61 the version and the time zone without `S`; 62 no `spaces: none`; 63 no empty line before the table; 64 an empty line also without pools; 65 an absent parent empty; 66 `on` and `off` swapped; 67 the spaces sorted; 68 the pools reversed; 69, 70 numbers swapped; 71 `--json` ignored; 72 the pools of one space only; 73 the spaces with pools reversed.
- **`secrets` and `vars` (75 to 82).** 75 the names on one line; 76, 79 an empty line for an empty answer; 77 a value without `S`; 80, 81 `--json` ignored; 82 the names reversed.
- **`reload` (85 to 119).** 85 a rejected reload returns `Ok`; 86 `Rejected` before the write; 87 `entries` is the count of the rejected; 88 `Rejected` also for removed; 89 an empty place; 90 `(no file)` only with `removed`; 91, 92 the file and a finding without `S`; 93 a finding after two spaces; 94 a finding without its step key; 95 no `stays`; 96 `version` for a removed entry; 97 `no accepted version` also without a workflow; 98 never `no accepted version`; 99 the tail joined by a space; 100 the outcome not padded; 101 no line of counts; 102 counts swapped; 103 the entries sorted; 104 two entries of one file joined; 105 the named space not sent; 106 the status asked after every reload; 107 the status asked with `--json`; 108 no second request; 109 `R` counts readers; 110 `R` counts API-managed spaces; 111 `R` ignores the named space; 112 `R` without administrators; 113 a failed second request reads as “nothing changed”; 114 the second request without the version check; 115 `--json` with a rejected entry returns `Ok`; 116 a failing writer gives `Rejected`; 118 a version without a workflow not written; 119 `no accepted version` for every outcome.
- **By a rebuild (130 to 132).** 130 a short option `-j`; 131 `--json` may be given twice; 132 `VERSION` is another text.

### 8. What cannot be known before 166

- **The four commands as processes.** The help that lists them with the lines of 5.9; the exit code 2 of a wrong usage through the parser of the binary (the cases parse through a wrapper of the test target); `--config` and the arms of `reads_config`; the code 1 of a rejected reload with its entries on standard output and the one line `pero: the reload has rejected entries: <r> of <n>` on standard error.
- **Standard output of a process.** The one `write_all` of a command goes to the locked standard output, which the binary does not flush by hand; that a long answer arrives whole through a pipe, and what a closed pipe gives (`cannot write the output` and the code 1, an entry for 300), is seen only with a process.
- **The error line through `safe_text`:** the three texts of P3-1, and that the frozen error lines of 020 and 233 stay as they are (design review 1, P3-9).
- **The version text of a real daemon.** The check is tested against canned answers only. Until a daemon answers `daemon_status` with `pero_api::cli::VERSION` (design review 1, P3-1), nothing shows that the two ends name one text; a daemon that named another text for the same build would turn every answer that does not read into “the daemon has to be restarted”. Fault 132 is visible only there.
- **The answers of a real daemon for the texts:** the order of the spaces, and pools in two spaces, in `pero status`; and for a reload without entries, that the levels and modes which `daemon_status` names are those by which the daemon chose the spaces of the reload, for an administrator too.
- **`Transport` through a command** (P3-3): a daemon that accepts and does not answer.
- **Linux.** Nothing of this task ran on Linux; the first run there is the check on GitHub.

## What I ran

All on macOS, at `3b59c92`.

- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: passed.
- `scripts/check.sh` in the worktree, whole, once: green, 117 test programs, 4371 tests passed, none failed, none ignored; the target `cli` 54 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- In the scratch copy, offline: the frozen target `cli` and the unit tests of `pero-api` without a fault, green twice; then 99 runs with one fault each, 5 more with the fault also inside the `pero run` process (30, 38, 39, 40, 44), and 3 after an edit and a rebuild. In the ten runs that had no fault or a fault that survives, every test passed, and in the others every failed test is one that the fault explains: I saw no flaky test.
- Two scratch tests of my own for point 2 and point 3, taken out of the build of the scratch copy before the fault runs.
- The folder `.pero` in the home folder did not exist before and does not exist after.

One slip of the session: a few commands that only read (a listing, `df`, `git status`, `grep`) were chained with `;` in one call, against the rule of one command after `cd`. No `cargo` command and nothing that writes was in such a chain.

## What I did not verify

- **Linux itself.** Only the lint for the Linux target. I found no reason in the code for a container run: the change has no `cfg`, calls nothing of `pero-platform`, and uses the socket client as it was.
- **The four new commands as processes**, and everything else under point 8.
- **The fault runs and the `pero run` process.** In 99 runs the fault was switched on in the test process only, so the `pero run` process of cases 47 to 52 ran without it. That can hide a catch and cannot invent one. The faults that touch what `pero run` executes and matter for the result (30, 38, 39, 40, 44) were run again with the fault in the process too; the other six survivors either do not touch that code or were seeded by a rebuild.
- **The frozen error lines of 020 and 233**: not read; they are for the design of 166.

## Left under `target/`

All ignored by git, none in the source tree; only `rm` removes them. About 60 MB.

- `target/cr1-152/copy/`: the scratch copy of the tree, with the seeded faults switched off.
- `target/cr1-152/head.tar`: the archive of the branch that the copy was made from.
- `target/cr1-152/fault.txt`: the switch, which holds `0`.
- `target/cr1-152/out/`: the output of the check, of the lint and of every run.

The build folder `target/cr1-152/build/` was cleared with `cargo clean` (17498 files, 2.4 GiB) and is gone. `cargo clean` was not run on the worktree's own `target`.
