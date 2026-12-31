# 200-engine-core: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 200-engine-core` of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed.

### What the design started from

- The branch was created from main `666bd27`. 024 and 137 were merged into main while the design was written (`3499369`, `12fe303`); the worktree was not updated. Their documents were read in the main checkout, read-only. The next role merges main first.
- `Attempt::log_stop` is not in the contracts of this branch. The specification is written against the type as 024 states it.

### The prototype

A scratch copy of the workspace was made under `target/design1-200/ws/` (`crates/`, `tests/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`). In it, only `crates/pero-engine` was changed: its `Cargo.toml`, `src/lib.rs` (the interface of section 4 with a simple run loop) and `tests/proto.rs` (one test). The crate `pero` of the copy was not changed, and no `pero` binary was built or started.

| Command, in the scratch copy | Result |
| --- | --- |
| `df -h /System/Volumes/Data` | 146 GiB free |
| `cargo test -p pero-engine`, twice | 1 test passed each time, in 0.01 s after the build |
| `cargo clippy -p pero-engine --all-targets -- -D warnings`, first | Failed: `result_large_err` for two error types of 192 and 136 bytes, and `clone_on_copy` |
| The same, after every cause was boxed | The library is clean; what is left are `unwrap` and `assert_eq!` with a literal in the scratch test file |
| `cargo clean` | 4 318 files, 708.6 MiB removed |

What the test showed: a run of four steps is driven on one thread, under `#[tokio::test(flavor = "local")]`, with `spawn_local`, `spawn_blocking` for the lookup, a `ManualClock`, a stand-in launcher, a real `FileStore`, a configuration and spaces built from an `Environment`, and a test `SecretProvider`. The run id is `2026-12-25T03-00-00Z_0007` for the entropy 7; two ready steps start in the order of the file; the secret is in the launch and not in the step state nor in the `Debug` text; a failed step gives two `not_run` steps and the run `failed`; the marker is gone. `impl StepLauncher for pero_wrapper::Launcher` compiles.

The first linter run is the reason for decision D20: the causes in the error types are boxed.

### Not run

- No `cargo test --workspace`, no acceptance target, no `scripts/check.sh`.
- No `pero` binary and no wrapper; nothing was signalled.
- Nothing on Linux; no container was started.
- Not prototyped: a gate with pending requests, a store that fails a write, the harness functions `within` and `poll_until`, the engine with a real wrapper, `base_environment`, `param_text`, `StartRunError::ParamNul`, `RunError::Stuck`, the two `DETAIL_` constants, and `Attempt::log_stop`. `spec.md`, section 15 lists them as unverified.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: it does not exist.
- `pgrep -fl "pero wrapper"` at the end: nothing.

### For the design reviewer

- `spec.md`, Q1: in `engine_core_real` the product code of the engine awaits `StartedStep::wait` in the test process, under the watchdog `within`. 120 X10 names `wait_wrapper` as the one place that awaits it.
- `spec.md`, H1: `within` and `poll_until` are a second place of the harness that uses real time, as a watchdog and as the pause between two polls.
- The split: cancel becomes `204-engine-cancel`, after 203.

## Design, iteration 2

Written after `design-review-1.md` (“changes requested”: 2 findings of level P2, 12 of level P3). Changed: `spec.md`, `test-cases.md`, and the section `## 200-engine-core` of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed. The branch was not merged with main and not rebased; main (`40cd2fb`, with 024, 137 and 117) was read through `git show main:…` and `git grep … main` in the worktree.

### What the main session ruled, and where it is

- Finding 2 is closed in way 1: `032-contracts-run-source-root` is a board task, and this task depends on it from step 2a on. `spec.md`, section 11.2, is the one place that says what 200 needs of 032, as a note for its designer.
- The split of cancel is taken: `204-engine-cancel` is a row, and 304 depends on it. Section 7 stays as the decisions for 204.
- K1 stays a limit, made safe by the rule RC1 of section 6 and not by a change of the wrapper.
- The readings U6 and U7 are allowed, under Q1 to Q7 and H5 to H7.

### The interface

Section 4 of the specification stands as design review 1 read it, with **one addition: the variant `StepStartError::NoTimeout { step: StepKey }`** (finding 14). No signature, no trait and no other type changed.

### How each finding was resolved

