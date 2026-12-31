# 032-contracts-run-source-root: notes

## Design, pass 1, iteration 1

Written by the designer session. Main was 40cd2fb, and the task branch stood at main.

### What was read

- The board line of the task, and the launch of the main session with its nine points.
- `/…/.worktrees/200-engine-core/tasks/200-engine-core/spec.md`, section 11.2 and the statements R5, R11, V4, V5, W1, W2; its `test-cases.md` (cases 35, 36, 37, 51, 96, 98); its `design-review-1.md` (finding 2) and `design-review-2.md` (approved, e8d493b: findings 2 and 7, section 4). Read only; nothing was changed there.
- `tasks/024-contracts-attempt-log-stop/` in full (the model: `spec.md`, `test-cases.md`, `design-review-1.md`, `notes.md`), and `tasks/019-contracts-step-log-state/spec.md` for S2.
- `tasks/012-contracts-state/spec.md` (S2, S3, S6, S15, S22, section 5.4, D1, F3, F10, F15, V7, the schema statements, E1, C1, C3), `tasks/013-contracts-api/spec.md` (V2, V4, B11), `tasks/110-state-runs/spec.md` (D3, N3, N6, N9, Q2, Q3), `tasks/151-api-runs/spec.md` (D2, section 5.7, RS1), `tasks/020-skeleton/spec.md` (D8).
- `docs/concept.md`: “Spaces and sources”, “Run folder”, “State files”, “Parameters, context and variables”, “Access to spaces”, “API and MCP”. `docs/later.md`, for compatibility only: the archive, the backup, “take over run”, run for a period, `run_after`.
- The code: `crates/pero-contracts/src/state/run.rs`, `crates/pero-state/src/store.rs`, `crates/pero/src/backend.rs`, `crates/pero-api/src/stub/runs.rs`, and the files that the search named.

### The prototype

A scratch copy of main 40cd2fb in `target/design1-032/ws` (`git archive` of main, unpacked there). Every `cargo` command ran with its working directory inside the copy, with a time limit and its output in a file of `target/design1-032/`. Nothing was built in the worktree itself or in the main checkout. `df -h /System/Volumes/Data` before each build of the whole workspace: 141, 135 and 130 GiB free.

| Step | Command | Output | Result |
| --- | --- | --- | --- |
| 1 | The member added to `RunContext`; `cargo check --workspace --all-targets --locked --keep-going` | `check-1.out` | Error E0063, `missing field source_root`, at 7 sites |
| 2 | One line at each; the same command | `check-2.out` | 12 more sites |
| 3 | One line at each; the same command | `check-3.out` | Exit 0. 19 sites in all: 9 in `crates/`, 10 under `tests/acceptance/tests/` |
| 4 | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | `case67.out` | 1 passed |
| 5 | `cargo test --workspace --locked --no-fail-fast` | `test-1.out` | 3 929 tests: 3 928 passed, 1 failed, `contracts_state::schemas::case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1` |
| 6 | The line `["source_root"]` in `contracts_state/examples.rs`; `cargo test -p pero-acceptance --locked --test contracts_state` | `case44.out` | 50 passed |
| 7 | The scratch probe added (below); `cargo test --workspace --locked --no-fail-fast` | `test-2.out` | 3 935 passed, 0 failed (6 of them the probe) |
| 8 | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | `fmt-3.out`, `clippy-3.out` | Exit 0 both. Earlier runs complained of the probe file only, and it was changed |
| 9 | The comment of the member in its final wording, and a seventh probe test; `cargo test --workspace --locked --no-fail-fast` | `test-3.out` | 3 936 passed, 0 failed (7 of them the probe) |
| 10 | `diff -ru` of `crates` and of `tests` between the worktree and the copy | `diff-crates.out`, `diff-tests.out` | Exactly the lines of sections 9.1 and 11 of `spec.md`, and the probe |
| 11 | More assertions in the probe (below); `cargo test -p pero-acceptance --locked --test probe_032` | `probe-4.out` to `probe-6.out` | 8 passed |
| 12 | `cargo clean` in `ws` and in `probe-old` | `clean-ws.out`, `clean-probe-old.out` | 6.0 GiB and 225 MiB removed |

The numbers of tests per target at step 5: `skeleton` 43, `contracts_state` 49 and the one failure, `state_runs` 76, `state_logs` 67, `state_prune` 73, `state_history` 62, `state_commands` 66, `ops_prune` 93, `ops_wire_prune` 47, `contracts_api` 85, `api_stub_runs` 40, `api_stub_log` 42, `contracts_attempt_log_stop` 39; unit tests of `pero-contracts` 164, `pero-api` 105, `pero-state` 151, `pero` 33.

The crate `pero` of the copy differs from main by two added lines, `source_root: None,` in `src/backend.rs` and in `src/tests.rs`.

### The scratch probe

`target/design1-032/ws/tests/acceptance/tests/probe_032/main.rs`: eight tests in which every expected value of a case of kind A is an assertion. It is scratch, not a test to copy.

