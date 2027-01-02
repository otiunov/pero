# 167-cli-run-changes: notes

## Design 2

After design review 1 (`design-review-1.md`, changes requested: one P1 and four P3). Before any edit the branch took main in with an ordinary merge (commit c91d567, main at a2f0d1e). Nothing that the design says about `crates/pero-api/src/lib.rs` or `src/tests.rs` was stale after it: `tests.rs` has one more `mod` line, `mod mcp;`, and the place of `mod cli_run_changes;` behind `mod cli_commands;` is as before; `lib.rs` is not touched by this task.

Rewritten: `spec.md`, `test-cases.md`, and the section `## 167-cli-run-changes` of `docs/open-questions.md`. Three markers that begin “(Text of 167:” were placed in `tasks/152-cli/spec.md` (behind the code of section 5.1, and at RN1) and in `tasks/152-cli/test-cases.md` (case 5).

### Every finding, and where it is answered

| Finding of design review 1 | Answered in |
| --- | --- |
| P1-1, point 1: one arguments type and one function for `pero run`; `RunArgs` gains `params` behind `output`; no `StartArgs`, no `start` | Specification: D1, sections 1, 2, 4 and 5.1, ARG1, RUN1 to RUN5. Test cases: 1 to 5, 10 to 17 and 28 to 38 name `RunArgs` and `run` |
| P1-1, point 2: one added line in the frozen file of 152, written by the acceptance test author in step 2a | Specification: D17 and section 7.1, with the line, who writes it and when, the checks and the freeze record; section 9. Test cases: 52 |
| P1-1, point 3: the crate `pero` needs no change, `pero run --param` is in the binary from the merge on, and process cases hold it | Specification: sections 1 and 5.7, D14, BIN1 to BIN5, section 7. Test cases: 61 to 65, through `Sandbox::pero` |
| P1-1, point 4: the statements and cases that named the second pair | D1; sections 1, 2, 5.1 and 5.7; ARG1; RUN1; RUN5 (what stays of 152); WRK2 with reading case 44 (the five places of `cli/mod.rs`); WRK3 with the cases 51 and 52; case 28 (one call); fault 60; section 9; A1 in the specification and in `docs/open-questions.md`; entry 6 of section 13 |
| P1-1, point 5: what section 9 gains | Section 9 and WRK4: the one line in each of the two `RunArgs` literals of the unit tests for the developer, the one line of `arguments.rs` for the acceptance test author, the markers for the designer. Test cases: 44 and 51 |
| P1-1, point 6: the markers in the documents of 152 | D18; placed in `tasks/152-cli/spec.md` and `tasks/152-cli/test-cases.md` with this iteration |
| P3-1: no case fails when the name of a parameter is trimmed | Taken in. PAR1 and PAR3; case 3 has the two names with a space; fault 66 |
| P3-2: no case fails when the text of a boolean or of a choice is trimmed | Taken in. CNV2 and CNV3; case 30 has three more rows, 41 in all; faults 67 and 68 |
| P3-3: a cancel that sends a second request is seen by no acceptance case | Taken in. Case 32 has a second part with the body `R_ASKED` and the requests compared; fault 69 |
| P3-4: the help line of `--param` is 159 characters | Taken in. The line is now `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it`, 94 characters: sections 5.2 and 5.6, D12, SEC3, A10, the cases 10 and 65 |
| Rulings 1 and 3: the two requests and `--from` are confirmed | The reasons of the review are in D3, D6 and D7, in A5 and A6, and in `docs/open-questions.md` |
| The rows for the board | Section 11 holds the eight final paragraphs of the review as they stand, the row of 167 among them |
| For the person | Section 13 keeps its six entries; entry 6 now says that the review ruled one type and that the person can overrule it. The same in `docs/open-questions.md` |

Nothing of the review was left out.

Numbers: nothing was renumbered. New are the decisions D17 and D18, the statements BIN1 to BIN5 and WRK4, the acceptance cases 61 to 65 and the seeded faults 66 to 70. Fault 70, the two fields of `RunArgs` in the other order, is an addition of this iteration beyond the review.

### What was run

A prototype of the one-type form in a scratch copy of the branch under `target/design2-167/`, with a build folder of its own, `--locked --offline`, on macOS, never committed: the product file, the five places of `cli/mod.rs`, the one line in each of the three `RunArgs` literals, and a target of the acceptance crate that takes `tests/acceptance/tests/cli/support.rs` in with `#[path]`.

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, first: passed.
2. The prototype target, 36 tests, all passed: what design 1 ran, now through `RunArgs` and `run`, and with it the two names with a space (case 3), the 41 rows of case 30, the second part of case 32, the help with the new line of `--param` behind the line of `--json`, and the five process cases through `Sandbox::pero` with the texts of the cases 61 to 65.
3. The frozen targets with the prototype in place: `cli` with the one added line, 54 passed; `cli_wire`, 27 passed; `skeleton`, 42 passed.
4. The unit tests of the crate `pero`, unchanged: 40 passed. The unit tests of `pero-api` with the two literals extended: 136 passed.
5. `cargo clippy -p pero-api -p pero --all-targets -- -D warnings`: clean. `cargo fmt -p pero-api -p pero -- --check`: clean. `rustfmt --check` of `arguments.rs` with the added line: clean.
6. The differences of the prototype: `cli/mod.rs`, 10 added and 5 removed lines; `tests/acceptance/tests/cli/arguments.rs`, 1 added line.
7. Six seeded faults, one run each, each taken out again: 66, 67, 68 and 69 fail only what this iteration added; 70 fails the cases 10 and 65; 60 fails the cases 28, 33, 34 and 37, and the frozen case 51 of 152.

### What was only read

`design-review-1.md`, whole; `crates/pero-api/src/cli/mod.rs`; `crates/pero/src/main.rs` and the places of its tests that name `Commands::Run`; `tests/acceptance/tests/cli/run.rs` and `tests/acceptance/src/exe.rs`, for how a case starts the binary; the three `RunArgs` literals; the places of `tasks/152-cli/spec.md` and `test-cases.md` that got a marker, and the markers of 159 as the model. The scratch folder of the reviewer, `target/dr1-167/`, was not read.

### What nobody has verified

- Nothing ran on Linux in the designer’s sessions, in this iteration or the first. Design review 1 reports its own runs of the one-type form on Linux.
- No case was run as the acceptance test author will write it.
- The unit cases 39 to 43 and the seeded faults 54 to 59 were not run in this iteration.
- `pero rerun`, `pero resume` and `pero cancel` did not run through the binary, and nothing ran against a `pero daemon` process.
- `scripts/check.sh` was not run on the prototype as a whole.

### Left on disk

Scratch files that only `rm` removes, all under the git-ignored folder `target/` of the task worktree, beside those of design 1:

- `target/design2-167/head.tar`
- `target/design2-167/copy/`
- `target/design2-167/out/`
- `target/design2-167/build/`, emptied with `cargo clean`

### Slips and refused commands

No command was refused. One slip: section 11 of `spec.md` was filled by a short script that copied the eight paragraphs out of `design-review-1.md`, and not with the file tools, which the rules of the session ask for. The result was read back and is the text of the review, character for character; every other edit of this iteration was made with the file tools.

## Design 1

What follows describes the two-type form of design iteration 1, which design 2 replaced.

Written: `spec.md`, `test-cases.md`, and the section `## 167-cli-run-changes` of `docs/open-questions.md`, which stands behind the section of 166.

### The design in short

- Four commands as arguments types and functions of `pero_api::cli`, in one new file, `crates/pero-api/src/cli/run_changes.rs`: `StartArgs` and `start` for `pero run` with `--param`, `RerunArgs` and `rerun`, `ResumeArgs` and `resume`, `CancelArgs` and `cancel`. `cli/mod.rs` gets a `mod` line and one `pub use` statement and nothing else.
- `RunArgs` and `run` of 152 stay as they are, because case 5 of 152 builds `RunArgs` as a literal. 172 changes the variant `Run` of the binary to `StartArgs` and `start`.
- A run is named by `SPACE WORKFLOW RUN_ID`; `pero rerun` needs `--from STEP`.
- `--param NAME=VALUE`, once for each parameter. The CLI refuses an argument without `=`, a name that is no parameter name and a name that is given twice, each as a wrong usage. Everything else is judged by the daemon.
- With a parameter `pero run` asks `workflow_show` first and sends each value in the type that the definition names; a text that is no value of that type is sent as a text, and the daemon answers `invalid`.
- No new variant of `CliError`, no new exit code, no new dependency, no split.

### What was run

A prototype in a scratch copy of the tree under `target/design1-167/`, with a build folder of its own, `--locked --offline`, on macOS, never committed: the product file, the two additions to `cli/mod.rs`, and a target of the acceptance crate that takes `tests/acceptance/tests/cli/support.rs` in with `#[path]`.

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, first: passed.
2. The prototype target, 29 tests, all passed. They cover: every accepted and every refused command line of the cases 1 to 9 with its kind and its text; the help of the four types, and of a command with the four as subcommands, with the usages of section 5.6 of the specification; the error of a repeated parameter with the usage that `parse` of the binary adds; an error built with `clap::Error::raw`, which is shown with the usage of the top-level command; the conversion for 42 texts and the four types; every case against the stub engine (the cases 11 to 27), with the seeds of `test-cases.md` as they are written there; the requests and the output through canned answers (the cases 28 to 33), with the four literal bodies of `test-cases.md`; the nine error codes, the two codes of another version and an answer that does not read, each for the six situations (the cases 34 to 37); and a socket that nobody serves (case 38).
3. The frozen target `cli` of 152 with the prototype in place: 54 tests passed.
4. `cargo clippy -p pero-api --all-targets -- -D warnings` with the prototype in place: clean.
5. `cargo fmt -p pero-api -- --check`: a difference inside the scratch product file only; none in `cli/mod.rs`, so the formatter leaves the two additions where WRK2 puts them.

### What nobody has verified

- Nothing ran on Linux.
- The prototype checked every acceptance case in substance, in tests of its own shape; no case was run as the acceptance test author will write it.
- The unit cases 39 to 43 and the seeded faults 54 to 60 were not run.
- Nothing ran through the binary or against a `pero daemon` process.
- `scripts/check.sh` was not run on the prototype as a whole.

### Left on disk

Scratch files that only `rm` removes, all under the git-ignored folder `target/` of the task worktree:

- `target/design1-167/head.tar`
- `target/design1-167/copy/`
- `target/design1-167/out/`
- `target/design1-167/build/`, emptied with `cargo clean`

### Slips and refused commands

None. No command was refused.