| # | Level | Resolved by |
| --- | --- | --- |
| 1 | P2 | Case 16 uses the new workflow LIMITS: `a` with `timeout: 5m, grace: 10s`, `b` with neither, so `b` shows 60 s from `defaults` and the default grace of 60 s. Case 72 has no `grace`. Every workflow text of `test-cases.md` is now written out in full, and each was run through `check_bytes` of main `40cd2fb` (below); the text of case 4 fails as its case expects |
| 2 | P2 | Way 1. R5 writes `record.source_root` of the copy that R2 read into the member `source_root` of 032; R11 and W2 read it from the run's own document; the run task holds it in no other place (D16, Y6, reading case 98). The wording fits the run context and the run state; section 11.2 states what 200 needs and why it prefers the context. Cases 35, 37, 51 and the new case 96 read the member; case 36 shows the absent member. Section 12, A7 and the entry in `docs/open-questions.md` are rewritten |
| 3 | P3 | Taken. K1 is an accepted limit with the rule RC1 (section 6): an open attempt without a process and without a result is lost only after its timeout, its grace and `LOG_DRAIN` have passed on the clock of the daemon that found it, counted from that daemon's start. It binds 203 and 212. D25 and K1 say that no launcher in two phases is left open, and what it would cost. A20 puts the choice before the person |
| 4 | P3 | Taken. Case 58 asserts nothing about the run permit. G4 says that the drop for a run that needs attention is what the code does and no statement. The question is A18 in `spec.md` and in `docs/open-questions.md`, for the person, with the cautious answer as the assumption; 203 and 211 build it |
| 5 | P3 | Taken. Section 8 opens with four rules for 201 to 204 and 211: a new collaborator is a new type parameter with a default and a `with_…` method; a seam gets only methods with a body; members and constructors may be added to the private types; an error enum may get a variant, and the frozen tests match none exhaustively (4.6, `test-cases.md`, “Kinds”). Not compiled (U8) |
| 6 | P3 | Taken in section 8, “211” and “304”, and as D24: R9 is the seam for a run that must be skipped; the caller binds what it reserved to `run_ref()` before its next `await`, and reads `max_runs` and `on_overlap` from a reading of its own. The method of `Gate` that may refuse was weighed and not taken; the reasons are there, and rule 2 lets 211 add it with a body |
| 7 | P3 | Taken. (a) Q7: never interrupt a running `engine_core_real` binary, a time limit of ten minutes at least, leftovers first after a cut-off run; the command cases 86 to 88 say the same. (b) H5: `within.rs` uses `WATCHDOG` and `POLL_PAUSE` of `wait.rs`, and no file of the two targets carries an `allow` of the lint. (c) H6: the four stale texts with their wording today and after; the acceptance test author corrects exactly these. H7 lists everything the author may add or change under `tests/acceptance/` |
| 8 | P3 | Taken, both ways at once: case 72 leaves the grace at its default of 60 s, and it asserts the reason `timeout` and the signal that the result names, 15 or 9 (Q4) |
| 9 | P3 | Taken. New acceptance cases: 91 (A8 after a failed check of A2), 92 (A8 after a refused launch), 93 (a broken run drops its pending requests and asks nothing more), 94 (an attempt that fails after needs attention marks what needs it), 95 (`StartRunError::ReadWorkflow`). Cases 13, 60 and 61 use the recording gate in its new mode “at once”, so that “the gate was not asked” can fail. The crash table of section 6 has the row for a daemon that died between the lost step and `needs_attention` |
| 10 | P3 | Taken. F4 names the two processes that can outlive the finished state for a moment and write nothing. E1 and A17 say that an attempt whose wait failed may be `lost` while its wrapper lives, and that `wrapper_is_alive` decides before 203 starts the step again and before 204 writes `cancelled` (C8) |
| 11 | P3 | Taken. Section 8, “223”, names 223 as the task that adds the check of reserved secret names to the preflight with `is_reserved`; the note for the board is in `docs/open-questions.md` |
| 12 | P3 | Taken. Section 8, “203”: the output of a reused step is in the old run, and 203 makes it reachable under `$PERO_INPUTS_DIR/x/output`. A1 says so for the person, in `spec.md` and in `docs/open-questions.md` |
| 13 | P3 | Taken. C9 and C10 in section 7 are the note for 204: the request is recorded without waiting for a start sequence, and an adopted run with a recorded request is cancelled. K7 states the limit. C11: 201, 202 and 203 each say how a cancel meets the wait they add |
| 14 | P3 | Taken. (a) The first check of A2: a step whose settings give no timeout is a start failure, `StepStartError::NoTimeout` (D23, A19, unit case 97); the launcher adapter still passes on what it is given. (b) A7 and K5 say that a failed check leaves no `invocation` whichever check failed. (c) Section 10: `rt` and `sync` are needed, the developer may add `macros` for `select!`, and no other feature |