- `texts`, `reading`, `schemas`, `answers`, `stub`: the cases 1 to 29.
- `store` and `store_as_the_cases_say`: the cases 30 to 33, against `pero_state::FileStore` in a temporary folder.
- `texts_of_the_documents`: reads `spec.md` and `test-cases.md` of this folder and asserts that the texts they give in full (the lines of C1, C3, X1, X2, D, the texts of X1 and of X2, the YAML, the member of X3A, the two Rust literals of section 6, the property of the schema, and X2N, X2W, X2F, X2M and X3A of the test cases) are the texts that the probe builds, and that neither file holds the raw character U+202E.

Measured there, and not contract: the messages of the reader. A number for the member gives “the run context is not valid: invalid type: integer `5`, expected a string at line 1 column 464”; a list, “invalid type: sequence, expected a string”; an object, “invalid type: map, expected a string”; the escape of a lone surrogate, “unexpected end of hex escape”; a byte that is not UTF-8, “invalid unicode code point”; the member twice, “duplicate field `source_root`”; a near name, “unknown field `sourceRoot`, expected one of `format`, …, `vars`, `source_root`”; the member in a run state, “the run state is not valid: unknown field `source_root`, expected one of `format`, `run_id`, `space`, `workflow`, `status`, `started_at`, `ended_at`, `requests`”.

Also measured, for case 29: the context of the seed is written in 481 bytes, after the nine builder functions in 500 bytes and after `rerun` in 507 bytes, each without `source_root`. The cases do not fix those lines; they are 151’s.

### The types of main

`target/design1-032/probe-old`: a scratch program with a workspace of its own that depends on `crates/pero-contracts` of the worktree by its path, which is the crate of main until development. `cargo run --offline` in that folder (`probe-old-1.out`) reads the texts that the probe wrote to `target/design1-032/out/`:

- the text and the line of X1, the text and the line of X2, the line of X3, and X2 with `null`: `ReadError::Invalid`, “the run context is not valid: unknown field `source_root`, expected one of `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars`”;
- the line of C3 and the text of E1 read; E1 is written back in the same 753 bytes;
- the schema of `RunContext` on main has 14 properties and 14 required members; the schema of the prototype with `source_root` set aside equals it;
- of the 19 commands, the same eight schemas name `source_root` as on the prototype.

After development that program builds against the new type and shows nothing any more.

### Searches

- `grep -rnE '(^|[^A-Za-z])RunContext \{' crates tests --include='*.rs'` at 40cd2fb: 41 hits in 21 files; none under `tests/acceptance/src/`. The same for `RunState`: 47 hits in 22 files.
- `git diff --stat 40cd2fb...<branch>` for `task/200-engine-core` (e8d493b), `task/030-contracts-reload-open-points` (04d56f5) and `task/028-platform-link-walk` (3499369, no commit of its own); for 030 also `git grep` of the search on the branch (41 hits) and its added lines (none names `RunContext`).
- `git cat-file -e main:tasks/300-assembly/spec.md` and the same on `HEAD`: both fail with status 128.
- Each old text and each line that an edit of section 8 names: counted once in `tasks/012-contracts-state/spec.md` (lines 7, 59, 308, 320 and 693).

### Alternatives that were weighed

- **The run state.** Rejected for the reasons of decision D1; the design review 2 of 200 agrees.
- **A document of its own in the run folder.** It would change no frozen line, and it is a tenth kind of state file, a store method and a layout file for one text.
- **A setter `RunSeed::source_root`.** Not forced by the compiler, asked for by no specification of `pero-api`, and invisible in every answer (decision D9).
- **A case with a struct of the test that stands for the older type,** as case 27 of 024. Left out: it tests no code of Pero (024 design review 1, finding 4). The older reader was measured with the real types of main instead.
- **A case that fixes which command schemas name `source_root`.** Left out: a task about another command may change that list. Case 27 holds to the run commands and to the two types of a run.

### What was not run

- `scripts/check.sh` as a whole, and the build of the dashboard. Its Rust parts ran on the prototype (steps 3, 8 and 9).
- Anything on Linux. Everything above is macOS.
- No `pero` binary was started by hand; the tests of the workspace start their own.
- The edits of section 8 were not applied to a copy of the specification of 012.
- No Docker.

`ls -d ~/.pero` at the start and at the end: no such folder.

### Leftovers

Scratch that `cargo clean` does not remove and that this session may not delete, all inside the git-ignored `target/` of the worktree, 48 MB together:

- `target/design1-032/ws.tar` and `target/design1-032/ws/`: the scratch copy of main with the prototype and the probe, without build output.
- `target/design1-032/probe-old/`: the scratch program, without build output.
- `target/design1-032/out/`: the texts that the probes wrote.
- `target/design1-032/*.out`: the outputs of the commands above.

They lie inside the worktree, and the main session decides on them with the worktree. Nothing was written outside `target/design1-032/`, the task folder and `docs/open-questions.md`.