No P3 finding was passed on without a change of the design. What the findings leave to other tasks is written where those tasks will read it: section 7 for 204, section 8 for 201, 202, 203, 211, 223 and 304, and the entry “notes for the board” in `docs/open-questions.md` for the main session.

Also taken from the body of the review: A3 and A10 are marked for the person, with what a user sees (`1e3` arrives as `1000.0`; after a failed state write a run is driven by nobody until the daemon is restarted); 202 offers 222 the start of a command without a run; the board row of 203 should name the engine's side of the adoption; the cut to take if a code reviewer finds the task too large is `engine_core_real` with P1 to P3 and section 9.4 (section 11.1).

### What was run

A scratch copy of main `40cd2fb` under `target/design2-200/ws/`, made with `git archive main` of `crates`, `tests`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `clippy.toml`. In it only `crates/pero-engine` was changed: its `Cargo.toml` (development dependencies on `pero-contracts`, `pero-workflow` and `serde_json`) and one test file, `tests/yaml200.rs`. The build compiled `pero-contracts` and `pero-workflow` only; no `pero` binary was built or started.

| Command | Result |
| --- | --- |
| `ls -d ~/.pero`, at the start and at the end | It does not exist |
| `df -h /System/Volumes/Data` | 145 GiB free |
| `cargo test -p pero-engine --test yaml200`, first run (`yaml-1.log`) | 5 passed |
| The same with two more tests (`yaml-2.log`) | 7 passed |
| `cargo clean` in the scratch copy | 1 682 files, 323.8 MiB removed |
| `pgrep -fl "pero wrapper"`, at the end | Nothing |

What the tests showed, against `check_bytes` and the types of main:

- Valid: ONE, PAR, CHAIN, DIAMOND, JOIN, FORK, PARAMS, SECRET, POOL, LIMITS, RESERVED, TEXT, WD with each of `nope`, `jobs/export`, `./scripts`, `locked/x` and `./s`, the second version of case 37, and the texts of the cases 66 to 72. Each command of 66 to 72 and of TEXT reads back as the command text that its case expects, character for character.
- `steps: []` fails with `fault 1 of 1: the workflow has no steps` (case 4).
- `defaults: {timeout: 1m, grace: 10s}`, the text of iteration 1, fails with `line 3, column 25: unknown field "grace": the fields here are timeout, retries`. That is finding 1.
- LIMITS gives `a` 300 s and 10 s, and `b` 60 s and 60 s (case 16).
- Numbers: `3` stays `3`, `2.5` stays `2.5`, `1000` stays `1000`, `1e3` and `1.0e3` become `1000.0`, `0.10` becomes `0.1`, both as a default in the YAML text and as a JSON value of a caller (A3, case 49).
- A workflow value without a timeout can be read with `serde_json`, and `step_settings` then gives no timeout and a grace of 60 s; `check_bytes` refuses the same workflow (unit case 97).

### Not run

- No `cargo test --workspace`, no acceptance target, no `scripts/check.sh`, no linter.
- No `pero` binary and no wrapper; nothing was signalled. Nothing on Linux; no container.
- Not prototyped in either iteration: a gate with pending requests, a store that fails a write, `within` and `poll_until`, the engine with a real wrapper, `Attempt::log_stop`, the member of 032 (it does not exist yet), `StepStartError::NoTimeout` with the first check of A2, and the four rules of section 8 for later tasks. `spec.md`, section 15, lists them.

### The cases by kind

| Kind | Cases | Count |
| --- | --- | --- |
| Acceptance, `engine_core` | 1 to 64, 91 to 96 | 70 |
| Acceptance, `engine_core_real` | 65 to 72 | 8 |
| Unit | 73 to 82, 97 | 11 |
| Reading | 83 to 85, 98 | 4 |
| Command | 86 to 90 | 5 |
| All | | 98 |

## Leftovers

Cannot be removed without `rm`; ignored by git:

- `target/design1-200/` in the worktree, 9.0 MiB: the scratch copy `ws/` of iteration 1 without build output, and the logs `proto-1.log`, `proto-2.log` and `proto-clippy.log`.
- `target/design2-200/` in the worktree, 18 MiB: `main.tar` (the archive of main `40cd2fb`), the scratch copy `ws/` without build output, with the scratch test `ws/crates/pero-engine/tests/yaml200.rs`, and the logs `yaml-1.log` and `yaml-2.log`.
